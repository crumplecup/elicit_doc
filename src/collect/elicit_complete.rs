use std::collections::HashSet;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocResult, RustdocParseSource};

/// The set of types that have `impl ElicitComplete for T` in a local crate,
/// extracted directly from its rustdoc JSON (not from the inventory heuristic).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ElicitCompleteSet {
    /// Full paths of concrete `ElicitComplete` impls, e.g.:
    /// - `"std::sync::atomic::AtomicBool"` (external type, direct impl)
    /// - `"elicitation::AlignSelect"` (internal type; `crate::` normalized)
    pub concrete: HashSet<String>,
    /// Full paths of factory (generic) `ElicitComplete` impls, e.g.:
    /// - `"elicitation::Tuple3"` (impl over generic params)
    pub factory: HashSet<String>,
}

/// Scan a local crate rustdoc JSON and return the set of types that have an
/// `impl ElicitComplete for T` block, split into concrete and factory impls.
///
/// `json_path` should point to `{workspace}/target/doc/<crate>.json`.
/// `local_crate_name` is the crate whose `crate::` paths should be normalized.
///
/// Paths are resolved via the rustdoc ID→path map so that local-crate
/// types are stored with their canonical module path (e.g.
/// `"elicitation::primitives::tower_types::handles::TowerBalanceHandle"`)
/// matching what [`parse_rustdoc_json`] produces for the source inventory.
#[instrument(skip(json_path), fields(path = %json_path.display()))]
pub fn collect_elicit_complete_paths(
    json_path: &Path,
    local_crate_name: &str,
) -> ElicitDocResult<ElicitCompleteSet> {
    let content =
        std::fs::read_to_string(json_path)?;

    let krate: rustdoc_types::Crate =
        serde_json::from_str(&content).map_err(RustdocParseSource::from)?;

    let mut concrete: HashSet<String> = HashSet::new();
    let mut factory: HashSet<String> = HashSet::new();

    for item in krate.index.values() {
        let rustdoc_types::ItemEnum::Impl(impl_item) = &item.inner else {
            continue;
        };

        // Only care about `impl ElicitComplete for T`
        let is_elicit_complete = impl_item
            .trait_
            .as_ref()
            .map(|t| t.path == "ElicitComplete")
            .unwrap_or(false);

        if !is_elicit_complete {
            continue;
        }

        // Factory: impl has at least one type-parameter
        let is_factory = impl_item
            .generics
            .params
            .iter()
            .any(|p| matches!(p.kind, rustdoc_types::GenericParamDefKind::Type { .. }));

        // Resolve the canonical path via the ID→path map. This handles re-exports
        // correctly: `for_` might say `crate::TowerBalanceHandle` (re-exported),
        // but the paths map gives the canonical full path used in the inventory.
        let path = match &impl_item.for_ {
            rustdoc_types::Type::ResolvedPath(p) => {
                if let Some(summary) = krate.paths.get(&p.id) {
                    // Use the canonical path from the paths map (same as parse_rustdoc_json)
                    summary.path.join("::")
                } else {
                    // Fallback: normalize crate-relative path
                    p.path.replace("crate::", &format!("{local_crate_name}::"))
                }
            }
            rustdoc_types::Type::Primitive(name) => name.clone(),
            _ => continue,
        };

        if is_factory {
            factory.insert(path);
        } else {
            concrete.insert(path);
        }
    }

    tracing::debug!(
        concrete = concrete.len(),
        factory = factory.len(),
        "collected ElicitComplete paths from JSON"
    );

    Ok(ElicitCompleteSet { concrete, factory })
}
