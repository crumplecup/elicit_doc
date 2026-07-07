//! syn-based scan of crate `src/` trees for `#[instrument]`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{
    Attribute, ImplItem, Item, ItemFn, ItemImpl, ItemMod, Meta, Path as SynPath, Type, Visibility,
};
use tracing::instrument;
use walkdir::WalkDir;

use crate::error::ElicitDocResult;
use crate::quality::{
    FunctionKind, FunctionRecord, FunctionRecordBuilder, ScanOptions, ScanReport, VisibilityLabel,
};

/// Scan every `src/**/*.rs` file under `crate_root`.
#[instrument(skip(options, binary_entry_files), fields(crate_name, crate_root = %crate_root.display()))]
pub fn scan_crate_sources(
    crate_root: &Path,
    crate_name: &str,
    binary_entry_files: &HashSet<PathBuf>,
    options: &ScanOptions,
) -> ElicitDocResult<ScanReport> {
    let src_root = crate_root.join("src");
    if !src_root.is_dir() {
        return Ok(ScanReport {
            crate_name: crate_name.to_string(),
            records: Vec::new(),
        });
    }

    let mut records = Vec::new();
    for entry in WalkDir::new(&src_root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let mut file_records =
            scan_rust_file(path, &src_root, crate_name, binary_entry_files, options)?;
        records.append(&mut file_records);
    }

    records.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.line.cmp(&b.line))
            .then(a.qualified_name.cmp(&b.qualified_name))
    });

    for record in &mut records {
        if let Ok(rel) = record.file.strip_prefix(crate_root) {
            record.file = rel.to_path_buf();
        }
    }

    Ok(ScanReport {
        crate_name: crate_name.to_string(),
        records,
    })
}

/// Parse one source file and return discovered functions (used by tests).
#[instrument(skip(source, options, binary_entry_files), fields(file = %file.display()))]
pub fn scan_rust_source(
    source: &str,
    file: &Path,
    src_root: &Path,
    crate_name: &str,
    binary_entry_files: &HashSet<PathBuf>,
    options: &ScanOptions,
) -> ElicitDocResult<Vec<FunctionRecord>> {
    let syntax = syn::parse_file(source)?;
    let module_prefix = module_path_from_src_file(src_root, file);
    let is_binary_entry = binary_entry_files.contains(file);
    let mut collector = FileScanVisitor {
        crate_name: crate_name.to_string(),
        file: file.to_path_buf(),
        module_prefix,
        is_binary_entry,
        options: options.clone(),
        records: Vec::new(),
    };
    collector.visit_file(&syntax);
    Ok(collector.records)
}

#[instrument(skip(file, src_root, crate_name, binary_entry_files, options))]
fn scan_rust_file(
    file: &Path,
    src_root: &Path,
    crate_name: &str,
    binary_entry_files: &HashSet<PathBuf>,
    options: &ScanOptions,
) -> ElicitDocResult<Vec<FunctionRecord>> {
    let source = std::fs::read_to_string(file)?;
    scan_rust_source(
        &source,
        file,
        src_root,
        crate_name,
        binary_entry_files,
        options,
    )
}

#[instrument(skip(src_root, file))]
fn module_path_from_src_file(src_root: &Path, file: &Path) -> Vec<String> {
    let Ok(rel) = file.strip_prefix(src_root) else {
        return Vec::new();
    };
    let rel = rel.with_extension("");
    if rel.as_os_str().is_empty() || rel == Path::new("lib") || rel == Path::new("main") {
        return Vec::new();
    }
    let mut parts: Vec<String> = rel
        .components()
        .filter_map(|component| component.as_os_str().to_str().map(str::to_string))
        .collect();
    if parts.last().is_some_and(|part| part == "mod") {
        parts.pop();
    }
    parts
}

struct FileScanVisitor {
    crate_name: String,
    file: PathBuf,
    module_prefix: Vec<String>,
    is_binary_entry: bool,
    options: ScanOptions,
    records: Vec<FunctionRecord>,
}

impl FileScanVisitor {
    #[instrument(skip(self, local))]
    fn qualify(&self, local: &str) -> String {
        if self.module_prefix.is_empty() {
            local.to_string()
        } else {
            format!("{}::{local}", self.module_prefix.join("::"))
        }
    }

    #[instrument(skip(self, sig, attrs, visibility, span, kind, local_name))]
    fn record_fn(
        &mut self,
        sig: &syn::Signature,
        attrs: &[Attribute],
        visibility: &Visibility,
        span: proc_macro2::Span,
        kind: FunctionKind,
        local_name: &str,
    ) {
        if self.options.exclude_main_in_binary_entry && self.is_binary_entry && sig.ident == "main"
        {
            return;
        }
        let (instrumented, instrument_args) = instrument_status(attrs);
        let line = span.start().line as u32;
        self.records.push(
            FunctionRecordBuilder::default()
                .crate_name(&self.crate_name)
                .qualified_name(self.qualify(local_name))
                .kind(kind)
                .visibility(visibility_label(visibility))
                .file(self.file.clone())
                .line(line)
                .instrumented(instrumented)
                .instrument_args(instrument_args)
                .build()
                .expect("valid FunctionRecord"),
        );
    }

    #[instrument(skip(self, items, module_prefix))]
    fn visit_module_items(&mut self, items: &[Item], module_prefix: &[String]) {
        let prev_prefix = self.module_prefix.clone();
        self.module_prefix = module_prefix.to_vec();
        for item in items {
            self.visit_item(item);
        }
        self.module_prefix = prev_prefix;
    }

    #[instrument(skip(self, item))]
    fn visit_item(&mut self, item: &Item) {
        match item {
            Item::Fn(item_fn) => {
                self.record_fn(
                    &item_fn.sig,
                    &item_fn.attrs,
                    &item_fn.vis,
                    item_fn.span(),
                    FunctionKind::Free,
                    &item_fn.sig.ident.to_string(),
                );
            }
            Item::Mod(item_mod) => self.visit_mod(item_mod),
            Item::Impl(item_impl) => self.visit_impl(item_impl),
            _ => {}
        }
    }

    #[instrument(skip(self, item_mod))]
    fn visit_mod(&mut self, item_mod: &ItemMod) {
        if is_cfg_test(&item_mod.attrs) {
            return;
        }
        let Some((_, items)) = &item_mod.content else {
            return;
        };
        let mut nested = self.module_prefix.clone();
        nested.push(item_mod.ident.to_string());
        self.visit_module_items(items, &nested);
    }

    #[instrument(skip(self, item_impl))]
    fn visit_impl(&mut self, item_impl: &ItemImpl) {
        let self_ty = type_label(&item_impl.self_ty);
        let trait_name = item_impl
            .trait_
            .as_ref()
            .map(|(_, path, _)| syn_path_label(path));
        for impl_item in &item_impl.items {
            let ImplItem::Fn(method) = impl_item else {
                continue;
            };
            let (kind, local_name) = if let Some(trait_name) = trait_name.clone() {
                (
                    FunctionKind::TraitImplMethod,
                    format!("{trait_name}::{}", method.sig.ident),
                )
            } else {
                (
                    FunctionKind::InherentMethod,
                    format!("{self_ty}::{}", method.sig.ident),
                )
            };
            self.record_fn(
                &method.sig,
                &method.attrs,
                &method.vis,
                method.span(),
                kind,
                &local_name,
            );
        }
    }
}

impl<'ast> Visit<'ast> for FileScanVisitor {
    #[instrument(skip(self, node))]
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.record_fn(
            &node.sig,
            &node.attrs,
            &node.vis,
            node.span(),
            FunctionKind::Free,
            &node.sig.ident.to_string(),
        );
    }

    #[instrument(skip(self, node))]
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        self.visit_mod(node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        self.visit_impl(node);
    }
}

#[instrument(skip(attrs))]
fn instrument_status(attrs: &[Attribute]) -> (bool, Option<String>) {
    for attr in attrs {
        if is_instrument_attr(attr) {
            return (true, Some(instrument_meta_string(attr)));
        }
    }
    (false, None)
}

#[instrument(skip(attr))]
fn instrument_meta_string(attr: &Attribute) -> String {
    match &attr.meta {
        Meta::Path(path) => syn_path_label(path),
        Meta::List(list) => format!("{}({})", syn_path_label(&list.path), list.tokens),
        Meta::NameValue(value) => format!("{} = …", syn_path_label(&value.path)),
    }
}

#[instrument(skip(attr))]
fn is_instrument_attr(attr: &Attribute) -> bool {
    match &attr.meta {
        Meta::Path(path) => path_is_instrument(path),
        Meta::List(list) => path_is_instrument(&list.path),
        Meta::NameValue(value) => path_is_instrument(&value.path),
    }
}

#[instrument(skip(path))]
fn path_is_instrument(path: &SynPath) -> bool {
    if path.is_ident("instrument") {
        return true;
    }
    path.segments.len() == 2
        && path.segments[0].ident == "tracing"
        && path.segments[1].ident == "instrument"
}

#[instrument(skip(attrs))]
fn is_cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let Meta::List(list) = &attr.meta else {
            return false;
        };
        if !list.path.is_ident("cfg") {
            return false;
        }
        list.tokens.to_string().replace(' ', "") == "test"
    })
}

#[instrument(skip(vis))]
fn visibility_label(vis: &Visibility) -> VisibilityLabel {
    match vis {
        Visibility::Public(_) => VisibilityLabel::Public,
        Visibility::Restricted(restricted) => {
            if restricted.path.is_ident("crate") {
                VisibilityLabel::PubCrate
            } else if restricted.path.is_ident("super") {
                VisibilityLabel::PubSuper
            } else {
                VisibilityLabel::PubInPath(restricted.path.segments[0].ident.to_string())
            }
        }
        Visibility::Inherited => VisibilityLabel::Private,
    }
}

#[instrument(skip(ty))]
fn type_label(ty: &Type) -> String {
    match ty {
        Type::Path(type_path) => syn_path_label(&type_path.path),
        Type::Reference(reference) => type_label(&reference.elem),
        Type::Paren(paren) => type_label(&paren.elem),
        Type::Group(group) => type_label(&group.elem),
        Type::Ptr(_) | Type::Slice(_) | Type::Array(_) | Type::Tuple(_) => "?".to_string(),
        Type::TraitObject(_) | Type::ImplTrait(_) | Type::Macro(_) | Type::Verbatim(_) => {
            "?".to_string()
        }
        Type::BareFn(_) | Type::Never(_) | Type::Infer(_) => "?".to_string(),
        _ => "?".to_string(),
    }
}

#[instrument(skip(path))]
fn syn_path_label(path: &SynPath) -> String {
    path.segments
        .last()
        .map(|segment| segment.ident.to_string())
        .unwrap_or_else(|| "?".to_string())
}
