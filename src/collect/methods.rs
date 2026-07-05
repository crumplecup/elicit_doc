use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocResult, RustdocParseSource};

use super::inventory::{collect_public_same_crate_reexport_aliases, item_is_public};

#[instrument]
fn is_user_facing_method(name: &str) -> bool {
    !name.starts_with("__")
        && name != "assert_receiver_is_total_eq"
        && name != "assert_fields_are_eq"
}

/// Collect all public method names for each public type in a rustdoc JSON.
///
/// Returns a map from the canonical type path (as recorded in `krate.paths`)
/// to the set of public method names the type exposes, covering inherent impl
/// methods and explicitly-overridden trait impl methods.
///
/// **Visibility handling:**
/// - Inherent impl methods: only `Visibility::Public` items are included.
/// - Trait impl methods: `Visibility::Default` is accepted alongside `Public`
///   because rustdoc assigns `Default` to associated items of public traits
///   (e.g. `year()`/`month()`/`day()` from `impl Datelike for NaiveDateTime`).
///
/// **Skipped (noise reduction):**
/// - Synthetic impls (`is_synthetic: true`) — auto-traits (Send, Sync, Sized)
///   have no user-callable methods.
/// - Blanket impls (`blanket_impl: Some(...)`) — too broad; every type that
///   implements `Display` would pick up `to_string()` from the blanket `ToString`
///   impl, producing noise rather than actionable signal.
/// - `provided_trait_methods` — default implementations inherited without
///   override (`clone_from`, `ne`, `ge`, `le`, `hash_slice`, etc.).  Shadow
///   types receive these for free when they implement the same trait, so they
///   add no checklist work.
/// - Methods whose names start with `__` — compiler-generated comparison chain
///   helpers (`__chaining_ge`, `__chaining_lt`, …).
/// - `assert_receiver_is_total_eq` / `assert_fields_are_eq` — static
///   assertions injected by `#[derive(Eq)]`; never called by users.
#[instrument(skip(json_path), fields(path = %json_path.display()))]
pub fn collect_type_methods(
    json_path: &Path,
) -> ElicitDocResult<HashMap<String, BTreeSet<String>>> {
    let content =
        std::fs::read_to_string(json_path)?;
    let krate: rustdoc_types::Crate =
        serde_json::from_str(&content).map_err(RustdocParseSource::from)?;

    let mut methods: HashMap<String, BTreeSet<String>> = HashMap::new();

    for item in krate.index.values() {
        let rustdoc_types::ItemEnum::Impl(impl_item) = &item.inner else {
            continue;
        };
        if impl_item.is_synthetic || impl_item.blanket_impl.is_some() {
            continue;
        }
        let rustdoc_types::Type::ResolvedPath(resolved) = &impl_item.for_ else {
            continue;
        };
        let Some(summary) = krate.paths.get(&resolved.id) else {
            continue;
        };
        let type_path = summary.path.join("::");
        let entry = methods.entry(type_path.clone()).or_default();

        let in_trait_impl = impl_item.trait_.is_some();
        let impl_item_count = impl_item.items.len();
        tracing::trace!(
            type_path,
            in_trait_impl,
            impl_item_count,
            "scanning impl block"
        );
        for method_id in &impl_item.items {
            let Some(method_item) = krate.index.get(method_id) else {
                tracing::trace!(type_path, ?method_id, "method id not in index (external)");
                continue;
            };
            // Trait impl methods are associated items of a public trait, so
            // rustdoc assigns them Visibility::Default (not Visibility::Public).
            // Accept Default as effectively public in that context.
            let visible = if in_trait_impl {
                matches!(
                    method_item.visibility,
                    rustdoc_types::Visibility::Public | rustdoc_types::Visibility::Default
                )
            } else {
                item_is_public(method_item)
            };
            let name = method_item.name.as_deref().unwrap_or("?");
            let is_fn = matches!(method_item.inner, rustdoc_types::ItemEnum::Function(_));
            let user_facing = is_fn && is_user_facing_method(name);
            tracing::trace!(
                type_path,
                name,
                visible,
                is_fn,
                user_facing,
                "evaluating method"
            );
            if !visible || !is_fn || !user_facing {
                continue;
            }
            entry.insert(name.to_owned());
        }
        // provided_trait_methods (inherited defaults) intentionally omitted:
        // shadow types get them for free by implementing the same trait.
    }

    tracing::debug!(types = methods.len(), "collected type methods from JSON");

    Ok(methods)
}

/// Build a map of `trait_canonical_path → set of implementing type bare names` from a rustdoc
/// JSON file.
///
/// Only concrete (non-blanket, non-synthetic) trait impls are included.  The bare name is the
/// last `::` segment of the implementing type's path, which matches the shadow crate's naming
/// convention (shadow types share the same bare name as their upstream counterpart).
#[tracing::instrument(fields(json = %json_path.display()))]
pub fn collect_trait_impl_map(
    json_path: &Path,
) -> ElicitDocResult<HashMap<String, BTreeSet<String>>> {
    let content =
        std::fs::read_to_string(json_path)?;
    let krate: rustdoc_types::Crate =
        serde_json::from_str(&content).map_err(RustdocParseSource::from)?;

    // Derive the crate name from the root module item so we can build reexport aliases.
    let own_crate = krate
        .index
        .get(&krate.root)
        .and_then(|item| item.name.as_deref())
        .unwrap_or("")
        .replace('-', "_");

    tracing::debug!(crate_name = %own_crate, "building trait impl map");

    // Build reexport aliases: target_id → public path (e.g. chrono::Datelike).
    // This mirrors what extract_items does so our trait paths match inventory paths.
    let aliases = collect_public_same_crate_reexport_aliases(&krate, &own_crate, false);
    let alias_path: HashMap<&rustdoc_types::Id, Vec<String>> = aliases
        .iter()
        .map(|(id, item)| (id, item.path.clone()))
        .collect();

    tracing::debug!(alias_count = alias_path.len(), "reexport aliases loaded");

    let mut map: HashMap<String, BTreeSet<String>> = HashMap::new();

    for item in krate.index.values() {
        let rustdoc_types::ItemEnum::Impl(impl_item) = &item.inner else {
            continue;
        };
        if impl_item.is_synthetic || impl_item.blanket_impl.is_some() {
            continue;
        }
        let Some(trait_) = &impl_item.trait_ else {
            continue;
        };

        // Prefer the public reexport alias path (e.g. chrono::Datelike) over the
        // canonical internal path (e.g. chrono::traits::Datelike) so keys match
        // the inventory item_path format.
        let alias_resolved = alias_path.get(&trait_.id).map(|p| p.join("::"));
        let krate_paths_resolved = krate.paths.get(&trait_.id).map(|s| s.path.join("::"));
        let trait_path = alias_resolved
            .clone()
            .or_else(|| krate_paths_resolved.clone())
            .unwrap_or_else(|| trait_.path.clone());

        let rustdoc_types::Type::ResolvedPath(resolved) = &impl_item.for_ else {
            continue;
        };
        let Some(summary) = krate.paths.get(&resolved.id) else {
            continue;
        };
        let Some(bare_name) = summary.path.last().cloned() else {
            continue;
        };

        // At trace level: show the full path resolution for every impl so key
        // mismatches between shadow and target are diagnosable from logs.
        tracing::trace!(
            used_name = %trait_.path,
            alias_resolved = ?alias_resolved,
            krate_paths_resolved = ?krate_paths_resolved,
            chosen_key = %trait_path,
            for_type = %bare_name,
            "resolved trait impl key"
        );

        map.entry(trait_path).or_default().insert(bare_name);
    }

    tracing::debug!(
        trait_count = map.len(),
        "collected trait impl map from JSON"
    );

    Ok(map)
}
