//! Scan call sites for non-compliant error handling (stringify / discard typed errors).

use std::path::{Path, PathBuf};

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Expr, ExprCall, ExprIf, ExprMatch, ExprMethodCall, ExprPath, ExprReturn, ItemFn, ItemImpl, ItemMod, Pat, Stmt};
use tracing::instrument;
use walkdir::WalkDir;

use crate::error::ElicitDocResult;
use crate::quality::error_sites::infer_foreign_error_type;
use crate::quality::internal_error_chain::{
    InternalErrorComplianceFinding, InternalErrorComplianceId, InternalErrorComplianceReport,
};

/// Scan all `src/**/*.rs` for non-compliant error handling patterns.
#[instrument(fields(crate_name, crate_root = %crate_root.display()))]
pub fn scan_crate_internal_error_compliance(
    crate_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<InternalErrorComplianceReport> {
    let src_root = crate_root.join("src");
    if !src_root.is_dir() {
        return Ok(InternalErrorComplianceReport {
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
        let mut file_findings = scan_compliance_rust_file(path, &src_root, crate_name)?;
        findings.append(&mut file_findings);
    }

    findings.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.line.cmp(&b.line))
            .then(a.rule_id.to_string().cmp(&b.rule_id.to_string()))
    });

    for finding in &mut findings {
        if let Ok(rel) = finding.file.strip_prefix(crate_root) {
            finding.file = rel.to_path_buf();
        }
    }

    Ok(InternalErrorComplianceReport {
        crate_name: crate_name.to_string(),
        findings,
    })
}

/// Parse one source file (used by tests).
#[instrument(skip(source), fields(file = %file.display()))]
pub fn scan_compliance_rust_source(
    source: &str,
    file: &Path,
    src_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<Vec<InternalErrorComplianceFinding>> {
    let syntax = syn::parse_file(source)?;
    let module_prefix = module_path_from_src_file(src_root, file);
    let mut visitor = ComplianceScanVisitor {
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
fn scan_compliance_rust_file(
    file: &Path,
    src_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<Vec<InternalErrorComplianceFinding>> {
    let source = std::fs::read_to_string(file)?;
    scan_compliance_rust_source(&source, file, src_root, crate_name)
}

struct ComplianceScanVisitor {
    crate_name: String,
    file: PathBuf,
    module_prefix: Vec<String>,
    impl_type: Option<String>,
    fn_stack: Vec<String>,
    findings: Vec<InternalErrorComplianceFinding>,
}

impl ComplianceScanVisitor {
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

    #[instrument(skip(self, rule_id, line, snippet, foreign_error_type, internal_constructor))]
    fn push_finding(
        &mut self,
        rule_id: InternalErrorComplianceId,
        line: u32,
        snippet: String,
        foreign_error_type: Option<String>,
        internal_constructor: Option<String>,
    ) {
        self.findings.push(InternalErrorComplianceFinding {
            crate_name: self.crate_name.clone(),
            rule_id,
            context: self.site_context(),
            file: self.file.clone(),
            line,
            snippet,
            foreign_error_type,
            internal_constructor,
        });
    }

    #[instrument(skip(self, receiver, converter, line))]
    fn check_map_err(&mut self, receiver: &Expr, converter: &Expr, line: u32) {
        let source_snippet = expr_snippet(receiver);
        let foreign_type = infer_foreign_error_type(&source_snippet).map(|(ty, _, _)| ty);
        if foreign_type.is_none() {
            return;
        }

        if let Some(constructor) = internal_leaf_constructor(converter) {
            self.push_finding(
                InternalErrorComplianceId::DiscardTyped001,
                line,
                format!("{}.map_err(…)", source_snippet),
                foreign_type,
                Some(constructor),
            );
            return;
        }

        if map_err_stringifies(converter) {
            self.push_finding(
                InternalErrorComplianceId::StringifyForeign001,
                line,
                format!("{}.map_err(…)", source_snippet),
                foreign_type,
                None,
            );
        }
    }

    #[instrument(skip(self, payload, source_expr, line, site))]
    fn check_err_payload(&mut self, payload: &Expr, source_expr: Option<&Expr>, line: u32, site: &str) {
        let foreign_type = source_expr
            .and_then(|expr| infer_foreign_error_type(&expr_snippet(expr)).map(|(ty, _, _)| ty))
            .or_else(|| infer_foreign_error_type(&expr_snippet(payload)).map(|(ty, _, _)| ty))
            .or_else(|| foreign_binding_in_expr(payload));
        if foreign_type.is_none() {
            return;
        }
        if let Some(constructor) = internal_leaf_constructor(payload) {
            self.push_finding(
                InternalErrorComplianceId::DiscardTyped001,
                line,
                site.to_string(),
                foreign_type,
                Some(constructor),
            );
        } else if expr_contains_to_string(payload) {
            self.push_finding(
                InternalErrorComplianceId::StringifyForeign001,
                line,
                site.to_string(),
                foreign_type,
                None,
            );
        }
    }

    #[instrument(skip(self, payload, line))]
    fn check_return_err(&mut self, payload: &Expr, line: u32) {
        self.check_err_payload(payload, None, line, "return Err(…)");
    }
}

impl<'ast> Visit<'ast> for ComplianceScanVisitor {
    #[instrument(skip(self, node))]
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        if is_cfg_test(&node.attrs) {
            return;
        }
        let Some((_, items)) = &node.content else {
            return;
        };
        let mut nested = self.module_prefix.clone();
        nested.push(node.ident.to_string());
        let prev = self.module_prefix.clone();
        self.module_prefix = nested;
        for item in items {
            syn::visit::visit_item(self, item);
        }
        self.module_prefix = prev;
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
    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        if node.method == "map_err" {
            if let Some(converter) = node.args.first() {
                self.check_map_err(&node.receiver, converter, node.span().start().line as u32);
            }
        }
        syn::visit::visit_expr_method_call(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        if let Some(source) = if_let_err_source(&node.cond) {
            if let Some(payload) = block_err_payload(&node.then_branch) {
                self.check_err_payload(
                    payload,
                    Some(source),
                    node.cond.span().start().line as u32,
                    "if let Err(…) = …",
                );
            }
        }
        syn::visit::visit_expr_if(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr_match(&mut self, node: &'ast ExprMatch) {
        for arm in &node.arms {
            if pat_is_err(&arm.pat) {
                if let Some(payload) = err_payload(&arm.body) {
                    self.check_err_payload(
                        payload,
                        Some(&node.expr),
                        arm.span().start().line as u32,
                        "match … {{ Err(…) => … }}",
                    );
                }
            }
        }
        syn::visit::visit_expr_match(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr_return(&mut self, node: &'ast ExprReturn) {
        if let Some(expr) = &node.expr {
            if let Some(payload) = err_payload(expr) {
                self.check_return_err(payload, node.span().start().line as u32);
            }
        }
        syn::visit::visit_expr_return(self, node);
    }
}

#[instrument(skip(expr))]
fn internal_leaf_constructor(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Call(call) => constructor_from_call(call),
        Expr::Closure(closure) => internal_leaf_constructor(&closure.body),
        _ => None,
    }
}

#[instrument(skip(call))]
fn constructor_from_call(call: &ExprCall) -> Option<String> {
    let path = match &*call.func {
        Expr::Path(path) => path,
        _ => return None,
    };
    let label = path
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect::<Vec<_>>()
        .join("::");
    if is_internal_leaf_constructor(&label) {
        Some(label)
    } else {
        None
    }
}

#[instrument(skip(label))]
fn is_internal_leaf_constructor(label: &str) -> bool {
    [
        "invariant",
        "cargo_invocation",
        "artifact_detail",
        "cargo_metadata_detail",
        "rustdoc_missing",
        "artifact_missing",
        "io",
        "io_detail",
    ]
    .iter()
    .any(|name| label.ends_with(name))
        || (label.contains("ElicitDocError")
            && ["invariant", "cargo_invocation", "artifact_detail", "cargo_metadata_detail", "io"]
                .iter()
                .any(|name| label.contains(name)))
}

#[instrument(skip(expr))]
fn map_err_stringifies(expr: &Expr) -> bool {
    match expr {
        Expr::Closure(closure) => expr_contains_to_string(&closure.body),
        _ => expr_contains_to_string(expr),
    }
}

#[instrument(skip(expr))]
fn expr_contains_to_string(expr: &Expr) -> bool {
    match expr {
        Expr::MethodCall(call) if call.method == "to_string" => true,
        Expr::Call(call) => {
            expr_contains_to_string(&call.func) || call.args.iter().any(expr_contains_to_string)
        }
        Expr::MethodCall(call) => {
            expr_contains_to_string(&call.receiver) || call.args.iter().any(expr_contains_to_string)
        }
        Expr::Closure(closure) => expr_contains_to_string(&closure.body),
        Expr::Block(block) => block
            .block
            .stmts
            .iter()
            .any(|stmt| stmt_expr(stmt).is_some_and(expr_contains_to_string)),
        Expr::Macro(mac) => mac.mac.tokens.to_string().contains("to_string"),
        Expr::Struct(item) => item
            .fields
            .iter()
            .any(|field| expr_contains_to_string(&field.expr)),
        Expr::Field(field) => expr_contains_to_string(&field.base),
        Expr::Paren(paren) => expr_contains_to_string(&paren.expr),
        Expr::Group(group) => expr_contains_to_string(&group.expr),
        _ => false,
    }
}

#[instrument(skip(expr))]
fn foreign_binding_in_expr(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Call(call) if call.args.iter().any(expr_uses_error_binding) => {
            Some("foreign-bound".to_string())
        }
        Expr::Macro(mac) if mac.mac.tokens.to_string().contains("{e}") => {
            Some("foreign-bound".to_string())
        }
        _ => None,
    }
}

#[instrument(skip(stmt))]
fn stmt_expr(stmt: &Stmt) -> Option<&Expr> {
    match stmt {
        Stmt::Expr(expr, _) => Some(expr),
        _ => None,
    }
}

#[instrument(skip(expr))]
fn expr_uses_error_binding(expr: &Expr) -> bool {
    match expr {
        Expr::Path(path) => path
            .path
            .get_ident()
            .is_some_and(|ident| ident == "e" || ident == "err" || ident == "error"),
        Expr::MethodCall(call) if call.method == "to_string" => {
            expr_uses_error_binding(&call.receiver)
        }
        Expr::Macro(mac) => {
            let tokens = mac.mac.tokens.to_string();
            tokens.contains("{e}") || tokens.contains("{err}")
        }
        Expr::Call(call) => call.args.iter().any(expr_uses_error_binding),
        _ => false,
    }
}

#[instrument(skip(block))]
fn block_err_payload(block: &syn::Block) -> Option<&Expr> {
    for stmt in &block.stmts {
        let Stmt::Expr(expr, _) = stmt else {
            continue;
        };
        if let Some(payload) = err_payload(expr) {
            return Some(payload);
        }
    }
    None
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

#[instrument(skip(expr))]
fn err_payload(expr: &Expr) -> Option<&Expr> {
    match expr {
        Expr::Return(ret) => ret.expr.as_deref().and_then(err_payload),
        Expr::Call(call) => match &*call.func {
            Expr::Path(path) if path_is_err(path) => call.args.first(),
            _ => None,
        },
        _ => None,
    }
}

#[instrument(skip(path))]
fn path_is_err(path: &ExprPath) -> bool {
    path.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "Err")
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
        _ => "…".to_string(),
    };
    truncate_snippet(&raw, 96)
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
        _ => "…".to_string(),
    }
}

#[instrument(skip(path))]
fn macro_path_label(path: &syn::Path) -> String {
    path.get_ident().map(syn::Ident::to_string).unwrap_or_else(|| {
        path.segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::")
    })
}

#[instrument(skip(ty))]
fn type_label(ty: &syn::Type) -> String {
    match ty {
        syn::Type::Path(type_path) => type_path
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"),
        _ => "?".to_string(),
    }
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

#[instrument(skip(text, max))]
fn truncate_snippet(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let truncated: String = text.chars().take(max).collect();
    format!("{truncated}…")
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
