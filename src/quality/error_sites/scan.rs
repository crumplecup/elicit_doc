//! syn-based scan for error-producing control-flow sites (intermediate inventory).

use std::path::{Path, PathBuf};

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{
    Expr, ExprCall, ExprIf, ExprMatch, ExprMethodCall, ExprReturn, ExprTry, ItemFn, ItemImpl,
    ItemMod, Pat, Type,
};
use tracing::instrument;
use walkdir::WalkDir;

use crate::error::ElicitDocResult;
use crate::quality::error_sites::{
    ErrorSiteFinding, ErrorSiteKind, ErrorSitePartitionReport, ErrorSiteScanReport,
};

/// Scan every `src/**/*.rs` file under `crate_root`.
#[instrument(fields(crate_name, crate_root = %crate_root.display()))]
pub fn scan_crate_error_sites(
    crate_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<ErrorSiteScanReport> {
    let src_root = crate_root.join("src");
    if !src_root.is_dir() {
        return Ok(ErrorSiteScanReport {
            crate_name: crate_name.to_string(),
            findings: Vec::new(),
        });
    }

    let mut findings = Vec::new();
    for entry in WalkDir::new(&src_root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let mut file_findings = scan_rust_file(path, &src_root, crate_name)?;
        findings.append(&mut file_findings);
    }

    findings.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.line.cmp(&b.line))
            .then(a.kind.to_string().cmp(&b.kind.to_string()))
            .then(a.source_snippet.cmp(&b.source_snippet))
    });

    for finding in &mut findings {
        if let Ok(rel) = finding.file.strip_prefix(crate_root) {
            finding.file = rel.to_path_buf();
        }
    }

    Ok(ErrorSiteScanReport {
        crate_name: crate_name.to_string(),
        findings,
    })
}

/// Parse one source file (used by tests).
#[instrument(skip(source), fields(file = %file.display()))]
pub fn scan_rust_source(
    source: &str,
    file: &Path,
    src_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<Vec<ErrorSiteFinding>> {
    let syntax = syn::parse_file(source)?;
    let module_prefix = module_path_from_src_file(src_root, file);
    let mut visitor = ErrorSiteScanVisitor {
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
) -> ElicitDocResult<Vec<ErrorSiteFinding>> {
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

struct ErrorSiteScanVisitor {
    crate_name: String,
    file: PathBuf,
    module_prefix: Vec<String>,
    impl_type: Option<String>,
    fn_stack: Vec<String>,
    findings: Vec<ErrorSiteFinding>,
}

impl ErrorSiteScanVisitor {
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

    #[instrument(skip(self, kind, line, source, site))]
    fn push_finding(&mut self, kind: ErrorSiteKind, line: u32, source: &Expr, site: String) {
        self.findings.push(ErrorSiteFinding {
            crate_name: self.crate_name.clone(),
            kind,
            context: self.site_context(),
            file: self.file.clone(),
            line,
            source_snippet: expr_snippet(source),
            site_snippet: site,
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

impl<'ast> Visit<'ast> for ErrorSiteScanVisitor {
    #[instrument(skip(self, node))]
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        self.visit_mod(node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.fn_stack.push(node.sig.ident.to_string());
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
        syn::visit::visit_impl_item_fn(self, node);
        self.fn_stack.pop();
    }

    #[instrument(skip(self, node))]
    fn visit_expr_try(&mut self, node: &'ast ExprTry) {
        let site = format!("{}?", expr_snippet(&node.expr));
        self.push_finding(
            ErrorSiteKind::QuestionMark,
            node.span().start().line as u32,
            &node.expr,
            truncate_snippet(&site, 96),
        );
        syn::visit::visit_expr_try(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        if node.method == "map_err" {
            let site = format!("{}.map_err(…)", expr_snippet(&node.receiver));
            self.push_finding(
                ErrorSiteKind::MapErr,
                node.span().start().line as u32,
                &node.receiver,
                truncate_snippet(&site, 96),
            );
        } else if node.method == "ok_or" || node.method == "ok_or_else" {
            let site = format!("{}.{}(…)", expr_snippet(&node.receiver), node.method);
            self.push_finding(
                ErrorSiteKind::OkOr,
                node.span().start().line as u32,
                &node.receiver,
                truncate_snippet(&site, 96),
            );
        }
        syn::visit::visit_expr_method_call(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr_return(&mut self, node: &'ast ExprReturn) {
        if let Some(expr) = &node.expr {
            if let Some(inner) = err_payload(expr) {
                let site = format!("return Err(…)");
                self.push_finding(
                    ErrorSiteKind::ReturnErr,
                    node.span().start().line as u32,
                    inner,
                    site,
                );
            }
        }
        syn::visit::visit_expr_return(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        if let Some(source) = if_let_err_source(&node.cond) {
            self.push_finding(
                ErrorSiteKind::IfLetErr,
                node.cond.span().start().line as u32,
                source,
                format!("if let Err(…) = {}", expr_snippet(source)),
            );
        }
        syn::visit::visit_expr_if(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr_match(&mut self, node: &'ast ExprMatch) {
        if match_has_err_arm(&node.arms) {
            self.push_finding(
                ErrorSiteKind::MatchErr,
                node.span().start().line as u32,
                &node.expr,
                format!("match {} {{ Err(…) => … }}", expr_snippet(&node.expr)),
            );
        }
        syn::visit::visit_expr_match(self, node);
    }
}

#[instrument(skip(expr))]
fn err_payload(expr: &Expr) -> Option<&Expr> {
    let Expr::Call(ExprCall { func, args, .. }) = expr else {
        return None;
    };
    if !expr_is_err(func) {
        return None;
    }
    args.first()
}

#[instrument(skip(expr))]
fn expr_is_err(expr: &Expr) -> bool {
    match expr {
        Expr::Path(path) => path.path.is_ident("Err"),
        _ => false,
    }
}

#[instrument(skip(expr))]
fn if_let_err_source(expr: &Expr) -> Option<&Expr> {
    let Expr::Let(let_expr) = expr else {
        return None;
    };
    if !pat_is_err(&let_expr.pat) {
        return None;
    }
    Some(&let_expr.expr)
}

#[instrument(skip(pat))]
fn pat_is_err(pat: &Pat) -> bool {
    match pat {
        Pat::TupleStruct(tuple) => tuple.path.is_ident("Err"),
        Pat::Path(path) => path.path.is_ident("Err"),
        _ => false,
    }
}

#[instrument(skip(arms))]
fn match_has_err_arm(arms: &[syn::Arm]) -> bool {
    arms.iter().any(|arm| pat_is_err(&arm.pat))
}

#[instrument(skip(expr))]
fn expr_snippet(expr: &Expr) -> String {
    let raw = match expr {
        Expr::Macro(mac) => format!("{}!(…)", macro_path_label(&mac.mac.path)),
        Expr::Call(call) => format!("{}(…)", expr_path_label(&call.func)),
        Expr::MethodCall(method) => {
            format!("{}.{}(…)", expr_snippet(&method.receiver), method.method)
        }
        Expr::Path(path) => path
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"),
        Expr::Field(field) => format!(
            "{}.{}",
            expr_snippet(&field.base),
            member_label(&field.member)
        ),
        Expr::Try(try_expr) => format!("{}?", expr_snippet(&try_expr.expr)),
        _ => "…".to_string(),
    };
    truncate_snippet(&raw, 72)
}

#[instrument(skip(expr))]
fn expr_path_label(expr: &Expr) -> String {
    match expr {
        Expr::Path(path) => path
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"),
        Expr::Field(field) => format!(
            "{}.{}",
            expr_snippet(&field.base),
            member_label(&field.member)
        ),
        _ => "…".to_string(),
    }
}

#[instrument(skip(path))]
fn macro_path_label(path: &syn::Path) -> String {
    path.get_ident()
        .map(syn::Ident::to_string)
        .unwrap_or_else(|| path_label(path))
}

#[instrument(skip(member))]
fn member_label(member: &syn::Member) -> String {
    match member {
        syn::Member::Named(ident) => ident.to_string(),
        syn::Member::Unnamed(index) => index.index.to_string(),
    }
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

/// Persist one error-site scan report JSON under the quality cache directory.
#[instrument(skip(report, cache_dir), fields(crate_name = %report.crate_name))]
pub fn write_error_sites_scan_cache(
    cache_dir: &Path,
    report: &ErrorSiteScanReport,
) -> ElicitDocResult<PathBuf> {
    std::fs::create_dir_all(cache_dir)?;
    let path = cache_dir.join(format!("{}.error-sites.scan.json", report.crate_name));
    let json = serde_json::to_string_pretty(report)?;
    std::fs::write(&path, json)?;
    Ok(path)
}

/// Persist one error-site partition report JSON under the quality cache directory.
#[instrument(skip(report, cache_dir), fields(crate_name = %report.crate_name))]
pub fn write_error_sites_partition_cache(
    cache_dir: &Path,
    report: &ErrorSitePartitionReport,
) -> ElicitDocResult<PathBuf> {
    std::fs::create_dir_all(cache_dir)?;
    let path = cache_dir.join(format!("{}.error-sites.partition.json", report.crate_name));
    let json = serde_json::to_string_pretty(report)?;
    std::fs::write(&path, json)?;
    Ok(path)
}
