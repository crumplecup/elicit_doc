use std::collections::{HashMap, HashSet};
use std::path::Path;

use tracing::{debug, instrument};

use crate::error::{ElicitDocResult, RustdocParseSource};
use crate::inventory::{Inventory, Item, ItemKind};

#[instrument(skip(json_path), fields(crate_name, prefix_match, path = %json_path.display()))]
pub fn parse_rustdoc_json(
    json_path: &Path,
    crate_name: &str,
    prefix_match: bool,
) -> ElicitDocResult<Inventory> {
    let content = std::fs::read_to_string(json_path)?;

    let krate = RustdocParseSource::parse_crate_json(&content)?;

    let version = krate
        .crate_version
        .clone()
        .unwrap_or_else(|| "unknown".to_string());

    tracing::debug!(
        item_count = krate.index.len(),
        version = %version,
        "parsed rustdoc JSON"
    );

    let items = extract_items(&krate, crate_name, prefix_match);

    Ok(Inventory {
        crate_name: crate_name.to_string(),
        crate_version: version,
        items,
    })
}

/// Extract all public items from a rustdoc [`Crate`] into our flat [`Item`] list.
///
/// For re-exporting umbrella crates (like `bevy`) the `index` only contains
/// a handful of module items while all re-exported items live in `paths`.
/// We therefore build the inventory from `paths` and look up the `index` entry
/// only for additional generics detail when available.
///
/// `prefix_match`: when `true`, items are accepted if their first path segment
/// **starts with** `own_crate` (e.g. `"bevy"` accepts `bevy_ecs::*`, `bevy_math::*`).
/// When `false`, the first segment must equal `own_crate` exactly.
#[instrument(skip(krate), fields(own_crate, prefix_match))]
#[doc(hidden)]
pub fn extract_items(
    krate: &rustdoc_types::Crate,
    own_crate: &str,
    prefix_match: bool,
) -> Vec<Item> {
    let mut items = Vec::new();
    let mut seen_paths = HashSet::new();
    // Rustdoc JSON paths always use underscores even when the Cargo.toml package
    // name is hyphenated (e.g. "geo-types" → "geo_types").
    let own_crate_normalized = own_crate.replace('-', "_");
    let own_crate_key = own_crate_normalized.as_str();
    let public_reexport_aliases =
        collect_public_same_crate_reexport_aliases(krate, own_crate_key, prefix_match);
    let public_module_paths = collect_public_module_paths(krate, own_crate_key, prefix_match);

    for item in public_reexport_aliases.values() {
        seen_paths.insert(item.path_str());
        items.push(item.clone());
    }

    for (id, summary) in &krate.paths {
        if !path_matches_scope(&summary.path, own_crate_key, prefix_match) {
            continue;
        }
        if public_reexport_aliases.contains_key(id) {
            debug!(
                target_path = %summary.path.join("::"),
                "skipping canonical same-crate path in favor of public reexport alias"
            );
            continue;
        }

        let Some(item) = build_inventory_item(krate, id, summary) else {
            continue;
        };
        if !item_path_is_publicly_reachable(&item, &public_module_paths) {
            debug!(
                item_path = %item.path_str(),
                "skipping non-publicly-reachable canonical path"
            );
            continue;
        }
        seen_paths.insert(item.path_str());
        items.push(item);
    }

    for item in
        collect_public_reexport_dependency_items(krate, own_crate_key, prefix_match, &seen_paths)
    {
        if seen_paths.insert(item.path_str()) {
            items.push(item);
        }
    }

    for item in
        collect_public_signature_dependency_items(krate, own_crate_key, prefix_match, &seen_paths)
    {
        if seen_paths.insert(item.path_str()) {
            items.push(item);
        }
    }

    items.sort_by(|a, b| a.path.cmp(&b.path));
    tracing::debug!(count = items.len(), "extracted items");
    items
}

/// Build a map from every item ID to the path of its direct parent module.
///
/// Rustdoc JSON `Use` items for `pub use` re-exports are often absent from
/// `krate.paths`.  Walking the module tree gives us an alternative way to
/// infer the re-export path: `parent_module_path + use_item.name`.
#[instrument(skip(krate))]
fn build_parent_module_paths(
    krate: &rustdoc_types::Crate,
) -> HashMap<rustdoc_types::Id, Vec<String>> {
    let mut parent_paths: HashMap<rustdoc_types::Id, Vec<String>> = HashMap::new();
    for (mod_id, item) in &krate.index {
        let rustdoc_types::ItemEnum::Module(module) = &item.inner else {
            continue;
        };
        let Some(summary) = krate.paths.get(mod_id) else {
            continue;
        };
        for child_id in &module.items {
            parent_paths.insert(*child_id, summary.path.clone());
        }
    }
    parent_paths
}

#[instrument(skip(krate), fields(own_crate_key, prefix_match))]
pub(super) fn collect_public_same_crate_reexport_aliases(
    krate: &rustdoc_types::Crate,
    own_crate_key: &str,
    prefix_match: bool,
) -> HashMap<rustdoc_types::Id, Item> {
    let parent_module_paths = build_parent_module_paths(krate);
    let mut aliases: HashMap<rustdoc_types::Id, Item> = HashMap::new();

    for (id, item) in &krate.index {
        let rustdoc_types::ItemEnum::Use(use_item) = &item.inner else {
            continue;
        };
        if !item_is_public(item) {
            continue;
        }

        // Prefer the path recorded in krate.paths; fall back to inferring from
        // the parent module when the Use item itself has no paths entry (common
        // for `pub use` re-exports in crates like chrono that restructure their
        // public API through private intermediate modules).
        let use_path: Vec<String> = if let Some(summary) = krate.paths.get(id) {
            summary.path.clone()
        } else {
            let Some(parent_path) = parent_module_paths.get(id) else {
                continue;
            };
            if !path_matches_scope(parent_path, own_crate_key, prefix_match) {
                continue;
            }
            let mut path = parent_path.clone();
            path.push(use_item.name.clone());
            path
        };

        if !path_matches_scope(&use_path, own_crate_key, prefix_match) {
            continue;
        }

        let Some(target_id) = &use_item.id else {
            continue;
        };
        let Some(target_summary) = krate.paths.get(target_id) else {
            continue;
        };
        if !path_matches_scope(&target_summary.path, own_crate_key, prefix_match) {
            continue;
        }

        let Some(alias_item) =
            build_inventory_item_with_path(krate, target_id, target_summary.kind, use_path)
        else {
            continue;
        };

        match aliases.entry(*target_id) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                debug!(
                    target_path = %target_summary.path.join("::"),
                    alias_path = %alias_item.path_str(),
                    "recorded same-crate public reexport alias"
                );
                slot.insert(alias_item);
            }
            std::collections::hash_map::Entry::Occupied(mut slot) => {
                if item_path_preferred_over(&alias_item.path, &slot.get().path) {
                    debug!(
                        target_path = %target_summary.path.join("::"),
                        previous_alias = %slot.get().path_str(),
                        alias_path = %alias_item.path_str(),
                        "replaced same-crate public reexport alias with shorter public path"
                    );
                    slot.insert(alias_item);
                }
            }
        }
    }

    aliases
}

#[instrument(skip(krate, existing_paths), fields(own_crate_key, prefix_match, existing_count = existing_paths.len()))]
fn collect_public_reexport_dependency_items(
    krate: &rustdoc_types::Crate,
    own_crate_key: &str,
    prefix_match: bool,
    existing_paths: &HashSet<String>,
) -> Vec<Item> {
    let mut discovered = Vec::new();
    let mut seen = existing_paths.clone();

    for (id, item) in &krate.index {
        let rustdoc_types::ItemEnum::Use(use_item) = &item.inner else {
            continue;
        };
        if !item_is_public(item) {
            continue;
        }
        let Some(use_summary) = krate.paths.get(id) else {
            continue;
        };
        if !path_matches_scope(&use_summary.path, own_crate_key, prefix_match) {
            continue;
        }
        let Some(target_id) = &use_item.id else {
            continue;
        };
        let Some(target_summary) = krate.paths.get(target_id) else {
            continue;
        };

        let target_path = target_summary.path.join("::");
        if path_matches_scope(&target_summary.path, own_crate_key, prefix_match)
            || target_path.starts_with("std::")
            || target_path.starts_with("core::")
            || target_path.starts_with("alloc::")
        {
            continue;
        }

        if seen.insert(target_path)
            && let Some(item) = build_inventory_item(krate, target_id, target_summary)
        {
            discovered.push(item);
        }
    }

    discovered
}

#[instrument(fields(own_crate_key, prefix_match))]
fn path_matches_scope(path: &[String], own_crate_key: &str, prefix_match: bool) -> bool {
    path.first()
        .map(|segment| {
            if prefix_match {
                segment.starts_with(own_crate_key)
            } else {
                segment == own_crate_key
            }
        })
        .unwrap_or(false)
}

#[instrument(skip(krate, summary), fields(id = ?id))]
fn build_inventory_item(
    krate: &rustdoc_types::Crate,
    id: &rustdoc_types::Id,
    summary: &rustdoc_types::ItemSummary,
) -> Option<Item> {
    build_inventory_item_with_path(krate, id, summary.kind, summary.path.clone())
}

#[instrument(skip(krate), fields(id = ?id, kind = ?kind))]
fn build_inventory_item_with_path(
    krate: &rustdoc_types::Crate,
    id: &rustdoc_types::Id,
    kind: rustdoc_types::ItemKind,
    path: Vec<String>,
) -> Option<Item> {
    let kind = match kind {
        rustdoc_types::ItemKind::Struct => ItemKind::Struct,
        rustdoc_types::ItemKind::Enum => ItemKind::Enum,
        rustdoc_types::ItemKind::Trait => ItemKind::Trait,
        rustdoc_types::ItemKind::TypeAlias => ItemKind::TypeAlias,
        rustdoc_types::ItemKind::Function => ItemKind::Function,
        rustdoc_types::ItemKind::Macro => ItemKind::Macro,
        rustdoc_types::ItemKind::Constant => ItemKind::Constant,
        rustdoc_types::ItemKind::Module => ItemKind::Module,
        rustdoc_types::ItemKind::Primitive => ItemKind::Other,
        _ => return None,
    };

    let name = path.last().cloned().unwrap_or_default();
    if name.is_empty() {
        return None;
    }

    let index_item = krate.index.get(id);

    let (is_generic, lifetime_params, type_params) = index_item
        .map(|item| {
            let (_, g, lp, tp) = classify_item(item);
            (g, lp, tp)
        })
        .unwrap_or((false, vec![], vec![]));

    // For type aliases, extract the path of the aliased type so the coverage
    // checker can fall back to the underlying type's impl status.
    let alias_target = if kind == ItemKind::TypeAlias {
        index_item.and_then(|item| {
            if let rustdoc_types::ItemEnum::TypeAlias(ta) = &item.inner {
                alias_target_path(&ta.type_)
            } else {
                None
            }
        })
    } else {
        None
    };

    Some(Item {
        path,
        kind,
        name,
        is_generic,
        lifetime_params,
        type_params,
        alias_target,
        is_unstable: index_item.is_some_and(rustdoc_item_is_unstable),
    })
}

/// Whether a rustdoc item is nightly/unstable (not usable on stable without a feature gate).
#[instrument(skip(item))]
fn rustdoc_item_is_unstable(item: &rustdoc_types::Item) -> bool {
    item.attrs.iter().any(|attr| {
        let rustdoc_types::Attribute::Other(text) = attr else {
            return false;
        };
        text.contains("level: Unstable")
    })
}

/// Extract a human-readable path string from a rustdoc `Type`, used to record
/// what a type alias resolves to. Only handles the common `ResolvedPath` case;
/// returns `None` for function pointers, tuples, and other complex types.
#[instrument(skip(ty))]
fn alias_target_path(ty: &rustdoc_types::Type) -> Option<String> {
    match ty {
        rustdoc_types::Type::ResolvedPath(p) => Some(p.path.clone()),
        _ => None,
    }
}

#[instrument(skip(krate), fields(own_crate_key, prefix_match))]
fn collect_public_module_paths(
    krate: &rustdoc_types::Crate,
    own_crate_key: &str,
    prefix_match: bool,
) -> HashSet<String> {
    krate
        .paths
        .iter()
        .filter_map(|(id, summary)| {
            if !path_matches_scope(&summary.path, own_crate_key, prefix_match)
                || summary.kind != rustdoc_types::ItemKind::Module
            {
                return None;
            }
            let item = krate.index.get(id)?;
            item_is_public(item).then_some(summary.path.join("::"))
        })
        .collect()
}

#[instrument(skip(item, public_module_paths))]
fn item_path_is_publicly_reachable(item: &Item, public_module_paths: &HashSet<String>) -> bool {
    if item.path.len() <= 2 {
        return true;
    }

    for idx in 1..item.path.len() - 1 {
        let module_path = item.path[..=idx].join("::");
        if !public_module_paths.contains(&module_path) {
            debug!(
                item_path = %item.path_str(),
                missing_public_module = %module_path,
                "canonical path is not publicly reachable"
            );
            return false;
        }
    }

    true
}

#[instrument(skip(candidate, incumbent))]
fn item_path_preferred_over(candidate: &[String], incumbent: &[String]) -> bool {
    candidate.len() < incumbent.len()
        || (candidate.len() == incumbent.len() && candidate < incumbent)
}

#[instrument(
    skip(krate, existing_paths),
    fields(own_crate_key, prefix_match, existing_count = existing_paths.len())
)]
fn collect_public_signature_dependency_items(
    krate: &rustdoc_types::Crate,
    own_crate_key: &str,
    prefix_match: bool,
    existing_paths: &HashSet<String>,
) -> Vec<Item> {
    let mut discovered = Vec::new();
    let mut seen = existing_paths.clone();

    for (id, item) in &krate.index {
        match &item.inner {
            rustdoc_types::ItemEnum::Function(function)
                if item_is_public(item)
                    && krate.paths.get(id).is_some_and(|summary| {
                        path_matches_scope(&summary.path, own_crate_key, prefix_match)
                    }) =>
            {
                collect_items_from_function_signature(
                    krate,
                    function,
                    own_crate_key,
                    prefix_match,
                    &mut seen,
                    &mut discovered,
                );
            }
            rustdoc_types::ItemEnum::Trait(trait_item)
                if item_is_public(item)
                    && krate.paths.get(id).is_some_and(|summary| {
                        path_matches_scope(&summary.path, own_crate_key, prefix_match)
                    }) =>
            {
                for child_id in &trait_item.items {
                    let Some(child) = krate.index.get(child_id) else {
                        continue;
                    };
                    if !item_is_public(child) {
                        continue;
                    }
                    if let rustdoc_types::ItemEnum::Function(function) = &child.inner {
                        collect_items_from_function_signature(
                            krate,
                            function,
                            own_crate_key,
                            prefix_match,
                            &mut seen,
                            &mut discovered,
                        );
                    }
                }
            }
            rustdoc_types::ItemEnum::Impl(impl_item)
                if impl_item.trait_.is_none()
                    && inherent_impl_targets_scope(
                        krate,
                        impl_item,
                        own_crate_key,
                        prefix_match,
                    ) =>
            {
                for child_id in &impl_item.items {
                    let Some(child) = krate.index.get(child_id) else {
                        continue;
                    };
                    if !item_is_public(child) {
                        continue;
                    }
                    if let rustdoc_types::ItemEnum::Function(function) = &child.inner {
                        collect_items_from_function_signature(
                            krate,
                            function,
                            own_crate_key,
                            prefix_match,
                            &mut seen,
                            &mut discovered,
                        );
                    }
                }
            }
            _ => {}
        }
    }

    debug!(
        discovered_count = discovered.len(),
        "collected public signature dependency items"
    );

    discovered
}

#[instrument(skip(item))]
pub(super) fn item_is_public(item: &rustdoc_types::Item) -> bool {
    matches!(item.visibility, rustdoc_types::Visibility::Public)
}

#[instrument(skip(krate, impl_item), fields(own_crate_key, prefix_match))]
fn inherent_impl_targets_scope(
    krate: &rustdoc_types::Crate,
    impl_item: &rustdoc_types::Impl,
    own_crate_key: &str,
    prefix_match: bool,
) -> bool {
    let rustdoc_types::Type::ResolvedPath(resolved) = &impl_item.for_ else {
        return false;
    };
    krate
        .paths
        .get(&resolved.id)
        .is_some_and(|summary| path_matches_scope(&summary.path, own_crate_key, prefix_match))
}

#[instrument(
    skip(krate, function, seen, discovered),
    fields(input_count = function.sig.inputs.len(), has_output = function.sig.output.is_some())
)]
fn collect_items_from_function_signature(
    krate: &rustdoc_types::Crate,
    function: &rustdoc_types::Function,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    for (_, input) in &function.sig.inputs {
        collect_items_from_type(krate, input, own_crate_key, prefix_match, seen, discovered);
    }
    if let Some(output) = &function.sig.output {
        collect_items_from_type(krate, output, own_crate_key, prefix_match, seen, discovered);
    }
    collect_items_from_generics(
        krate,
        &function.generics,
        own_crate_key,
        prefix_match,
        seen,
        discovered,
    );

    debug!(
        discovered_count = discovered.len(),
        "processed function signature for dependency discovery"
    );
}

#[instrument(
    skip(krate, ty, seen, discovered),
    fields(type_kind = type_kind_name(ty))
)]
fn collect_items_from_type(
    krate: &rustdoc_types::Crate,
    ty: &rustdoc_types::Type,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    match ty {
        rustdoc_types::Type::ResolvedPath(resolved) => {
            if let Some(summary) = krate.paths.get(&resolved.id) {
                let path = summary.path.join("::");
                if !path_matches_scope(&summary.path, own_crate_key, prefix_match)
                    && !path.starts_with("std::")
                    && !path.starts_with("core::")
                    && !path.starts_with("alloc::")
                {
                    if seen.insert(path) {
                        debug!(
                            discovered_path = %summary.path.join("::"),
                            "discovered signature dependency from resolved type"
                        );
                        if let Some(item) = build_inventory_item(krate, &resolved.id, summary) {
                            discovered.push(item);
                        }
                    }
                } else {
                    debug!(
                        candidate_path = %summary.path.join("::"),
                        in_scope = path_matches_scope(&summary.path, own_crate_key, prefix_match),
                        std_like = path.starts_with("std::")
                            || path.starts_with("core::")
                            || path.starts_with("alloc::"),
                        "skipping resolved type during signature dependency discovery"
                    );
                }
            }
            if let Some(args) = &resolved.args {
                collect_items_from_generic_args(
                    krate,
                    args,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
        }
        rustdoc_types::Type::BorrowedRef { type_, .. }
        | rustdoc_types::Type::RawPointer { type_, .. }
        | rustdoc_types::Type::Slice(type_)
        | rustdoc_types::Type::Array { type_, .. } => {
            collect_items_from_type(krate, type_, own_crate_key, prefix_match, seen, discovered)
        }
        rustdoc_types::Type::Tuple(items) => {
            for item in items {
                collect_items_from_type(krate, item, own_crate_key, prefix_match, seen, discovered);
            }
        }
        rustdoc_types::Type::FunctionPointer(function_pointer) => {
            for (_, input) in &function_pointer.sig.inputs {
                collect_items_from_type(
                    krate,
                    input,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
            if let Some(output) = &function_pointer.sig.output {
                collect_items_from_type(
                    krate,
                    output,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
            collect_items_from_generic_param_defs(
                krate,
                &function_pointer.generic_params,
                own_crate_key,
                prefix_match,
                seen,
                discovered,
            );
        }
        rustdoc_types::Type::DynTrait(dyn_trait) => {
            for bound in &dyn_trait.traits {
                collect_items_from_poly_trait(
                    krate,
                    bound,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
        }
        rustdoc_types::Type::ImplTrait(bounds) => {
            for bound in bounds {
                collect_items_from_generic_bound(
                    krate,
                    bound,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
        }
        rustdoc_types::Type::QualifiedPath {
            self_type,
            trait_,
            args,
            ..
        } => {
            collect_items_from_type(
                krate,
                self_type,
                own_crate_key,
                prefix_match,
                seen,
                discovered,
            );
            if let Some(trait_) = trait_ {
                collect_items_from_path(
                    krate,
                    trait_,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
            if let Some(args) = args {
                collect_items_from_generic_args(
                    krate,
                    args,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
        }
        rustdoc_types::Type::Primitive(_)
        | rustdoc_types::Type::Generic(_)
        | rustdoc_types::Type::Infer => {}
        _ => {}
    }
}

#[instrument(
    skip(krate, path, seen, discovered),
    fields(path = %path.path)
)]
fn collect_items_from_path(
    krate: &rustdoc_types::Crate,
    path: &rustdoc_types::Path,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    if let Some(summary) = krate.paths.get(&path.id) {
        let path_str = summary.path.join("::");
        if !path_matches_scope(&summary.path, own_crate_key, prefix_match)
            && !path_str.starts_with("std::")
            && !path_str.starts_with("core::")
            && !path_str.starts_with("alloc::")
        {
            if seen.insert(path_str) {
                debug!(
                    discovered_path = %summary.path.join("::"),
                    "discovered signature dependency from path"
                );
                if let Some(item) = build_inventory_item(krate, &path.id, summary) {
                    discovered.push(item);
                }
            }
        } else {
            debug!(
                candidate_path = %summary.path.join("::"),
                in_scope = path_matches_scope(&summary.path, own_crate_key, prefix_match),
                std_like = path_str.starts_with("std::")
                    || path_str.starts_with("core::")
                    || path_str.starts_with("alloc::"),
                "skipping path during signature dependency discovery"
            );
        }
    }
    if let Some(args) = &path.args {
        collect_items_from_generic_args(krate, args, own_crate_key, prefix_match, seen, discovered);
    }
}

#[instrument(skip(krate, args, own_crate_key, prefix_match, seen, discovered))]
fn collect_items_from_generic_args(
    krate: &rustdoc_types::Crate,
    args: &rustdoc_types::GenericArgs,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    match args {
        rustdoc_types::GenericArgs::AngleBracketed { args, constraints } => {
            for arg in args {
                if let rustdoc_types::GenericArg::Type(ty) = arg {
                    collect_items_from_type(
                        krate,
                        ty,
                        own_crate_key,
                        prefix_match,
                        seen,
                        discovered,
                    );
                }
            }
            for constraint in constraints {
                if let Some(args) = &constraint.args {
                    collect_items_from_generic_args(
                        krate,
                        args,
                        own_crate_key,
                        prefix_match,
                        seen,
                        discovered,
                    );
                }
                match &constraint.binding {
                    rustdoc_types::AssocItemConstraintKind::Equality(term) => {
                        collect_items_from_term(
                            krate,
                            term,
                            own_crate_key,
                            prefix_match,
                            seen,
                            discovered,
                        );
                    }
                    rustdoc_types::AssocItemConstraintKind::Constraint(bounds) => {
                        for bound in bounds {
                            collect_items_from_generic_bound(
                                krate,
                                bound,
                                own_crate_key,
                                prefix_match,
                                seen,
                                discovered,
                            );
                        }
                    }
                }
            }
        }
        rustdoc_types::GenericArgs::Parenthesized { inputs, output } => {
            for input in inputs {
                collect_items_from_type(
                    krate,
                    input,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
            if let Some(output) = output {
                collect_items_from_type(
                    krate,
                    output,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
        }
        rustdoc_types::GenericArgs::ReturnTypeNotation => {}
    }
}

#[instrument(skip(krate, term, own_crate_key, prefix_match, seen, discovered))]
fn collect_items_from_term(
    krate: &rustdoc_types::Crate,
    term: &rustdoc_types::Term,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    if let rustdoc_types::Term::Type(ty) = term {
        collect_items_from_type(krate, ty, own_crate_key, prefix_match, seen, discovered);
    }
}

#[instrument(skip(krate, bound, own_crate_key, prefix_match, seen, discovered))]
fn collect_items_from_generic_bound(
    krate: &rustdoc_types::Crate,
    bound: &rustdoc_types::GenericBound,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    if let rustdoc_types::GenericBound::TraitBound {
        trait_,
        generic_params,
        ..
    } = bound
    {
        collect_items_from_path(krate, trait_, own_crate_key, prefix_match, seen, discovered);
        collect_items_from_generic_param_defs(
            krate,
            generic_params,
            own_crate_key,
            prefix_match,
            seen,
            discovered,
        );
    }
}

#[instrument(skip(krate, poly_trait, seen, discovered), fields(path = %poly_trait.trait_.path))]
fn collect_items_from_poly_trait(
    krate: &rustdoc_types::Crate,
    poly_trait: &rustdoc_types::PolyTrait,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    collect_items_from_path(
        krate,
        &poly_trait.trait_,
        own_crate_key,
        prefix_match,
        seen,
        discovered,
    );
    collect_items_from_generic_param_defs(
        krate,
        &poly_trait.generic_params,
        own_crate_key,
        prefix_match,
        seen,
        discovered,
    );
}

#[instrument(skip(krate, generic_params, seen, discovered), fields(param_count = generic_params.len()))]
fn collect_items_from_generic_param_defs(
    krate: &rustdoc_types::Crate,
    generic_params: &[rustdoc_types::GenericParamDef],
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    for generic in generic_params {
        match &generic.kind {
            rustdoc_types::GenericParamDefKind::Type {
                bounds, default, ..
            } => {
                for bound in bounds {
                    collect_items_from_generic_bound(
                        krate,
                        bound,
                        own_crate_key,
                        prefix_match,
                        seen,
                        discovered,
                    );
                }
                if let Some(default) = default {
                    collect_items_from_type(
                        krate,
                        default,
                        own_crate_key,
                        prefix_match,
                        seen,
                        discovered,
                    );
                }
            }
            rustdoc_types::GenericParamDefKind::Const { type_, .. } => {
                collect_items_from_type(
                    krate,
                    type_,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
            rustdoc_types::GenericParamDefKind::Lifetime { .. } => {}
        }
    }
}

#[instrument(skip(krate, generics, seen, discovered), fields(param_count = generics.params.len(), predicate_count = generics.where_predicates.len()))]
fn collect_items_from_generics(
    krate: &rustdoc_types::Crate,
    generics: &rustdoc_types::Generics,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    collect_items_from_generic_param_defs(
        krate,
        &generics.params,
        own_crate_key,
        prefix_match,
        seen,
        discovered,
    );
    for predicate in &generics.where_predicates {
        collect_items_from_where_predicate(
            krate,
            predicate,
            own_crate_key,
            prefix_match,
            seen,
            discovered,
        );
    }
}

#[instrument(skip(krate, predicate, own_crate_key, prefix_match, seen, discovered))]
fn collect_items_from_where_predicate(
    krate: &rustdoc_types::Crate,
    predicate: &rustdoc_types::WherePredicate,
    own_crate_key: &str,
    prefix_match: bool,
    seen: &mut HashSet<String>,
    discovered: &mut Vec<Item>,
) {
    match predicate {
        rustdoc_types::WherePredicate::BoundPredicate {
            type_,
            bounds,
            generic_params,
        } => {
            collect_items_from_type(krate, type_, own_crate_key, prefix_match, seen, discovered);
            for bound in bounds {
                collect_items_from_generic_bound(
                    krate,
                    bound,
                    own_crate_key,
                    prefix_match,
                    seen,
                    discovered,
                );
            }
            collect_items_from_generic_param_defs(
                krate,
                generic_params,
                own_crate_key,
                prefix_match,
                seen,
                discovered,
            );
        }
        rustdoc_types::WherePredicate::EqPredicate { lhs, rhs } => {
            collect_items_from_type(krate, lhs, own_crate_key, prefix_match, seen, discovered);
            collect_items_from_term(krate, rhs, own_crate_key, prefix_match, seen, discovered);
        }
        rustdoc_types::WherePredicate::LifetimePredicate { .. } => {}
    }
}

#[instrument(skip(ty))]
fn type_kind_name(ty: &rustdoc_types::Type) -> &'static str {
    match ty {
        rustdoc_types::Type::ResolvedPath(_) => "ResolvedPath",
        rustdoc_types::Type::DynTrait(_) => "DynTrait",
        rustdoc_types::Type::Generic(_) => "Generic",
        rustdoc_types::Type::Primitive(_) => "Primitive",
        rustdoc_types::Type::FunctionPointer(_) => "FunctionPointer",
        rustdoc_types::Type::Tuple(_) => "Tuple",
        rustdoc_types::Type::Slice(_) => "Slice",
        rustdoc_types::Type::Array { .. } => "Array",
        rustdoc_types::Type::ImplTrait(_) => "ImplTrait",
        rustdoc_types::Type::Infer => "Infer",
        rustdoc_types::Type::RawPointer { .. } => "RawPointer",
        rustdoc_types::Type::BorrowedRef { .. } => "BorrowedRef",
        rustdoc_types::Type::QualifiedPath { .. } => "QualifiedPath",
        _ => "Other",
    }
}

/// Map a rustdoc item to our [`ItemKind`], and extract generics info.
#[instrument(skip(item))]
fn classify_item(item: &rustdoc_types::Item) -> (ItemKind, bool, Vec<String>, Vec<String>) {
    match &item.inner {
        rustdoc_types::ItemEnum::Struct(s) => {
            let (lifetime_params, type_params) = extract_generic_params(&s.generics);
            let is_generic = !lifetime_params.is_empty() || !type_params.is_empty();
            (ItemKind::Struct, is_generic, lifetime_params, type_params)
        }
        rustdoc_types::ItemEnum::Enum(e) => {
            let (lifetime_params, type_params) = extract_generic_params(&e.generics);
            let is_generic = !lifetime_params.is_empty() || !type_params.is_empty();
            (ItemKind::Enum, is_generic, lifetime_params, type_params)
        }
        rustdoc_types::ItemEnum::Trait(t) => {
            let (lifetime_params, type_params) = extract_generic_params(&t.generics);
            let is_generic = !lifetime_params.is_empty() || !type_params.is_empty();
            (ItemKind::Trait, is_generic, lifetime_params, type_params)
        }
        rustdoc_types::ItemEnum::TypeAlias(t) => {
            let (lifetime_params, type_params) = extract_generic_params(&t.generics);
            let is_generic = !lifetime_params.is_empty() || !type_params.is_empty();
            (
                ItemKind::TypeAlias,
                is_generic,
                lifetime_params,
                type_params,
            )
        }
        rustdoc_types::ItemEnum::Function(_) => (ItemKind::Function, false, vec![], vec![]),
        rustdoc_types::ItemEnum::Macro(_) => (ItemKind::Macro, false, vec![], vec![]),
        rustdoc_types::ItemEnum::Constant { .. } => (ItemKind::Constant, false, vec![], vec![]),
        rustdoc_types::ItemEnum::Module(_) => (ItemKind::Module, false, vec![], vec![]),
        _ => (ItemKind::Other, false, vec![], vec![]),
    }
}

/// Extract lifetime and type parameter names from a [`Generics`] block.
#[instrument(skip(generics))]
fn extract_generic_params(generics: &rustdoc_types::Generics) -> (Vec<String>, Vec<String>) {
    let mut lifetime_params = Vec::new();
    let mut type_params = Vec::new();

    for param in &generics.params {
        match &param.kind {
            rustdoc_types::GenericParamDefKind::Lifetime { .. } => {
                lifetime_params.push(param.name.clone())
            }
            rustdoc_types::GenericParamDefKind::Type { .. } => type_params.push(param.name.clone()),
            _ => {}
        }
    }

    (lifetime_params, type_params)
}
