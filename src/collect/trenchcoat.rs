use std::collections::HashSet;
use std::path::Path;
use tracing::instrument;

use crate::error::{ElicitDocResult, RustdocParseSource};

use super::inventory::item_is_public;

#[instrument(skip(json_path))]
pub fn collect_trenchcoat_pairs(json_path: &Path) -> ElicitDocResult<Vec<(String, String)>> {
    let content = std::fs::read_to_string(json_path)?;
    let krate = RustdocParseSource::parse_crate_json(&content)?;

    Ok(collect_trenchcoat_pairs_from_crate(&krate))
}

#[instrument]
#[doc(hidden)]
pub fn collect_trenchcoat_pairs_from_crate(krate: &rustdoc_types::Crate) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();

    for item in krate.index.values() {
        let rustdoc_types::ItemEnum::Impl(impl_item) = &item.inner else {
            continue;
        };

        collect_trenchcoat_pairs_from_from_impl(krate, impl_item, &mut seen, &mut pairs);
        collect_trenchcoat_pairs_from_wrapper_methods(krate, impl_item, &mut seen, &mut pairs);
    }

    pairs.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

    tracing::debug!(
        count = pairs.len(),
        "found trenchcoat pairs from wrapper structure"
    );
    pairs
}

#[instrument(skip(krate, impl_item, seen))]
fn collect_trenchcoat_pairs_from_from_impl(
    krate: &rustdoc_types::Crate,
    impl_item: &rustdoc_types::Impl,
    seen: &mut HashSet<(String, String)>,
    pairs: &mut Vec<(String, String)>,
) {
    let Some(trait_) = &impl_item.trait_ else {
        return;
    };

    // Only care about `From` (match by last segment to handle full paths like core::convert::From)
    let trait_short = trait_.path.split("::").last().unwrap_or("");
    if trait_short != "From" {
        return;
    }

    let Some(wrapper_path) = impl_target_path(krate, &impl_item.for_) else {
        return;
    };
    if !is_elicitation_wrapper_path(&wrapper_path) {
        tracing::debug!(
            wrapper_path = %wrapper_path,
            "From impl target is not an elicitation wrapper; skipping"
        );
        return;
    }

    // Extract T from `From<T>` via the trait's angle-bracket args
    let Some(generic_args) = trait_.args.as_deref() else {
        tracing::debug!(wrapper_path = %wrapper_path, "From impl has no generic args; skipping");
        return;
    };
    let rustdoc_types::GenericArgs::AngleBracketed {
        args: angle_args, ..
    } = generic_args
    else {
        tracing::debug!(wrapper_path = %wrapper_path, "From impl args are not angle-bracketed; skipping");
        return;
    };
    let Some(rustdoc_types::GenericArg::Type(inner_ty)) = angle_args.first() else {
        tracing::debug!(wrapper_path = %wrapper_path, "From<T> has no type argument; skipping");
        return;
    };
    let rustdoc_types::Type::ResolvedPath(foreign_rp) = inner_ty else {
        tracing::debug!(
            wrapper_path = %wrapper_path,
            "From<T> type argument is not a resolved path (generic?); skipping"
        );
        return;
    };

    let Some(summary) = krate.paths.get(&foreign_rp.id) else {
        tracing::debug!(
            wrapper_path = %wrapper_path,
            foreign_path = %foreign_rp.path,
            foreign_id = ?foreign_rp.id,
            "From<T> foreign type id not found in krate.paths; skipping"
        );
        return;
    };

    let foreign_path = summary.path.join("::");
    tracing::debug!(
        foreign = %foreign_path,
        wrapper = %wrapper_path,
        "recording trenchcoat pair from From impl"
    );
    record_trenchcoat_pair(seen, pairs, foreign_path, wrapper_path);
}

#[instrument(skip(krate, impl_item, seen))]
fn collect_trenchcoat_pairs_from_wrapper_methods(
    krate: &rustdoc_types::Crate,
    impl_item: &rustdoc_types::Impl,
    seen: &mut HashSet<(String, String)>,
    pairs: &mut Vec<(String, String)>,
) {
    if impl_item.trait_.is_some() {
        return;
    }

    let Some(wrapper_path) = impl_target_path(krate, &impl_item.for_) else {
        return;
    };
    if !is_elicitation_wrapper_path(&wrapper_path) {
        return;
    }

    for method_id in &impl_item.items {
        let Some(method_item) = krate.index.get(method_id) else {
            continue;
        };
        if !item_is_public(method_item) {
            continue;
        }

        let Some(method_name) = method_item.name.as_deref() else {
            continue;
        };
        if !matches!(method_name, "build_raw" | "into_inner") {
            continue;
        }

        let rustdoc_types::ItemEnum::Function(function) = &method_item.inner else {
            continue;
        };
        let Some(output) = &function.sig.output else {
            continue;
        };

        let mut foreign_paths = HashSet::new();
        collect_foreign_paths_from_type(krate, output, &mut foreign_paths);
        for foreign_path in foreign_paths {
            record_trenchcoat_pair(seen, pairs, foreign_path, wrapper_path.clone());
        }
    }
}

#[instrument(skip(krate, ty))]
fn impl_target_path(krate: &rustdoc_types::Crate, ty: &rustdoc_types::Type) -> Option<String> {
    let rustdoc_types::Type::ResolvedPath(resolved) = ty else {
        return None;
    };

    if let Some(summary) = krate.paths.get(&resolved.id) {
        Some(summary.path.join("::"))
    } else {
        let normalized = resolved.path.replace("crate::", "elicitation::");
        normalized
            .starts_with("elicitation::")
            .then_some(normalized)
    }
}

#[instrument(skip(path))]
fn is_elicitation_wrapper_path(path: &str) -> bool {
    path.starts_with("elicitation::")
}

#[instrument(skip(path))]
fn is_foreign_trenchcoat_target(path: &str) -> bool {
    !(path.starts_with("elicitation::")
        || path.starts_with("std::")
        || path.starts_with("core::")
        || path.starts_with("alloc::"))
}

#[instrument]
fn record_trenchcoat_pair(
    seen: &mut HashSet<(String, String)>,
    pairs: &mut Vec<(String, String)>,
    foreign_path: String,
    wrapper_path: String,
) {
    if !is_foreign_trenchcoat_target(&foreign_path) {
        return;
    }

    let pair = (foreign_path, wrapper_path);
    if seen.insert(pair.clone()) {
        pairs.push(pair);
    }
}

#[instrument(skip(krate, ty, foreign_paths))]
fn collect_foreign_paths_from_type(
    krate: &rustdoc_types::Crate,
    ty: &rustdoc_types::Type,
    foreign_paths: &mut HashSet<String>,
) {
    match ty {
        rustdoc_types::Type::ResolvedPath(resolved) => {
            if let Some(summary) = krate.paths.get(&resolved.id) {
                let path = summary.path.join("::");
                if is_foreign_trenchcoat_target(&path) {
                    let _ = foreign_paths.insert(path);
                }
            }
            if let Some(args) = &resolved.args {
                collect_foreign_paths_from_generic_args(krate, args, foreign_paths);
            }
        }
        rustdoc_types::Type::BorrowedRef { type_, .. }
        | rustdoc_types::Type::Slice(type_)
        | rustdoc_types::Type::RawPointer { type_, .. } => {
            collect_foreign_paths_from_type(krate, type_, foreign_paths);
        }
        rustdoc_types::Type::Tuple(types) => {
            for inner in types {
                collect_foreign_paths_from_type(krate, inner, foreign_paths);
            }
        }
        rustdoc_types::Type::Array { type_, .. } => {
            collect_foreign_paths_from_type(krate, type_, foreign_paths);
        }
        rustdoc_types::Type::QualifiedPath {
            self_type,
            trait_,
            args,
            ..
        } => {
            collect_foreign_paths_from_type(krate, self_type, foreign_paths);
            if let Some(trait_) = trait_ {
                collect_foreign_paths_from_path(krate, trait_, foreign_paths);
            }
            if let Some(args) = args {
                collect_foreign_paths_from_generic_args(krate, args, foreign_paths);
            }
        }
        rustdoc_types::Type::FunctionPointer(function_pointer) => {
            for (_, input) in &function_pointer.sig.inputs {
                collect_foreign_paths_from_type(krate, input, foreign_paths);
            }
            if let Some(output) = &function_pointer.sig.output {
                collect_foreign_paths_from_type(krate, output, foreign_paths);
            }
        }
        rustdoc_types::Type::DynTrait(dyn_trait) => {
            for poly_trait in &dyn_trait.traits {
                collect_foreign_paths_from_path(krate, &poly_trait.trait_, foreign_paths);
            }
        }
        rustdoc_types::Type::ImplTrait(bounds) => {
            for bound in bounds {
                if let rustdoc_types::GenericBound::TraitBound { trait_, .. } = bound {
                    collect_foreign_paths_from_path(krate, trait_, foreign_paths);
                }
            }
        }
        rustdoc_types::Type::Generic(_)
        | rustdoc_types::Type::Primitive(_)
        | rustdoc_types::Type::Infer => {}
        _ => {}
    }
}

#[instrument(skip(krate, path, foreign_paths))]
fn collect_foreign_paths_from_path(
    krate: &rustdoc_types::Crate,
    path: &rustdoc_types::Path,
    foreign_paths: &mut HashSet<String>,
) {
    if let Some(summary) = krate.paths.get(&path.id) {
        let resolved = summary.path.join("::");
        if is_foreign_trenchcoat_target(&resolved) {
            let _ = foreign_paths.insert(resolved);
        }
    }
    if let Some(args) = &path.args {
        collect_foreign_paths_from_generic_args(krate, args, foreign_paths);
    }
}

#[instrument(skip(krate, args, foreign_paths))]
fn collect_foreign_paths_from_generic_args(
    krate: &rustdoc_types::Crate,
    args: &rustdoc_types::GenericArgs,
    foreign_paths: &mut HashSet<String>,
) {
    match args {
        rustdoc_types::GenericArgs::AngleBracketed { args, constraints } => {
            for arg in args {
                if let rustdoc_types::GenericArg::Type(ty) = arg {
                    collect_foreign_paths_from_type(krate, ty, foreign_paths);
                }
            }
            for constraint in constraints {
                if let Some(args) = &constraint.args {
                    collect_foreign_paths_from_generic_args(krate, args, foreign_paths);
                }
                match &constraint.binding {
                    rustdoc_types::AssocItemConstraintKind::Equality(term) => {
                        collect_foreign_paths_from_term(krate, term, foreign_paths);
                    }
                    rustdoc_types::AssocItemConstraintKind::Constraint(bounds) => {
                        for bound in bounds {
                            if let rustdoc_types::GenericBound::TraitBound { trait_, .. } = bound {
                                collect_foreign_paths_from_path(krate, trait_, foreign_paths);
                            }
                        }
                    }
                }
            }
        }
        rustdoc_types::GenericArgs::Parenthesized { inputs, output } => {
            for input in inputs {
                collect_foreign_paths_from_type(krate, input, foreign_paths);
            }
            if let Some(output) = output {
                collect_foreign_paths_from_type(krate, output, foreign_paths);
            }
        }
        rustdoc_types::GenericArgs::ReturnTypeNotation => {}
    }
}

#[instrument(skip(krate, term, foreign_paths))]
fn collect_foreign_paths_from_term(
    krate: &rustdoc_types::Crate,
    term: &rustdoc_types::Term,
    foreign_paths: &mut HashSet<String>,
) {
    match term {
        rustdoc_types::Term::Type(ty) => collect_foreign_paths_from_type(krate, ty, foreign_paths),
        rustdoc_types::Term::Constant(_) => {}
    }
}
