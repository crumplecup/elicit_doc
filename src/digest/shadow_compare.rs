//! Shadow mirror compare digest — upstream vs `elicit_*` inventories.

use std::collections::{HashMap, HashSet};
use tracing::instrument;

use serde::{Deserialize, Serialize};

use crate::digest::stats::{InventorySurfaceStats, SurfaceParadigm, inventory_surface_stats};
use crate::gaps::is_shadow_infrastructure_name;
use crate::inventory::{Inventory, Item, ItemKind};

/// Pre-assess mirror comparison for one upstream ↔ shadow pair.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShadowMirrorCompare {
    pub target_cache_key: String,
    pub shadow_cache_key: String,
    pub target_crate: String,
    pub shadow_crate: String,
    pub target: InventorySurfaceStats,
    pub shadow: InventorySurfaceStats,
    pub matched_mirror_slots: usize,
    pub upstream_not_mirrored: usize,
    pub shadow_only_total: usize,
    pub shadow_only_infrastructure: usize,
    pub shadow_only_possibly_stale: usize,
    pub same_bare_name_diff_kind: usize,
}

#[instrument(skip(target, target_cache_key, shadow, shadow_cache_key))]
pub fn build_shadow_mirror_compare(
    target: &Inventory,
    target_cache_key: &str,
    shadow: &Inventory,
    shadow_cache_key: &str,
) -> ShadowMirrorCompare {
    let target_stats = inventory_surface_stats(target, target_cache_key, SurfaceParadigm::Upstream);
    let shadow_stats =
        inventory_surface_stats(shadow, shadow_cache_key, SurfaceParadigm::ShadowMirror);

    let shadow_by_name = index_assessable_by_name(shadow);
    let mut matched_shadow_paths = HashSet::new();
    let mut matched_mirror_slots = 0usize;
    let mut upstream_not_mirrored = 0usize;

    for target_item in assessable_items(target) {
        if let Some(shadow_item) = find_mirror_match(target_item, &shadow_by_name) {
            matched_mirror_slots += 1;
            matched_shadow_paths.insert(shadow_item.path_str());
        } else {
            upstream_not_mirrored += 1;
        }
    }

    let mut shadow_only_total = 0usize;
    let mut shadow_only_infrastructure = 0usize;
    for shadow_item in assessable_items(shadow) {
        if matched_shadow_paths.contains(&shadow_item.path_str()) {
            continue;
        }
        shadow_only_total += 1;
        if is_shadow_infrastructure_name(&shadow_item.name) {
            shadow_only_infrastructure += 1;
        }
    }

    let same_bare_name_diff_kind = count_bare_name_kind_mismatches(target, shadow);

    ShadowMirrorCompare {
        target_cache_key: target_cache_key.to_string(),
        shadow_cache_key: shadow_cache_key.to_string(),
        target_crate: target.crate_name.clone(),
        shadow_crate: shadow.crate_name.clone(),
        target: target_stats,
        shadow: shadow_stats,
        matched_mirror_slots,
        upstream_not_mirrored,
        shadow_only_total,
        shadow_only_infrastructure,
        shadow_only_possibly_stale: shadow_only_total.saturating_sub(shadow_only_infrastructure),
        same_bare_name_diff_kind,
    }
}

#[instrument(skip(inventory))]
fn assessable_items(inventory: &Inventory) -> impl Iterator<Item = &Item> {
    inventory
        .items
        .iter()
        .filter(|item| item.counts_toward_api_surface())
}

#[instrument(skip(inventory))]
fn index_assessable_by_name(inventory: &Inventory) -> HashMap<&str, Vec<&Item>> {
    let mut map: HashMap<&str, Vec<&Item>> = HashMap::new();
    for item in assessable_items(inventory) {
        map.entry(item.name.as_str()).or_default().push(item);
    }
    map
}

#[instrument]
fn find_mirror_match<'a>(
    target_item: &Item,
    shadow_by_name: &HashMap<&str, Vec<&'a Item>>,
) -> Option<&'a Item> {
    let candidates = shadow_by_name.get(target_item.name.as_str())?;
    candidates
        .iter()
        .find(|candidate| candidate.kind == target_item.kind)
        .or_else(|| candidates.first())
        .copied()
}

#[instrument(skip(target, shadow))]
fn count_bare_name_kind_mismatches(target: &Inventory, shadow: &Inventory) -> usize {
    let target_kinds = bare_name_kind_sets(target);
    let shadow_kinds = bare_name_kind_sets(shadow);

    target_kinds
        .iter()
        .filter_map(|(name, target_set)| {
            let shadow_set = shadow_kinds.get(name)?;
            if target_set.is_disjoint(shadow_set) {
                Some(())
            } else {
                None
            }
        })
        .count()
}

#[instrument(skip(inventory))]
fn bare_name_kind_sets(inventory: &Inventory) -> HashMap<String, HashSet<ItemKind>> {
    let mut map: HashMap<String, HashSet<ItemKind>> = HashMap::new();
    for item in assessable_items(inventory) {
        map.entry(item.name.clone()).or_default().insert(item.kind);
    }
    map
}

#[instrument]
pub fn render_shadow_mirror_compare_markdown(compare: &ShadowMirrorCompare) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Shadow mirror compare: {} ↔ {}\n\n",
        compare.target_crate, compare.shadow_crate
    ));
    out.push_str(
        "_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._\n\n",
    );
    out.push_str(&format!(
        "- Target cache key: `{}`\n",
        compare.target_cache_key
    ));
    out.push_str(&format!(
        "- Shadow cache key: `{}`\n\n",
        compare.shadow_cache_key
    ));

    out.push_str("## Surface by kind\n\n");
    out.push_str("| Kind | Upstream | Shadow | Δ shadow−upstream |\n");
    out.push_str("|------|--------:|-------:|------------------:|\n");
    write_kind_row(
        &mut out,
        "Struct",
        compare.target.kinds.structs,
        compare.shadow.kinds.structs,
    );
    write_kind_row(
        &mut out,
        "Enum",
        compare.target.kinds.enums,
        compare.shadow.kinds.enums,
    );
    write_kind_row(
        &mut out,
        "TypeAlias",
        compare.target.kinds.type_aliases,
        compare.shadow.kinds.type_aliases,
    );
    write_kind_row(
        &mut out,
        "Trait",
        compare.target.kinds.traits,
        compare.shadow.kinds.traits,
    );
    write_kind_row(
        &mut out,
        "Function",
        compare.target.kinds.functions,
        compare.shadow.kinds.functions,
    );
    write_kind_row(
        &mut out,
        "Macro",
        compare.target.kinds.macros,
        compare.shadow.kinds.macros,
    );
    write_kind_row(
        &mut out,
        "Constant",
        compare.target.kinds.constants,
        compare.shadow.kinds.constants,
    );
    write_kind_row(
        &mut out,
        "Other",
        compare.target.kinds.other,
        compare.shadow.kinds.other,
    );
    write_kind_row(
        &mut out,
        "**Types total**",
        compare.target.kinds.types_total(),
        compare.shadow.kinds.types_total(),
    );
    write_kind_row(
        &mut out,
        "**Assessable total**",
        compare.target.kinds.assessable_total(),
        compare.shadow.kinds.assessable_total(),
    );

    out.push_str("\n## Function breakdown (upstream)\n\n");
    out.push_str("| Role | Count |\n|------|------:|\n");
    out.push_str(&format!(
        "| Free functions | {} |\n",
        compare.target.functions.free_functions
    ));
    out.push_str(&format!(
        "| Inherent methods | {} |\n",
        compare.target.functions.inherent_methods
    ));
    out.push_str(&format!(
        "| Trait methods | {} |\n\n",
        compare.target.functions.trait_methods
    ));

    out.push_str("## Mirror readiness (name + kind heuristic)\n\n");
    out.push_str("| Metric | Count |\n|--------|------:|\n");
    out.push_str(&format!(
        "| Matched mirror slots | {} |\n",
        compare.matched_mirror_slots
    ));
    out.push_str(&format!(
        "| Upstream not mirrored | {} |\n",
        compare.upstream_not_mirrored
    ));
    out.push_str(&format!(
        "| Shadow-only (total) | {} |\n",
        compare.shadow_only_total
    ));
    out.push_str(&format!(
        "| Shadow-only (infrastructure) | {} |\n",
        compare.shadow_only_infrastructure
    ));
    out.push_str(&format!(
        "| Shadow-only (possibly stale) | {} |\n",
        compare.shadow_only_possibly_stale
    ));
    out.push_str(&format!(
        "| Same bare name, disjoint kinds | {} |\n",
        compare.same_bare_name_diff_kind
    ));

    let potential_pct = if compare.target.kinds.assessable_total() == 0 {
        0.0
    } else {
        100.0 * compare.matched_mirror_slots as f32 / compare.target.kinds.assessable_total() as f32
    };
    out.push_str(&format!(
        "\n_Pre-assess mirror coverage potential: {:.1}% ({}/{} assessable upstream items have a shadow name match)._\n",
        potential_pct,
        compare.matched_mirror_slots,
        compare.target.kinds.assessable_total()
    ));

    out
}

#[instrument(skip(out, label, target, shadow))]
fn write_kind_row(out: &mut String, label: &str, target: usize, shadow: usize) {
    let delta = shadow as i64 - target as i64;
    let delta_display = if delta > 0 {
        format!("+{delta}")
    } else {
        delta.to_string()
    };
    out.push_str(&format!(
        "| {label} | {target} | {shadow} | {delta_display} |\n"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{Item, ItemKind};

    fn item(path: &[&str], kind: ItemKind) -> Item {
        let path: Vec<String> = path.iter().map(|s| (*s).to_string()).collect();
        let name = path.last().cloned().unwrap_or_default();
        Item {
            path,
            kind,
            name,
            is_generic: false,
            lifetime_params: Vec::new(),
            type_params: Vec::new(),
            alias_target: None,
            is_unstable: false,
        }
    }

    fn inv(name: &str, items: Vec<Item>) -> Inventory {
        Inventory {
            crate_name: name.to_string(),
            crate_version: "1".to_string(),
            items,
        }
    }

    #[test]
    fn mirror_compare_counts_matches_and_extras() {
        let target = inv(
            "reqwest",
            vec![
                item(&["reqwest", "Client"], ItemKind::Struct),
                item(&["reqwest", "Error"], ItemKind::Enum),
            ],
        );
        let shadow = inv(
            "elicit_reqwest",
            vec![
                item(&["elicit_reqwest", "Client"], ItemKind::Struct),
                item(&["elicit_reqwest", "ClientPlugin"], ItemKind::Struct),
            ],
        );

        let compare = build_shadow_mirror_compare(
            &target,
            "shadow-dep-elicit_reqwest-reqwest",
            &shadow,
            "member-elicit_reqwest",
        );
        assert_eq!(compare.matched_mirror_slots, 1);
        assert_eq!(compare.upstream_not_mirrored, 1);
        assert_eq!(compare.shadow_only_total, 1);
        assert_eq!(compare.shadow_only_infrastructure, 1);
    }
}
