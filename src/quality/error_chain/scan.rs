//! syn-based scan for preserved foreign error chains.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{
    Expr, ExprClosure, ExprMethodCall, ExprPath, ExprTry, Fields, GenericArgument, ItemEnum,
    ItemFn, ItemImpl, ItemMod, ItemStruct, Member, PathArguments, ReturnType, Type, TypePath,
};
use tracing::instrument;
use walkdir::WalkDir;

use crate::error::ElicitDocResult;
use crate::quality::error_chain::{ErrorChainFinding, ErrorChainProbeId, ErrorChainScanReport};
use crate::quality::error_sites::infer_foreign_error_type;

/// Scan every `src/**/*.rs` file under `crate_root`.
#[instrument(fields(crate_name, crate_root = %crate_root.display()))]
pub fn scan_crate_error_chain(
    crate_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<ErrorChainScanReport> {
    let src_root = crate_root.join("src");
    if !src_root.is_dir() {
        return Ok(ErrorChainScanReport {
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
            .then(a.rule_id.to_string().cmp(&b.rule_id.to_string()))
    });

    for finding in &mut findings {
        if let Ok(rel) = finding.file.strip_prefix(crate_root) {
            finding.file = rel.to_path_buf();
        }
    }

    Ok(ErrorChainScanReport {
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
) -> ElicitDocResult<Vec<ErrorChainFinding>> {
    let syntax = syn::parse_file(source)?;
    let module_prefix = module_path_from_src_file(src_root, file);
    let mut visitor = ErrorChainScanVisitor {
        crate_name: crate_name.to_string(),
        file: file.to_path_buf(),
        module_prefix,
        impl_type: None,
        fn_stack: Vec::new(),
        fn_return_type: None,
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
) -> ElicitDocResult<Vec<ErrorChainFinding>> {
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

struct ErrorChainScanVisitor {
    crate_name: String,
    file: PathBuf,
    module_prefix: Vec<String>,
    impl_type: Option<String>,
    fn_stack: Vec<String>,
    fn_return_type: Option<String>,
    findings: Vec<ErrorChainFinding>,
}

impl ErrorChainScanVisitor {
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

    #[instrument(skip(self, rule_id, line, snippet, foreign_error_type))]
    fn push_finding(
        &mut self,
        rule_id: ErrorChainProbeId,
        line: u32,
        snippet: String,
        foreign_error_type: Option<String>,
    ) {
        self.findings.push(ErrorChainFinding {
            crate_name: self.crate_name.clone(),
            rule_id,
            context: self.site_context(),
            file: self.file.clone(),
            line,
            snippet,
            foreign_error_type,
        });
    }

    #[instrument(skip(self, item_struct))]
    fn check_wrapper_struct(&mut self, item_struct: &ItemStruct) {
        let Fields::Named(fields) = &item_struct.fields else {
            return;
        };
        for field in &fields.named {
            let Some(ident) = &field.ident else {
                continue;
            };
            if ident != "source" {
                continue;
            }
            if is_string_type(&field.ty) {
                continue;
            }
            self.push_finding(
                ErrorChainProbeId::WrapperSourceField001,
                field.span().start().line as u32,
                format!(
                    "struct {} {{ source: {} }}",
                    item_struct.ident,
                    type_label(&field.ty)
                ),
                foreign_type_from_rust_type(&field.ty),
            );
        }
    }

    #[instrument(skip(self, item_enum))]
    fn check_kind_enum(&mut self, item_enum: &ItemEnum) {
        if !enum_name_suggests_error_kind(&item_enum.ident.to_string()) {
            return;
        }
        for variant in &item_enum.variants {
            let payload = match &variant.fields {
                Fields::Unnamed(fields) if fields.unnamed.len() == 1 => &fields.unnamed[0].ty,
                Fields::Named(fields) if fields.named.len() == 1 => &fields.named[0].ty,
                _ => continue,
            };
            if is_string_type(payload) {
                continue;
            }
            self.push_finding(
                ErrorChainProbeId::KindWrapperPayload001,
                variant.span().start().line as u32,
                format!(
                    "enum {} {{ {}({}) }}",
                    item_enum.ident,
                    variant.ident,
                    type_label(payload)
                ),
                foreign_type_from_rust_type(payload),
            );
        }
    }

    #[instrument(skip(self, item_impl))]
    fn check_from_impl(&mut self, item_impl: &ItemImpl) {
        let Some((_, trait_path, _)) = &item_impl.trait_ else {
            return;
        };
        let Some(from_type) = extract_from_source_type(trait_path) else {
            return;
        };
        if is_string_type(from_type) || !is_foreign_rust_type(from_type) {
            return;
        }
        self.push_finding(
            ErrorChainProbeId::FromBridge001,
            item_impl.span().start().line as u32,
            format!(
                "impl From<{}> for {}",
                type_label(from_type),
                type_label(&item_impl.self_ty)
            ),
            foreign_type_from_rust_type(from_type),
        );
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

impl<'ast> Visit<'ast> for ErrorChainScanVisitor {
    #[instrument(skip(self, node))]
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        self.visit_mod(node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let prev_return = self.fn_return_type.clone();
        self.fn_return_type = return_type_label(&node.sig.output);
        self.fn_stack.push(node.sig.ident.to_string());
        syn::visit::visit_item_fn(self, node);
        self.fn_stack.pop();
        self.fn_return_type = prev_return;
    }

    #[instrument(skip(self, node))]
    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        self.check_from_impl(node);
        let prev = self.impl_type.clone();
        self.impl_type = Some(type_label(&node.self_ty));
        syn::visit::visit_item_impl(self, node);
        self.impl_type = prev;
    }

    #[instrument(skip(self, node))]
    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        let prev_return = self.fn_return_type.clone();
        self.fn_return_type = return_type_label(&node.sig.output);
        self.fn_stack.push(node.sig.ident.to_string());
        syn::visit::visit_impl_item_fn(self, node);
        self.fn_stack.pop();
        self.fn_return_type = prev_return;
    }

    #[instrument(skip(self, node))]
    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        self.check_wrapper_struct(node);
        syn::visit::visit_item_struct(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        self.check_kind_enum(node);
        syn::visit::visit_item_enum(self, node);
    }

    #[instrument(skip(self, node))]
    fn visit_expr_try(&mut self, node: &'ast ExprTry) {
        if !try_propagates_into_umbrella(&self.fn_return_type, &node.expr) {
            syn::visit::visit_expr_try(self, node);
            return;
        }
        if let Expr::MethodCall(call) = &*node.expr {
            if call.method == "map_err" {
                if let Some((foreign_type, source_snippet)) =
                    preserved_map_err_conversion(call, &call.receiver)
                {
                    self.push_finding(
                        ErrorChainProbeId::PreservedMapErr001,
                        node.span().start().line as u32,
                        format!("{source_snippet}.map_err(…)?"),
                        Some(foreign_type),
                    );
                    syn::visit::visit_expr_try(self, node);
                    return;
                }
            }
        }
        if let Some((foreign_type, source_snippet)) = foreign_try_site(&node.expr) {
            self.push_finding(
                ErrorChainProbeId::PreservedQuestionMark001,
                node.span().start().line as u32,
                format!("{source_snippet}?"),
                Some(foreign_type),
            );
        }
        syn::visit::visit_expr_try(self, node);
    }
}

#[instrument(skip(output))]
fn return_type_label(output: &ReturnType) -> Option<String> {
    match output {
        ReturnType::Default => None,
        ReturnType::Type(_, ty) => Some(type_label(ty)),
    }
}

#[instrument(skip(fn_return_type, try_expr))]
fn try_propagates_into_umbrella(fn_return_type: &Option<String>, try_expr: &Expr) -> bool {
    if is_option_try_expr(try_expr) {
        return false;
    }
    let Some(return_type) = fn_return_type else {
        return false;
    };
    if return_type.starts_with("Option") || return_type.contains("Option<") {
        return false;
    }
    if is_foreign_result_return_type(return_type) {
        return false;
    }
    return_type.contains("Result")
}

#[instrument(skip(expr))]
fn is_option_try_expr(expr: &Expr) -> bool {
    matches!(expr, Expr::MethodCall(call) if call.method == "ok")
}

#[instrument(skip(return_type))]
fn is_foreign_result_return_type(return_type: &str) -> bool {
    if return_type.contains("io::Result") {
        return true;
    }
    for foreign in [
        "std::io::Error",
        "serde_json::Error",
        "syn::Error",
        "csv::Error",
        "cargo_metadata::Error",
    ] {
        if return_type.contains(foreign) {
            return true;
        }
    }
    false
}

#[instrument(skip(expr))]
fn foreign_try_site(expr: &Expr) -> Option<(String, String)> {
    if expr_contains_map_err(expr) {
        return None;
    }
    let source_snippet = expr_snippet(expr);
    let (foreign_type, _, _) = infer_foreign_error_type(&source_snippet)?;
    Some((foreign_type, source_snippet))
}

#[instrument(skip(call, receiver))]
fn preserved_map_err_conversion(
    call: &ExprMethodCall,
    receiver: &Expr,
) -> Option<(String, String)> {
    let converter = call.args.first()?;
    if map_err_stringifies(converter) {
        return None;
    }
    if !map_err_preserves_chain(converter) {
        return None;
    }
    let source_snippet = expr_snippet(receiver);
    let (foreign_type, _, _) = infer_foreign_error_type(&source_snippet)?;
    Some((foreign_type, source_snippet))
}

#[instrument(skip(trait_path))]
fn extract_from_source_type(trait_path: &syn::Path) -> Option<&Type> {
    let segment = trait_path.segments.last()?;
    if segment.ident != "From" {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    let GenericArgument::Type(from_type) = args.args.first()? else {
        return None;
    };
    Some(from_type)
}

#[instrument(skip(expr))]
fn map_err_stringifies(expr: &Expr) -> bool {
    expr_contains_to_string(expr)
}

#[instrument(skip(expr))]
fn map_err_preserves_chain(expr: &Expr) -> bool {
    match expr {
        Expr::Path(path) => path_is_into_or_from(path),
        Expr::Call(call) => path_is_into_or_from_fn(&call.func),
        Expr::Closure(closure) => closure_preserves_chain(closure),
        _ => false,
    }
}

#[instrument(skip(path))]
fn path_is_into_or_from(path: &ExprPath) -> bool {
    let segments = &path.path.segments;
    if segments.len() == 2 && segments[0].ident == "Into" && segments[1].ident == "into" {
        return true;
    }
    segments
        .last()
        .is_some_and(|segment| segment.ident == "from")
}

#[instrument(skip(func))]
fn path_is_into_or_from_fn(func: &Expr) -> bool {
    match func {
        Expr::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "from"),
        _ => false,
    }
}

#[instrument(skip(closure))]
fn closure_preserves_chain(closure: &ExprClosure) -> bool {
    if expr_contains_to_string(&closure.body) {
        return false;
    }
    expr_contains_source_field(&closure.body)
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
fn expr_contains_source_field(expr: &Expr) -> bool {
    match expr {
        Expr::Struct(item) => item.fields.iter().any(|field| {
            matches!(
                &field.member,
                Member::Named(ident) if ident == "source"
            )
        }),
        Expr::Call(call) => {
            expr_contains_source_field(&call.func)
                || call.args.iter().any(expr_contains_source_field)
        }
        Expr::MethodCall(call) => {
            expr_contains_source_field(&call.receiver)
                || call.args.iter().any(expr_contains_source_field)
        }
        Expr::Closure(closure) => expr_contains_source_field(&closure.body),
        Expr::Field(field) => expr_contains_source_field(&field.base),
        Expr::Paren(paren) => expr_contains_source_field(&paren.expr),
        Expr::Group(group) => expr_contains_source_field(&group.expr),
        _ => false,
    }
}

#[instrument(skip(expr))]
fn expr_contains_map_err(expr: &Expr) -> bool {
    match expr {
        Expr::MethodCall(call) if call.method == "map_err" => true,
        Expr::Try(try_expr) => expr_contains_map_err(&try_expr.expr),
        Expr::Call(call) => {
            expr_contains_map_err(&call.func) || call.args.iter().any(expr_contains_map_err)
        }
        Expr::MethodCall(call) => {
            expr_contains_map_err(&call.receiver) || call.args.iter().any(expr_contains_map_err)
        }
        Expr::Field(field) => expr_contains_map_err(&field.base),
        Expr::Paren(paren) => expr_contains_map_err(&paren.expr),
        Expr::Group(group) => expr_contains_map_err(&group.expr),
        _ => false,
    }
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
        Expr::Try(try_expr) => format!("{}?", expr_snippet(&try_expr.expr)),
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
fn is_foreign_rust_type(ty: &Type) -> bool {
    let label = type_label(ty);
    [
        "std::",
        "serde_json::",
        "serde_yaml::",
        "syn::",
        "csv::",
        "cargo_metadata::",
        "reqwest::",
        "url::",
        "toml::",
        "walkdir::",
        "tempfile::",
    ]
    .iter()
    .any(|prefix| label.starts_with(prefix))
        || label.ends_with("Error") && label.contains("::") && !label.ends_with("ErrorKind")
}

#[instrument(skip(ty))]
fn is_string_type(ty: &Type) -> bool {
    match ty {
        Type::Path(TypePath { path, .. }) => path.is_ident("String"),
        Type::Reference(reference) => is_string_type(&reference.elem),
        Type::Paren(paren) => is_string_type(&paren.elem),
        Type::Group(group) => is_string_type(&group.elem),
        _ => false,
    }
}

#[instrument(skip(name))]
fn enum_name_suggests_error_kind(name: &str) -> bool {
    name.ends_with("ErrorKind") || name.ends_with("Kind")
}

#[instrument(skip(ty))]
fn foreign_type_from_rust_type(ty: &Type) -> Option<String> {
    let label = type_label(ty);
    if label == "String" || label == "?" {
        return None;
    }
    Some(label)
}

#[instrument(skip(ty))]
fn type_label(ty: &Type) -> String {
    match ty {
        Type::Path(type_path) => type_path
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"),
        Type::Reference(reference) => type_label(&reference.elem),
        Type::Paren(paren) => type_label(&paren.elem),
        Type::Group(group) => type_label(&group.elem),
        _ => "?".to_string(),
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

/// Persist one error-chain scan report JSON under the quality cache directory.
#[instrument(skip(report, cache_dir), fields(crate_name = %report.crate_name))]
pub fn write_error_chain_scan_cache(
    cache_dir: &Path,
    report: &ErrorChainScanReport,
) -> ElicitDocResult<PathBuf> {
    std::fs::create_dir_all(cache_dir)?;
    let path = cache_dir.join(format!("{}.error-chain.scan.json", report.crate_name));
    let json = serde_json::to_string_pretty(report)?;
    std::fs::write(&path, json)?;
    Ok(path)
}
