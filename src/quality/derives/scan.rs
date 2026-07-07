//! syn-based scan for manual builders, getters, setters, and `new()`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{
    Attribute, Block, Expr, Fields, FieldsNamed, Item, ItemImpl, ItemMod, ItemStruct, ReturnType,
    Signature, Stmt, Type, Visibility,
};
use tracing::instrument;
use walkdir::WalkDir;

use crate::error::ElicitDocResult;
use crate::quality::derives::{DeriveFinding, DeriveRuleId, DeriveScanReport};

const MAX_NEW_PARAMS: usize = 4;

/// Scan every `src/**/*.rs` file under `crate_root`.
#[instrument(fields(crate_name, crate_root = %crate_root.display()))]
pub fn scan_crate_derives(
    crate_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<DeriveScanReport> {
    let src_root = crate_root.join("src");
    if !src_root.is_dir() {
        return Ok(DeriveScanReport {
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
            .then(a.qualified_name.cmp(&b.qualified_name))
    });

    for finding in &mut findings {
        if let Ok(rel) = finding.file.strip_prefix(crate_root) {
            finding.file = rel.to_path_buf();
        }
    }

    Ok(DeriveScanReport {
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
) -> ElicitDocResult<Vec<DeriveFinding>> {
    let syntax = syn::parse_file(source)?;
    let module_prefix = module_path_from_src_file(src_root, file);
    let mut visitor = DeriveScanVisitor {
        crate_name: crate_name.to_string(),
        file: file.to_path_buf(),
        module_prefix,
        structs: HashMap::new(),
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
) -> ElicitDocResult<Vec<DeriveFinding>> {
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

#[derive(Debug, Clone)]
struct StructInfo {
    attrs: Vec<Attribute>,
    fields: HashMap<String, FieldMeta>,
}

#[derive(Debug, Clone)]
struct FieldMeta {
    is_public: bool,
}

struct DeriveScanVisitor {
    crate_name: String,
    file: PathBuf,
    module_prefix: Vec<String>,
    structs: HashMap<String, StructInfo>,
    findings: Vec<DeriveFinding>,
}

impl DeriveScanVisitor {
    #[instrument(skip(self, local))]
    fn qualify(&self, local: &str) -> String {
        if self.module_prefix.is_empty() {
            local.to_string()
        } else {
            format!("{}::{local}", self.module_prefix.join("::"))
        }
    }

    #[instrument(skip(self, finding))]
    fn push_finding(&mut self, finding: DeriveFinding) {
        self.findings.push(finding);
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
            Item::Struct(item_struct) => self.register_struct(item_struct),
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

    #[instrument(skip(self, item_struct))]
    fn register_struct(&mut self, item_struct: &ItemStruct) {
        let name = item_struct.ident.to_string();
        let mut fields = HashMap::new();
        let mut exposed_fields = Vec::new();

        match &item_struct.fields {
            Fields::Named(FieldsNamed { named, .. }) => {
                for field in named {
                    if let Some(ident) = &field.ident {
                        let field_name = ident.to_string();
                        let exposed = field_is_exposed(&field.vis);
                        fields.insert(field_name.clone(), FieldMeta { is_public: exposed });
                        if exposed {
                            exposed_fields.push(field_name);
                        }
                    }
                }
            }
            Fields::Unnamed(fields_unnamed) => {
                for (index, field) in fields_unnamed.unnamed.iter().enumerate() {
                    if field_is_exposed(&field.vis) {
                        exposed_fields.push(format!("_{index}"));
                    }
                }
            }
            Fields::Unit => {}
        }

        self.structs.insert(
            name.clone(),
            StructInfo {
                attrs: item_struct.attrs.clone(),
                fields,
            },
        );

        if exposed_fields.is_empty() {
            return;
        }

        let field_list = exposed_fields
            .iter()
            .map(|field| format!("`{field}`"))
            .collect::<Vec<_>>()
            .join(", ");
        self.push_finding(DeriveFinding {
            crate_name: self.crate_name.clone(),
            rule_id: DeriveRuleId::PubField001,
            struct_name: name.clone(),
            method_name: None,
            qualified_name: self.qualify(&name),
            recommendation: "Make fields private; use derive_getters, derive_setters, \
                              derive_new, or derive_builder instead of struct literals"
                .to_string(),
            file: self.file.clone(),
            line: item_struct.span().start().line as u32,
            evidence: format!("non-private fields: {field_list}"),
        });
    }

    #[instrument(skip(self, item_impl))]
    fn visit_impl(&mut self, item_impl: &ItemImpl) {
        if item_impl.trait_.is_some() {
            return;
        }
        let self_ty = type_label(&item_impl.self_ty);
        let struct_info = self.structs.get(&self_ty).cloned();
        if struct_info
            .as_ref()
            .is_some_and(|info| has_derive(&info.attrs, "Builder"))
        {
            return;
        }

        let mut fluent_setters: Vec<(String, u32)> = Vec::new();
        let mut has_build = false;
        let mut build_line = 0u32;

        for impl_item in &item_impl.items {
            let syn::ImplItem::Fn(method) = impl_item else {
                continue;
            };
            let method_name = method.sig.ident.to_string();
            let line = method.span().start().line as u32;

            if method_name == "build" && consumes_self(&method.sig) {
                has_build = true;
                build_line = line;
            }

            if is_fluent_setter(&method.sig) {
                fluent_setters.push((method_name.clone(), line));
            }

            if method_name == "new" {
                self.check_new_candidate(&self_ty, struct_info.as_ref(), method, &method_name);
            }

            if method_name.starts_with("with_") || method_name.starts_with("set_") {
                self.check_setter_candidate(&self_ty, struct_info.as_ref(), method, &method_name);
            }

            self.check_getter_candidate(&self_ty, struct_info.as_ref(), method, &method_name);
        }

        if self_ty.ends_with("Builder") {
            self.push_finding(DeriveFinding {
                crate_name: self.crate_name.clone(),
                rule_id: DeriveRuleId::Builder001,
                struct_name: self_ty.clone(),
                method_name: None,
                qualified_name: self.qualify(&self_ty),
                recommendation: "Use #[derive(derive_builder::Builder)] on the built type"
                    .to_string(),
                file: self.file.clone(),
                line: item_impl.span().start().line as u32,
                evidence: format!("type `{self_ty}` ends with `Builder`"),
            });
            return;
        }

        if has_build {
            self.push_finding(DeriveFinding {
                crate_name: self.crate_name.clone(),
                rule_id: DeriveRuleId::Builder001,
                struct_name: self_ty.clone(),
                method_name: Some("build".to_string()),
                qualified_name: self.qualify(&format!("{self_ty}::build")),
                recommendation: "Use #[derive(derive_builder::Builder)] on the built type"
                    .to_string(),
                file: self.file.clone(),
                line: build_line,
                evidence: format!("`{self_ty}::build(self) -> …`"),
            });
            return;
        }

        if fluent_setters.len() >= 2 {
            let first = &fluent_setters[0];
            self.push_finding(DeriveFinding {
                crate_name: self.crate_name.clone(),
                rule_id: DeriveRuleId::Builder001,
                struct_name: self_ty.clone(),
                method_name: Some(first.0.clone()),
                qualified_name: self.qualify(&format!("{}::{}", self_ty, first.0)),
                recommendation: "Use #[derive(derive_builder::Builder)] on the built type"
                    .to_string(),
                file: self.file.clone(),
                line: first.1,
                evidence: format!(
                    "`{self_ty}` has {} fluent setter methods (e.g. `{}`)",
                    fluent_setters.len(),
                    first.0
                ),
            });
        }
    }

    #[instrument(skip(self, self_ty, struct_info, method, method_name))]
    fn check_getter_candidate(
        &mut self,
        self_ty: &str,
        struct_info: Option<&StructInfo>,
        method: &syn::ImplItemFn,
        method_name: &str,
    ) {
        let Some(info) = struct_info else {
            return;
        };
        if has_derive(&info.attrs, "Getters") {
            return;
        }
        let Some(field) = info.fields.get(method_name) else {
            return;
        };
        if field.is_public {
            return;
        }
        let Some(recv) = method.sig.receiver() else {
            return;
        };
        if recv.mutability.is_some() || recv.reference.is_none() {
            return;
        }
        if !body_is_trivial_field_access(&method.block, method_name) {
            return;
        }

        self.push_finding(DeriveFinding {
            crate_name: self.crate_name.clone(),
            rule_id: DeriveRuleId::Getter001,
            struct_name: self_ty.to_string(),
            method_name: Some(method_name.to_string()),
            qualified_name: self.qualify(&format!("{self_ty}::{method_name}")),
            recommendation: "Use #[derive(derive_getters::Getters)] and delete manual getter"
                .to_string(),
            file: self.file.clone(),
            line: method.span().start().line as u32,
            evidence: format!("`fn {method_name}(&self)` returns private field `{method_name}`"),
        });
    }

    #[instrument(skip(self, self_ty, struct_info, method, method_name))]
    fn check_setter_candidate(
        &mut self,
        self_ty: &str,
        struct_info: Option<&StructInfo>,
        method: &syn::ImplItemFn,
        method_name: &str,
    ) {
        let Some(info) = struct_info else {
            return;
        };
        if has_derive(&info.attrs, "Setters") {
            return;
        }
        if self_ty.ends_with("Builder") {
            return;
        }

        let field_name = if let Some(stripped) = method_name.strip_prefix("with_") {
            stripped
        } else if let Some(stripped) = method_name.strip_prefix("set_") {
            stripped
        } else {
            return;
        };

        if !info.fields.contains_key(field_name) {
            return;
        }

        let Some(recv) = method.sig.receiver() else {
            return;
        };
        if recv.mutability.is_none() {
            return;
        }

        self.push_finding(DeriveFinding {
            crate_name: self.crate_name.clone(),
            rule_id: DeriveRuleId::Setter001,
            struct_name: self_ty.to_string(),
            method_name: Some(method_name.to_string()),
            qualified_name: self.qualify(&format!("{self_ty}::{method_name}")),
            recommendation:
                "Use #[derive(derive_setters::Setters)] with #[setters(prefix = \"with_\")]"
                    .to_string(),
            file: self.file.clone(),
            line: method.span().start().line as u32,
            evidence: format!("manual setter `{method_name}` on `{self_ty}`"),
        });
    }

    #[instrument(skip(self, self_ty, struct_info, method, method_name))]
    fn check_new_candidate(
        &mut self,
        self_ty: &str,
        struct_info: Option<&StructInfo>,
        method: &syn::ImplItemFn,
        method_name: &str,
    ) {
        let Some(info) = struct_info else {
            return;
        };
        if has_derive(&info.attrs, "new") {
            return;
        }
        if method.sig.inputs.len() > MAX_NEW_PARAMS + 1 {
            return;
        }
        if !matches!(method.sig.output, ReturnType::Type(_, _)) {
            return;
        }
        if !body_is_struct_literal(&method.block, self_ty) {
            return;
        }

        self.push_finding(DeriveFinding {
            crate_name: self.crate_name.clone(),
            rule_id: DeriveRuleId::New001,
            struct_name: self_ty.to_string(),
            method_name: Some(method_name.to_string()),
            qualified_name: self.qualify(&format!("{self_ty}::{method_name}")),
            recommendation:
                "Consider #[derive(derive_new::new)] if no validation logic is required"
                    .to_string(),
            file: self.file.clone(),
            line: method.span().start().line as u32,
            evidence: format!(
                "`fn new(…)` fills `{self_ty}` via struct literal (≤{MAX_NEW_PARAMS} params)"
            ),
        });
    }
}

impl<'ast> Visit<'ast> for DeriveScanVisitor {
    #[instrument(skip(self, node))]
    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        self.register_struct(node);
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

#[instrument(skip(vis))]
fn field_is_exposed(vis: &Visibility) -> bool {
    !matches!(vis, Visibility::Inherited)
}

#[instrument(skip(attrs))]
fn is_cfg_test(attrs: &[Attribute]) -> bool {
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

#[instrument(skip(attrs, needle))]
fn has_derive(attrs: &[Attribute], needle: &str) -> bool {
    attrs.iter().any(|attr| {
        let syn::Meta::List(list) = &attr.meta else {
            return false;
        };
        if !list.path.is_ident("derive") {
            return false;
        }
        let tokens = list.tokens.to_string();
        tokens.split(',').any(|part| {
            let trimmed = part.trim();
            trimmed == needle
                || trimmed.ends_with(&format!("::{needle}"))
                || trimmed.contains(&format!("::{needle}::"))
        })
    })
}

#[instrument(skip(sig))]
fn consumes_self(sig: &Signature) -> bool {
    matches!(sig.receiver(), Some(recv) if recv.reference.is_none())
}

#[instrument(skip(sig))]
fn is_fluent_setter(sig: &Signature) -> bool {
    if !matches!(sig.output, ReturnType::Type(_, _)) {
        return false;
    }
    let Some(recv) = sig.receiver() else {
        return false;
    };
    if recv.reference.is_some() {
        return false;
    }
    recv.mutability.is_some() && sig.inputs.len() >= 2
}

#[instrument(skip(block, field_name))]
fn body_is_trivial_field_access(block: &Block, field_name: &str) -> bool {
    let stmts: Vec<&Stmt> = block
        .stmts
        .iter()
        .filter(|stmt| !matches!(stmt, Stmt::Item(_)))
        .collect();
    if stmts.len() != 1 {
        return false;
    }
    let Some(expr) = stmt_tail_expr(stmts[0]) else {
        return false;
    };
    expr_is_field_access(expr, field_name)
}

#[instrument(skip(block, type_name))]
fn body_is_struct_literal(block: &Block, type_name: &str) -> bool {
    let stmts: Vec<&Stmt> = block
        .stmts
        .iter()
        .filter(|stmt| !matches!(stmt, Stmt::Item(_)))
        .collect();
    if stmts.is_empty() || stmts.len() > 2 {
        return false;
    }
    for stmt in stmts {
        if let Some(expr) = stmt_tail_expr(stmt)
            && expr_is_struct_literal(expr, type_name)
        {
            return true;
        }
    }
    false
}

#[instrument(skip(stmt))]
fn stmt_tail_expr(stmt: &Stmt) -> Option<&Expr> {
    match stmt {
        Stmt::Expr(expr, _) => Some(expr),
        _ => None,
    }
}

#[instrument(skip(expr, field_name))]
fn expr_is_field_access(expr: &Expr, field_name: &str) -> bool {
    match expr {
        Expr::Field(field) => field_member_name(&field.member).as_deref() == Some(field_name),
        Expr::Reference(reference) => expr_is_field_access(&reference.expr, field_name),
        Expr::MethodCall(call) if call.method == "clone" => {
            expr_is_field_access(&call.receiver, field_name)
        }
        Expr::Return(return_expr) => return_expr
            .expr
            .as_ref()
            .is_some_and(|inner| expr_is_field_access(inner, field_name)),
        _ => false,
    }
}

#[instrument(skip(expr, type_name))]
fn expr_is_struct_literal(expr: &Expr, type_name: &str) -> bool {
    match expr {
        Expr::Struct(item) => type_matches(&item.path, type_name) || path_is_self(&item.path),
        Expr::Return(return_expr) => return_expr
            .expr
            .as_ref()
            .is_some_and(|inner| expr_is_struct_literal(inner, type_name)),
        _ => false,
    }
}

#[instrument(skip(path))]
fn path_is_self(path: &syn::Path) -> bool {
    path.is_ident("Self")
}

#[instrument(skip(member))]
fn field_member_name(member: &syn::Member) -> Option<String> {
    match member {
        syn::Member::Named(ident) => Some(ident.to_string()),
        syn::Member::Unnamed(_) => None,
    }
}

#[instrument(skip(path, type_name))]
fn type_matches(path: &syn::Path, type_name: &str) -> bool {
    path.segments
        .last()
        .is_some_and(|segment| segment.ident == type_name)
}

#[instrument(skip(ty))]
fn type_label(ty: &Type) -> String {
    match ty {
        Type::Path(type_path) => syn_path_label(&type_path.path),
        Type::Reference(reference) => type_label(&reference.elem),
        Type::Paren(paren) => type_label(&paren.elem),
        Type::Group(group) => type_label(&group.elem),
        _ => "?".to_string(),
    }
}

#[instrument(skip(path))]
fn syn_path_label(path: &syn::Path) -> String {
    path.segments
        .last()
        .map(|segment| segment.ident.to_string())
        .unwrap_or_else(|| "?".to_string())
}

/// Persist one derive scan report JSON under the quality cache directory.
#[instrument(skip(report, cache_dir), fields(crate_name = %report.crate_name))]
pub fn write_derives_scan_cache(
    cache_dir: &Path,
    report: &DeriveScanReport,
) -> ElicitDocResult<PathBuf> {
    std::fs::create_dir_all(cache_dir)?;
    let path = cache_dir.join(format!("{}.derives.scan.json", report.crate_name));
    let json = serde_json::to_string_pretty(report)?;
    std::fs::write(&path, json)?;
    Ok(path)
}
