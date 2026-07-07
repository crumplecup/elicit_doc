use std::collections::{HashMap, HashSet};
use std::path::Path;

use tracing::instrument;

use super::types::{ELICIT_COMPLETE_SUPERTRAITS, TraitPrereqs};
use crate::error::{ElicitDocResult, RustdocParseSource};
use crate::inventory::{Inventory, Item};

/// Scan a rustdoc JSON file and return a map from canonical type path to
/// [`TraitPrereqs`] recording which of the 8 `ElicitComplete` supertraits each
/// type already implements.
///
/// Pass the same `own_crate` / `prefix_match` arguments used for the companion
/// `crate::parse_rustdoc_json` call so that only items in scope are considered.
#[instrument(skip(json_path), fields(path = %json_path.display(), own_crate))]
pub fn collect_trait_prereqs(
    json_path: &Path,
    own_crate: &str,
    prefix_match: bool,
) -> ElicitDocResult<HashMap<String, TraitPrereqs>> {
    let own_crate_normalized = own_crate.replace('-', "_");
    let own_crate_key = own_crate_normalized.as_str();
    collect_trait_prereqs_matching(json_path, |path| {
        let first = path.first().map(String::as_str).unwrap_or("");
        if prefix_match {
            first.starts_with(own_crate_key)
        } else {
            first == own_crate_key
        }
    })
}

/// Scan a rustdoc JSON file and collect trait prereqs for the concrete type paths
/// tracked in `inventory`, including foreign types pulled in from public signatures.
///
/// Many crates define types in private sub-modules and re-export them at a
/// shorter public path (e.g. `chrono::naive::date::NaiveDate` →
/// `chrono::NaiveDate`).  The inventory records the public re-export path, but
/// rustdoc JSON records the canonical private-module path in `krate.paths`.
/// This function builds a normalisation map so that trait impls found at the
/// private-module path are recorded under the public inventory path.
#[instrument(skip(json_path, inventory), fields(path = %json_path.display(), crate_name = %inventory.crate_name))]
pub fn collect_trait_prereqs_for_inventory(
    json_path: &Path,
    inventory: &Inventory,
) -> ElicitDocResult<HashMap<String, TraitPrereqs>> {
    let content = std::fs::read_to_string(json_path)?;
    let krate = RustdocParseSource::parse_crate_json(&content)?;

    let tracked_paths = inventory_trait_match_paths(inventory);
    let canonical_map = build_canonical_to_inventory_map(&krate, inventory);

    // Accept both the inventory's public paths and their private-module canonical
    // equivalents so that impls recorded at either path are captured.
    let extended: HashSet<String> = tracked_paths
        .iter()
        .cloned()
        .chain(canonical_map.keys().cloned())
        .collect();

    tracing::debug!(
        tracked = tracked_paths.len(),
        canonical_aliases = canonical_map.len(),
        "built path sets for prereq scan"
    );

    Ok(scan_krate_for_prereqs(
        &krate,
        |path| extended.contains(&path.join("::")),
        |p| canonical_map.get(&p).cloned().unwrap_or(p),
    ))
}

/// Scan a pre-parsed rustdoc [`Crate`] and return a map from (normalised) type
/// path to [`TraitPrereqs`].
///
/// `include_path` decides whether a type's canonical path (from `krate.paths`)
/// should be recorded at all.  `normalize_path` then maps that canonical path
/// to the key used in the result — callers use this to coerce private-module
/// paths (e.g. `chrono::naive::date::NaiveDate`) back to the public path the
/// inventory tracks (`chrono::NaiveDate`).
#[instrument(skip(krate, include_path, normalize_path))]
fn scan_krate_for_prereqs<F, N>(
    krate: &rustdoc_types::Crate,
    mut include_path: F,
    mut normalize_path: N,
) -> HashMap<String, TraitPrereqs>
where
    F: FnMut(&[String]) -> bool,
    N: FnMut(String) -> String,
{
    let mut map: HashMap<String, TraitPrereqs> = HashMap::new();

    for item in krate.index.values() {
        let rustdoc_types::ItemEnum::Impl(impl_item) = &item.inner else {
            continue;
        };

        let Some(trait_) = &impl_item.trait_ else {
            continue;
        };

        let trait_short = trait_.path.split("::").last().unwrap_or("");
        if !ELICIT_COMPLETE_SUPERTRAITS.contains(&trait_short) {
            continue;
        }

        // Resolve the implementing type to its canonical path.
        let rustdoc_types::Type::ResolvedPath(rp) = &impl_item.for_ else {
            continue;
        };
        let Some(summary) = krate.paths.get(&rp.id) else {
            continue;
        };
        if !include_path(&summary.path) {
            continue;
        }

        let type_path = normalize_path(summary.path.join("::"));
        let prereqs = map.entry(type_path).or_default();
        match trait_short {
            "Serialize" => prereqs.serialize = true,
            "Deserialize" => prereqs.deserialize = true,
            "JsonSchema" => prereqs.json_schema = true,
            "Elicitation" => prereqs.elicitation_trait = true,
            "ElicitIntrospect" => prereqs.elicit_introspect = true,
            "ElicitSpec" => prereqs.elicit_spec = true,
            "ElicitPromptTree" => prereqs.elicit_prompt_tree = true,
            "ToCodeLiteral" => prereqs.to_code_literal = true,
            _ => {}
        }
    }

    tracing::debug!(
        types_with_prereqs = map.len(),
        "collected trait prereqs from JSON"
    );

    map
}

#[instrument(skip(json_path, include_path))]
fn collect_trait_prereqs_matching<F>(
    json_path: &Path,
    include_path: F,
) -> ElicitDocResult<HashMap<String, TraitPrereqs>>
where
    F: FnMut(&[String]) -> bool,
{
    let content = std::fs::read_to_string(json_path)?;
    let krate = RustdocParseSource::parse_crate_json(&content)?;
    Ok(scan_krate_for_prereqs(&krate, include_path, |p| p))
}

/// Build a map from canonical (potentially private-module) paths to the
/// corresponding public paths recorded in the inventory.
///
/// Crates like chrono define types in private sub-modules
/// (e.g. `chrono::naive::date::NaiveDate`) and re-export them at a shorter
/// public path (`chrono::NaiveDate`).  Rustdoc JSON records the canonical
/// private path, so this map lets the prereq scanner coerce those paths back
/// to the public form the inventory tracks.
///
/// Matching is done by `(crate_prefix, bare_name)`.  Pairs where the bare
/// name is not unique within the crate are excluded to avoid false positives.
#[instrument(skip(inventory))]
fn build_canonical_to_inventory_map(
    krate: &rustdoc_types::Crate,
    inventory: &Inventory,
) -> HashMap<String, String> {
    let inv_crate = inventory.crate_name.replace('-', "_");

    // Count how many inventory items share each (crate_prefix, bare_name) key.
    let mut name_counts: HashMap<(String, String), usize> = HashMap::new();
    for item in inventory.type_items() {
        let prefix = item.path.first().cloned().unwrap_or_default();
        *name_counts.entry((prefix, item.name.clone())).or_insert(0) += 1;
    }

    // Build index of unique (crate_prefix, bare_name) → inventory public path.
    let mut by_key: HashMap<(String, String), String> = HashMap::new();
    for item in inventory.type_items() {
        let prefix = item.path.first().cloned().unwrap_or_default();
        let key = (prefix, item.name.clone());
        if name_counts.get(&key).copied() == Some(1) {
            by_key.insert(key, item.path_str());
        }
    }

    // For each type in krate.paths whose first segment matches the inventory
    // crate, check whether its canonical path differs from the inventory path.
    let mut map = HashMap::new();
    for summary in krate.paths.values() {
        let prefix = summary.path.first().cloned().unwrap_or_default();
        if prefix != inv_crate && !prefix.starts_with(&inv_crate) {
            continue;
        }
        let bare_name = summary.path.last().cloned().unwrap_or_default();
        let key = (prefix, bare_name);
        if let Some(inv_path) = by_key.get(&key) {
            let canonical = summary.path.join("::");
            if &canonical != inv_path {
                map.insert(canonical, inv_path.clone());
            }
        }
    }

    map
}

#[instrument(skip(inventory))]
fn inventory_trait_match_paths(inventory: &Inventory) -> HashSet<String> {
    let mut paths: HashSet<String> = inventory.type_items().map(Item::path_str).collect();
    let crate_root = inventory.crate_name.replace('-', "_");
    let mut name_counts: HashMap<&str, usize> = HashMap::new();

    for item in inventory.type_items() {
        *name_counts.entry(item.name.as_str()).or_insert(0) += 1;
    }

    for item in inventory.type_items() {
        if item.path.first().map(String::as_str) != Some(crate_root.as_str()) {
            continue;
        }
        if name_counts.get(item.name.as_str()).copied() != Some(1) {
            continue;
        }
        paths.insert(format!("{crate_root}::{}", item.name));
    }

    paths
}
