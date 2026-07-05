//! [`ShadowReport`] construction — diff target inventory against shadow inventory.

use std::collections::{BTreeSet, HashMap, HashSet};

use tracing::instrument;

use crate::collect::{ElicitCompleteSet, TraitPrereqs};
use crate::inventory::{Inventory, ItemKind};

use super::matching::{
    counts_toward_shadow_coverage, find_drift_match, methods_for_path, normalize_name,
    trait_impls_for_path,
};
use super::types::{
    ShadowBuildMaps, ShadowReport, ShadowRow, ShadowStatus, TraitImplCoverage, TypeMethodCoverage,
};
use super::verification::{
    shadow_can_be_direct, shadow_impl_status, shadow_missing_external_traits,
    shadow_missing_our_traits, shadow_verification_gap,
};

/// Build a [`ShadowReport`] by diffing `target` against `shadow`.
///
/// Coverage is determined by **exact bare name match**: `egui::Vec2` is covered
/// only by a shadow item also named `Vec2` (module path doesn't matter).
/// `EguiVec2` does NOT cover `Vec2` — that is a naming error, not a mirror.
///
/// Drift detection runs separately on unmatched items and flags probable renames
/// with edit-distance heuristics (shown as `Drifted`, not `Covered`).
///
/// When `target_methods` and `shadow_methods` are provided, the report also
/// includes per-type method-level coverage in `method_coverage`.  Both maps
/// should be keyed by the canonical type path from `krate.paths`.  Pass
/// empty maps to skip method diff.
#[instrument(
    skip(target, shadow, shadow_complete, shadow_prereqs, maps),
    fields(target = %target.crate_name, shadow = %shadow.crate_name)
)]
pub fn build_shadow_report(
    target: &Inventory,
    shadow: &Inventory,
    shadow_complete: &ElicitCompleteSet,
    shadow_prereqs: &HashMap<String, TraitPrereqs>,
    maps: &ShadowBuildMaps<'_>,
) -> ShadowReport {
    let target_methods = maps.target_methods;
    let shadow_methods = maps.shadow_methods;
    let target_trait_impls = maps.target_trait_impls;
    let shadow_trait_impls = maps.shadow_trait_impls;
    // Exact name → shadow item (same kind wins over cross-kind collision).
    // We collect all shadow items by bare name; if multiple items share a name,
    // prefer the one whose kind matches the target item at lookup time.
    let mut shadow_by_name: HashMap<&str, Vec<&crate::inventory::Item>> = HashMap::new();
    for item in &shadow.items {
        if !counts_toward_shadow_coverage(item) {
            continue;
        }
        shadow_by_name
            .entry(item.name.as_str())
            .or_default()
            .push(item);
    }

    // Normalized map used only for drift detection (not coverage).
    let mut shadow_normalized: HashMap<String, Vec<&crate::inventory::Item>> = HashMap::new();
    for item in &shadow.items {
        if !counts_toward_shadow_coverage(item) {
            continue;
        }
        shadow_normalized
            .entry(normalize_name(&item.name))
            .or_default()
            .push(item);
    }

    let mut rows: Vec<ShadowRow> = Vec::new();

    for target_item in &target.items {
        if !counts_toward_shadow_coverage(target_item) {
            continue;
        }
        // Exact name match — kind-preferred, any accepted
        let exact = shadow_by_name
            .get(target_item.name.as_str())
            .and_then(|candidates| {
                candidates
                    .iter()
                    .find(|c| c.kind == target_item.kind)
                    .or_else(|| candidates.first())
                    .copied()
            });

        if let Some(shadow_item) = exact {
            rows.push(ShadowRow {
                item_path: target_item.path_str(),
                item_kind: target_item.kind,
                status: ShadowStatus::Covered,
                shadow_item: shadow_item.path_str(),
                drift_confidence: String::new(),
                shadow_elicit_impl: shadow_impl_status(shadow_item, shadow_complete).to_string(),
                shadow_can_be_direct: shadow_can_be_direct(shadow_item, shadow_prereqs),
                shadow_missing_external_traits: shadow_missing_external_traits(
                    shadow_item,
                    shadow_prereqs,
                ),
                shadow_missing_our_traits: shadow_missing_our_traits(shadow_item, shadow_prereqs),
                notes: String::new(),
            });
        } else if let Some((shadow_item, confidence)) =
            find_drift_match(target_item, &shadow_normalized)
        {
            rows.push(ShadowRow {
                item_path: target_item.path_str(),
                item_kind: target_item.kind,
                status: ShadowStatus::Drifted,
                shadow_item: shadow_item.path_str(),
                drift_confidence: format!("{confidence:.2}"),
                shadow_elicit_impl: shadow_impl_status(shadow_item, shadow_complete).to_string(),
                shadow_can_be_direct: shadow_can_be_direct(shadow_item, shadow_prereqs),
                shadow_missing_external_traits: shadow_missing_external_traits(
                    shadow_item,
                    shadow_prereqs,
                ),
                shadow_missing_our_traits: shadow_missing_our_traits(shadow_item, shadow_prereqs),
                notes: "probable rename".to_string(),
            });
        } else {
            rows.push(ShadowRow {
                item_path: target_item.path_str(),
                item_kind: target_item.kind,
                status: ShadowStatus::Missing,
                shadow_item: String::new(),
                drift_confidence: String::new(),
                shadow_elicit_impl: String::new(),
                shadow_can_be_direct: String::new(),
                shadow_missing_external_traits: String::new(),
                shadow_missing_our_traits: String::new(),
                notes: String::new(),
            });
        }
    }

    // Extra items: in shadow but not matched to any target
    let matched_shadow_paths: HashSet<String> = rows
        .iter()
        .filter(|r| matches!(r.status, ShadowStatus::Covered | ShadowStatus::Drifted))
        .map(|r| r.shadow_item.clone())
        .collect();

    for shadow_item in &shadow.items {
        if !counts_toward_shadow_coverage(shadow_item) {
            continue;
        }
        if !matched_shadow_paths.contains(&shadow_item.path_str()) {
            rows.push(ShadowRow {
                item_path: shadow_item.path_str(),
                item_kind: shadow_item.kind,
                status: ShadowStatus::Extra,
                shadow_item: String::new(),
                drift_confidence: String::new(),
                shadow_elicit_impl: String::new(),
                shadow_can_be_direct: String::new(),
                shadow_missing_external_traits: String::new(),
                shadow_missing_our_traits: String::new(),
                notes: "in shadow, not in target".to_string(),
            });
        }
    }

    rows.sort_by(|a, b| a.item_path.cmp(&b.item_path));

    let covered_count = rows
        .iter()
        .filter(|r| r.status == ShadowStatus::Covered)
        .count();
    let missing_count = rows
        .iter()
        .filter(|r| r.status == ShadowStatus::Missing)
        .count();
    let extra_count = rows
        .iter()
        .filter(|r| r.status == ShadowStatus::Extra)
        .count();
    let drifted_count = rows
        .iter()
        .filter(|r| r.status == ShadowStatus::Drifted)
        .count();
    let total_target = target
        .items
        .iter()
        .filter(|item| counts_toward_shadow_coverage(item))
        .count();
    let coverage_pct = if total_target == 0 {
        100.0
    } else {
        (covered_count + drifted_count) as f32 / total_target as f32 * 100.0
    };
    let verification_gap_count = rows.iter().filter(|r| shadow_verification_gap(r)).count();

    // Method-level diff for all Covered / Drifted type pairs.
    let method_coverage = if target_methods.is_empty() && shadow_methods.is_empty() {
        Vec::new()
    } else {
        rows.iter()
            .filter(|r| {
                matches!(r.status, ShadowStatus::Covered | ShadowStatus::Drifted)
                    && r.item_kind.is_type()
            })
            .map(|r| {
                let up = methods_for_path(&r.item_path, target_methods);
                let sh = methods_for_path(&r.shadow_item, shadow_methods);
                let mut covered: Vec<String> = up.intersection(&sh).cloned().collect();
                let mut missing: Vec<String> = up.difference(&sh).cloned().collect();
                let mut extra: Vec<String> = sh.difference(&up).cloned().collect();
                covered.sort();
                missing.sort();
                extra.sort();
                TypeMethodCoverage {
                    upstream_type: r.item_path.clone(),
                    shadow_type: r.shadow_item.clone(),
                    covered,
                    missing,
                    extra,
                }
            })
            .collect()
    };

    // Method list for upstream types that have no shadow yet.
    let missing_type_methods: Vec<TypeMethodCoverage> = if target_methods.is_empty() {
        Vec::new()
    } else {
        rows.iter()
            .filter(|r| r.status == ShadowStatus::Missing && r.item_kind.is_type())
            .filter_map(|r| {
                let up = methods_for_path(&r.item_path, target_methods);
                if up.is_empty() {
                    return None;
                }
                let mut missing: Vec<String> = up.into_iter().collect();
                missing.sort();
                Some(TypeMethodCoverage {
                    upstream_type: r.item_path.clone(),
                    shadow_type: String::new(),
                    covered: Vec::new(),
                    missing,
                    extra: Vec::new(),
                })
            })
            .collect()
    };

    // Bare names of shadow types that exist (Covered or Drifted), used to filter which
    // upstream implementors are relevant to report on.
    let shadow_bare_names: HashSet<String> = rows
        .iter()
        .filter(|r| matches!(r.status, ShadowStatus::Covered | ShadowStatus::Drifted))
        .filter_map(|r| r.item_path.split("::").last().map(str::to_owned))
        .collect();

    // For each upstream trait that is Missing from the shadow, compute which shadow types
    // still need to implement it vs which already do.
    let trait_coverage: Vec<TraitImplCoverage> = rows
        .iter()
        .filter(|r| r.status == ShadowStatus::Missing && r.item_kind == ItemKind::Trait)
        .filter_map(|r| {
            let empty = BTreeSet::new();
            let target_impls = target_trait_impls.get(&r.item_path).unwrap_or(&empty);
            // The shadow JSON resolves external trait paths via krate.paths, which gives the
            // internal module path (e.g. chrono::traits::Datelike) rather than the public
            // re-export path (e.g. chrono::Datelike) used by the target inventory. Fall back
            // to a suffix match on the bare trait name so the two maps join correctly.
            let shadow_impls =
                trait_impls_for_path(&r.item_path, shadow_trait_impls).unwrap_or(&empty);

            // Only consider types that have a shadow counterpart.
            let mut missing_on_shadow: Vec<String> = target_impls
                .iter()
                .filter(|name| shadow_bare_names.contains(*name))
                .filter(|name| !shadow_impls.contains(*name))
                .cloned()
                .collect();
            let mut covered_on_shadow: Vec<String> = target_impls
                .iter()
                .filter(|name| shadow_impls.contains(*name))
                .cloned()
                .collect();
            missing_on_shadow.sort();
            covered_on_shadow.sort();

            // Skip traits where no shadow types are relevant (e.g. blanket-only traits).
            if missing_on_shadow.is_empty() && covered_on_shadow.is_empty() {
                return None;
            }

            Some(TraitImplCoverage {
                trait_path: r.item_path.clone(),
                missing_on_shadow,
                covered_on_shadow,
            })
        })
        .collect();

    tracing::info!(
        covered = covered_count,
        missing = missing_count,
        extra = extra_count,
        drifted = drifted_count,
        pct = coverage_pct,
        verification_gaps = verification_gap_count,
        method_types = method_coverage.len(),
        missing_type_method_types = missing_type_methods.len(),
        trait_types = trait_coverage.len(),
        "built shadow report"
    );

    ShadowReport {
        target_crate: target.crate_name.clone(),
        target_version: target.crate_version.clone(),
        shadow_crate: shadow.crate_name.clone(),
        shadow_version: shadow.crate_version.clone(),
        rows,
        covered_count,
        missing_count,
        extra_count,
        drifted_count,
        coverage_pct,
        verification_gap_count,
        method_coverage,
        missing_type_methods,
        trait_coverage,
    }
}
