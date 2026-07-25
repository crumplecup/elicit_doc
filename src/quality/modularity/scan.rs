//! syn-based scan for oversized files and functions.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{ItemFn, ItemImpl, ItemMod};
use tracing::instrument;
use walkdir::WalkDir;

use crate::error::ElicitDocResult;
use crate::quality::modularity::{
    ModularityFinding, ModularityKind, ModularityScanReport, ModularityThresholds,
};

/// Scan every `src/**/*.rs` file under `crate_root`.
#[instrument(skip(crate_root, crate_name, thresholds))]
pub fn scan_crate_modularity(
    crate_root: &Path,
    crate_name: &str,
    thresholds: ModularityThresholds,
) -> ElicitDocResult<ModularityScanReport> {
    let src_root = crate_root.join("src");
    if !src_root.is_dir() {
        return Ok(ModularityScanReport {
            crate_name: crate_name.to_string(),
            thresholds,
            findings: Vec::new(),
        });
    }

    let mut findings = Vec::new();
    for entry in WalkDir::new(&src_root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let mut file_findings =
            scan_rust_file(path, &src_root, crate_name, thresholds)?;
        findings.append(&mut file_findings);
    }

    findings.sort_by(|left, right| {
        right
            .lines
            .cmp(&left.lines)
            .then_with(|| left.kind.to_string().cmp(&right.kind.to_string()))
            .then_with(|| left.file.cmp(&right.file))
            .then_with(|| left.context.cmp(&right.context))
    });

    for finding in &mut findings {
        if let Ok(rel) = finding.file.strip_prefix(crate_root) {
            finding.file = rel.to_path_buf();
        }
    }

    Ok(ModularityScanReport {
        crate_name: crate_name.to_string(),
        thresholds,
        findings,
    })
}

/// Parse one source file (used by tests).
#[instrument(skip(source, thresholds), fields(file = %file.display()))]
pub fn scan_rust_source(
    source: &str,
    file: &Path,
    src_root: &Path,
    crate_name: &str,
    thresholds: ModularityThresholds,
) -> ElicitDocResult<Vec<ModularityFinding>> {
    let mut findings = Vec::new();
    maybe_push_file_finding(source, file, crate_name, thresholds, &mut findings)?;

    let syntax = syn::parse_file(source)?;
    let module_prefix = module_path_from_src_file(src_root, file);
    let mut visitor = ModularityScanVisitor {
        crate_name: crate_name.to_string(),
        file: file.to_path_buf(),
        module_prefix,
        impl_type: None,
        fn_stack: Vec::new(),
        thresholds,
        findings: Vec::new(),
    };
    visitor.visit_file(&syntax);
    findings.append(&mut visitor.findings);
    Ok(findings)
}

#[instrument(skip(file, src_root, crate_name, thresholds))]
fn scan_rust_file(
    file: &Path,
    src_root: &Path,
    crate_name: &str,
    thresholds: ModularityThresholds,
) -> ElicitDocResult<Vec<ModularityFinding>> {
    let source = std::fs::read_to_string(file)?;
    scan_rust_source(&source, file, src_root, crate_name, thresholds)
}

#[instrument(skip(source, findings))]
fn maybe_push_file_finding(
    source: &str,
    file: &Path,
    crate_name: &str,
    thresholds: ModularityThresholds,
    findings: &mut Vec<ModularityFinding>,
) -> ElicitDocResult<()> {
    let lines = count_source_lines(source);
    if lines < thresholds.file_inventory_min_lines {
        return Ok(());
    }
    findings.push(ModularityFinding {
        crate_name: crate_name.to_string(),
        kind: ModularityKind::File,
        context: String::new(),
        file: file.to_path_buf(),
        line: 1,
        lines,
    });
    Ok(())
}

#[instrument(skip(source))]
fn count_source_lines(source: &str) -> u32 {
    u32::try_from(source.lines().count()).unwrap_or(u32::MAX)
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

struct ModularityScanVisitor {
    crate_name: String,
    file: PathBuf,
    module_prefix: Vec<String>,
    impl_type: Option<String>,
    fn_stack: Vec<String>,
    thresholds: ModularityThresholds,
    findings: Vec<ModularityFinding>,
}

impl ModularityScanVisitor {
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

    #[instrument(skip(self, span))]
    fn check_function(&mut self, span: proc_macro2::Span) {
        let lines = span_line_count(span);
        if lines < self.thresholds.function_inventory_min_lines {
            return;
        }
        self.findings.push(ModularityFinding {
            crate_name: self.crate_name.clone(),
            kind: ModularityKind::Function,
            context: self.site_context(),
            file: self.file.clone(),
            line: span.start().line as u32,
            lines,
        });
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

impl<'ast> Visit<'ast> for ModularityScanVisitor {
    #[instrument(skip(self, node))]
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        self.visit_mod(node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.fn_stack.push(node.sig.ident.to_string());
        self.check_function(node.span());
        syn::visit::visit_item_fn(self, node);
        self.fn_stack.pop();
    }

    #[instrument(skip(self, node))]
    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let prev = self.impl_type.clone();
        self.impl_type = Some(type_label(&node.self_ty));
        syn::visit::visit_item_impl(self, node);
        self.impl_type = prev;
    }

    #[instrument(skip(self, node))]
    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.fn_stack.push(node.sig.ident.to_string());
        self.check_function(node.span());
        syn::visit::visit_impl_item_fn(self, node);
        self.fn_stack.pop();
    }

    #[instrument(skip(self))]
    fn visit_expr_closure(&mut self, _node: &'ast syn::ExprClosure) {}
}

#[instrument(skip(span))]
fn span_line_count(span: proc_macro2::Span) -> u32 {
    let start = span.start().line;
    let end = span.end().line;
    u32::try_from(end.saturating_sub(start).saturating_add(1)).unwrap_or(u32::MAX)
}

#[instrument(skip(attrs))]
fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let syn::Meta::List(list) = &attr.meta else {
            return false;
        };
        if !list.path.is_ident("cfg") {
            return false;
        }
        list.tokens.to_string().replace(' ', "") == "test"
    })
}

#[instrument(skip(ty))]
fn type_label(ty: &syn::Type) -> String {
    match ty {
        syn::Type::Path(type_path) => path_label(&type_path.path),
        syn::Type::Reference(reference) => type_label(&reference.elem),
        syn::Type::Paren(paren) => type_label(&paren.elem),
        syn::Type::Group(group) => type_label(&group.elem),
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

/// Persist one modularity scan report JSON under the quality cache directory.
#[instrument(skip(report, cache_dir), fields(crate_name = %report.crate_name))]
pub fn write_modularity_scan_cache(
    cache_dir: &Path,
    report: &ModularityScanReport,
) -> ElicitDocResult<PathBuf> {
    std::fs::create_dir_all(cache_dir)?;
    let path = cache_dir.join(format!("{}.modularity.scan.json", report.crate_name));
    let json = serde_json::to_string_pretty(report)?;
    std::fs::write(&path, json)?;
    Ok(path)
}
