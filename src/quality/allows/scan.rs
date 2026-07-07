//! syn-based scan for `#[allow(...)]` attributes.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{
    Attribute, Expr, Field, File, ImplItemFn, ItemFn, ItemImpl, ItemMod, Meta, Type, Variant,
};
use tracing::instrument;
use walkdir::WalkDir;

use crate::error::ElicitDocResult;
use crate::quality::allows::{
    relativize_allow_paths, AllowFinding, AllowRuleId, AllowScanReport,
};

/// Scan every `src/**/*.rs` and `tests/**/*.rs` file under `crate_root`.
#[instrument(skip(crate_root, crate_name))]
pub fn scan_crate_allows(crate_root: &Path, crate_name: &str) -> ElicitDocResult<AllowScanReport> {
    let mut findings = Vec::new();
    scan_tree(crate_root, &crate_root.join("src"), crate_name, &mut findings)?;
    scan_tree(crate_root, &crate_root.join("tests"), crate_name, &mut findings)?;

    findings.sort_by(|a, b| {
        a.file()
            .cmp(b.file())
            .then(a.line().cmp(b.line()))
            .then(a.context().cmp(b.context()))
            .then(a.snippet().cmp(b.snippet()))
    });

    relativize_allow_paths(&mut findings, crate_root);

    Ok(AllowScanReport::new(crate_name.to_string(), findings))
}

#[instrument(skip(findings), fields(tree_root = %tree_root.display()))]
fn scan_tree(
    crate_root: &Path,
    tree_root: &Path,
    crate_name: &str,
    findings: &mut Vec<AllowFinding>,
) -> ElicitDocResult<()> {
    if !tree_root.is_dir() {
        return Ok(());
    }

    for entry in WalkDir::new(tree_root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        if path.components().any(|component| component.as_os_str() == "fixtures") {
            continue;
        }
        let mut file_findings = scan_rust_file(path, tree_root, crate_name)?;
        findings.append(&mut file_findings);
    }

    Ok(())
}

/// Parse one source file (used by tests).
#[instrument(skip(source), fields(file = %file.display()))]
pub fn scan_rust_source(
    source: &str,
    file: &Path,
    src_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<Vec<AllowFinding>> {
    let syntax = syn::parse_file(source)?;
    let module_prefix = module_path_from_src_file(src_root, file);
    let mut visitor = AllowScanVisitor {
        crate_name: crate_name.to_string(),
        file: file.to_path_buf(),
        module_prefix,
        impl_type: None,
        fn_stack: Vec::new(),
        findings: Vec::new(),
    };
    visitor.visit_file(&syntax);
    Ok(visitor.findings)
}

#[instrument(skip(file, src_root, crate_name))]
fn scan_rust_file(
    file: &Path,
    src_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<Vec<AllowFinding>> {
    let source = std::fs::read_to_string(file)?;
    scan_rust_source(&source, file, src_root, crate_name)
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

struct AllowScanVisitor {
    crate_name: String,
    file: PathBuf,
    module_prefix: Vec<String>,
    impl_type: Option<String>,
    fn_stack: Vec<String>,
    findings: Vec<AllowFinding>,
}

impl AllowScanVisitor {
    #[instrument(skip(self))]
    fn site_context(&self) -> String {
        let mut parts = self.module_prefix.clone();
        if let Some(ty) = &self.impl_type {
            parts.push(ty.clone());
        }
        parts.extend(self.fn_stack.iter().cloned());
        if parts.is_empty() {
            "<crate>".to_string()
        } else {
            parts.join("::")
        }
    }

    #[instrument(skip(self, attrs))]
    fn check_attrs(&mut self, attrs: &[Attribute]) {
        for attr in attrs {
            let Some(snippet) = allow_snippet(attr) else {
                continue;
            };
            self.findings.push(AllowFinding::new(
                self.crate_name.clone(),
                AllowRuleId::Attr001,
                self.site_context(),
                self.file.clone(),
                attr.span().start().line as u32,
                snippet,
            ));
        }
    }

    #[instrument(skip(self, items, module_prefix))]
    fn visit_module_items(&mut self, items: &[syn::Item], module_prefix: &[String]) {
        let prev_prefix = self.module_prefix.clone();
        self.module_prefix = module_prefix.to_vec();
        for item in items {
            syn::visit::visit_item(self, item);
        }
        self.module_prefix = prev_prefix;
    }

    #[instrument(skip(self, item_mod))]
    fn visit_mod(&mut self, item_mod: &ItemMod) {
        self.check_attrs(&item_mod.attrs);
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
}

impl<'ast> Visit<'ast> for AllowScanVisitor {
    #[instrument(skip(self, node))]
    fn visit_file(&mut self, node: &'ast File) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_file(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        self.visit_mod(node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.fn_stack.push(node.sig.ident.to_string());
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_fn(self, node);
        self.fn_stack.pop();
    }

    #[instrument(skip(self, node))]
    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_struct(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_enum(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_trait(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_const(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_static(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_type(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        self.check_attrs(&node.attrs);
        let prev = self.impl_type.clone();
        self.impl_type = Some(type_label(&node.self_ty));
        syn::visit::visit_item_impl(self, node);
        self.impl_type = prev;
    }

    #[instrument(skip(self, node))]
    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        self.fn_stack.push(node.sig.ident.to_string());
        self.check_attrs(&node.attrs);
        syn::visit::visit_impl_item_fn(self, node);
        self.fn_stack.pop();
    }

    #[instrument(skip(self, node))]
    fn visit_field(&mut self, node: &'ast Field) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_field(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_variant(&mut self, node: &'ast Variant) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_variant(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr(&mut self, node: &'ast Expr) {
        if let Expr::Closure(closure) = node {
            self.check_attrs(&closure.attrs);
        }
        syn::visit::visit_expr(self, node);
    }
}

#[instrument(skip(attr))]
fn allow_snippet(attr: &Attribute) -> Option<String> {
    match &attr.meta {
        Meta::List(list) if list.path.is_ident("allow") => {
            Some(truncate_snippet(&normalize_allow_tokens(&list.tokens.to_string()), 96))
        }
        _ => None,
    }
}

#[instrument(skip(text))]
fn normalize_allow_tokens(text: &str) -> String {
    let collapsed = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(" :: ", "::");
    if collapsed.is_empty() {
        "allow".to_string()
    } else {
        format!("allow({collapsed})")
    }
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

#[instrument(skip(text, max))]
fn truncate_snippet(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let truncated: String = text.chars().take(max).collect();
    format!("{truncated}…")
}

#[instrument(skip(ty))]
fn type_label(ty: &Type) -> String {
    match ty {
        Type::Path(type_path) => path_label(&type_path.path),
        Type::Reference(reference) => type_label(&reference.elem),
        Type::Paren(paren) => type_label(&paren.elem),
        Type::Group(group) => type_label(&group.elem),
        _ => "?".to_string(),
    }
}

#[instrument(skip(path))]
fn path_label(path: &syn::Path) -> String {
    path.segments
        .last()
        .map(|segment| segment.ident.to_string())
        .unwrap_or_else(|| "?".to_string())
}

/// Persist one allow scan report JSON under the quality cache directory.
#[instrument(skip(cache_dir, report), fields(crate_name = %report.crate_name()))]
pub fn write_allows_scan_cache(
    cache_dir: &Path,
    report: &AllowScanReport,
) -> ElicitDocResult<PathBuf> {
    std::fs::create_dir_all(cache_dir)?;
    let path = cache_dir.join(format!("{}.allows.scan.json", report.crate_name()));
    let json = serde_json::to_string_pretty(report)?;
    std::fs::write(&path, json)?;
    Ok(path)
}
