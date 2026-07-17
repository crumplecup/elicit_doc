//! Shadow crate coverage analysis — use cases 3 and 4.
//!
//! Compares a target crate's [`Inventory`] against its shadow crate inventory
//! to produce a [`ShadowReport`] showing coverage, extras, and probable drifts.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::collect::{ElicitCompleteSet, TraitPrereqs};
use crate::impl_coverage::ImplStatus;
use crate::inventory::{Inventory, Item, ItemKind};

/// How a target item relates to the shadow crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShadowStatus {
    /// Present in both target and shadow with matching name.
    Covered,
    /// In shadow but not in target (extra / stale).
    Extra,
    /// In target but not in shadow (gap).
    Missing,
    /// Probable rename — target item matched to a shadow item by fuzzy heuristic.
    Drifted,
}

impl std::fmt::Display for ShadowStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Covered => write!(f, "Covered"),
            Self::Extra => write!(f, "Extra"),
            Self::Missing => write!(f, "Missing"),
            Self::Drifted => write!(f, "Drifted"),
        }
    }
}

/// One row in a shadow coverage report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowRow {
    pub item_path: String,
    pub item_kind: ItemKind,
    pub status: ShadowStatus,
    /// Path of the matched shadow item (for Covered/Drifted rows).
    pub shadow_item: String,
    /// Confidence score for drift matches (0.0–1.0, empty for non-drift rows).
    pub drift_confidence: String,
    /// Verification readiness of the matched shadow type, when applicable.
    pub shadow_elicit_impl: String,
    pub shadow_can_be_direct: String,
    pub shadow_missing_external_traits: String,
    pub shadow_missing_our_traits: String,
    pub notes: String,
}

/// A probable rename between target and shadow.
#[derive(Debug, Clone)]
pub struct DriftPair {
    pub target_item: Item,
    pub shadow_item: Item,
    pub confidence: f32,
}

/// Trait-implementation coverage for one upstream trait.
///
/// For each upstream trait that is missing from the shadow crate, this records
/// which shadow types still need to implement it and which already do.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraitImplCoverage {
    /// Canonical path of the upstream trait (e.g. `"chrono::Datelike"`).
    pub trait_path: String,
    /// Bare names of shadow types that implement the trait in the target but not in the shadow.
    pub missing_on_shadow: Vec<String>,
    /// Bare names of shadow types that implement the trait in both target and shadow.
    pub covered_on_shadow: Vec<String>,
}

/// Method-level coverage for one matched (upstream_type, shadow_type) pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeMethodCoverage {
    /// Canonical path of the upstream type (from the target inventory).
    pub upstream_type: String,
    /// Canonical path of the matching shadow type (from the shadow inventory).
    pub shadow_type: String,
    /// Method names present in both upstream and shadow.
    pub covered: Vec<String>,
    /// Method names present in upstream but absent from shadow.
    pub missing: Vec<String>,
    /// Method names present in shadow but absent from upstream.
    pub extra: Vec<String>,
}

impl TypeMethodCoverage {
    /// Total upstream method count (covered + missing).
    pub fn upstream_count(&self) -> usize {
        self.covered.len() + self.missing.len()
    }
}

/// Full shadow coverage report for one target+shadow pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowReport {
    pub target_crate: String,
    pub target_version: String,
    pub shadow_crate: String,
    pub shadow_version: String,
    pub rows: Vec<ShadowRow>,
    pub covered_count: usize,
    pub missing_count: usize,
    pub extra_count: usize,
    pub drifted_count: usize,
    pub coverage_pct: f32,
    pub verification_gap_count: usize,
    /// Per-type method coverage for already-shadowed types (Covered/Drifted rows).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub method_coverage: Vec<TypeMethodCoverage>,
    /// Per-type method list for upstream types that have no shadow yet (Missing rows).
    /// All methods are in `missing`; `covered` and `extra` are empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing_type_methods: Vec<TypeMethodCoverage>,
    /// Per-trait impl coverage for upstream traits missing from the shadow crate.
    /// Only populated for traits where at least one shadow type could implement it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trait_coverage: Vec<TraitImplCoverage>,
}

impl ShadowReport {
    /// Summary line for CLI output.
    pub fn summary(&self) -> String {
        format!(
            "{} vs {} ({:.1}% covered: {} covered, {} missing, {} extra, {} drifted)",
            self.target_crate,
            self.shadow_crate,
            self.coverage_pct,
            self.covered_count,
            self.missing_count,
            self.extra_count,
            self.drifted_count,
        )
    }
}

/// Per-crate method and trait-impl maps passed into [`build_shadow_report`].
///
/// Grouping these reduces the function's arity below the clippy `too_many_arguments` limit.
pub struct ShadowBuildMaps<'a> {
    /// Method names keyed by canonical type path — target crate.
    pub target_methods: &'a HashMap<String, BTreeSet<String>>,
    /// Method names keyed by canonical type path — shadow crate.
    pub shadow_methods: &'a HashMap<String, BTreeSet<String>>,
    /// Trait implementors keyed by trait canonical path — target crate.
    pub target_trait_impls: &'a HashMap<String, BTreeSet<String>>,
    /// Trait implementors keyed by trait canonical path — shadow crate.
    pub shadow_trait_impls: &'a HashMap<String, BTreeSet<String>>,
}

/// Look up `key` in `map`, falling back to a suffix match on the bare trait name.
///
/// External traits in a shadow crate's rustdoc JSON resolve to their internal module
/// path (e.g. `chrono::traits::Datelike`) rather than the public re-export path
/// (`chrono::Datelike`) because `collect_public_same_crate_reexport_aliases` only
/// covers the shadow crate's own re-exports.  The target map uses the public path
/// as its key, so a direct lookup misses.  Matching by bare name bridges the gap.
fn trait_impls_for_path<'a>(
    key: &str,
    map: &'a HashMap<String, BTreeSet<String>>,
) -> Option<&'a BTreeSet<String>> {
    if let Some(v) = map.get(key) {
        return Some(v);
    }
    let bare = key.split("::").last()?;
    let suffix = format!("::{bare}");
    let mut matches = map
        .iter()
        .filter(|(k, _)| k.as_str() == bare || k.ends_with(&suffix));
    let first = matches.next();
    if matches.next().is_some() {
        tracing::warn!(
            key,
            bare,
            "multiple shadow trait keys share bare name; suffix match is ambiguous"
        );
        return None;
    }
    first.map(|(_, v)| v)
}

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
    let mut shadow_by_name: HashMap<&str, Vec<&Item>> = HashMap::new();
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
    let mut shadow_normalized: HashMap<String, Vec<&Item>> = HashMap::new();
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

/// Look up the method set for a type by its inventory path.
///
/// First tries an exact path match; falls back to any entry whose last
/// `::Name` segment matches, since rustdoc canonical paths may differ from
/// the re-export paths used in the inventory (e.g. `reqwest::async_impl::client::Client`
/// vs the inventory's `reqwest::Client`).
fn methods_for_path(
    item_path: &str,
    methods: &HashMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    if let Some(m) = methods.get(item_path) {
        return m.clone();
    }
    let bare = item_path.split("::").last().unwrap_or(item_path);
    let suffix = format!("::{bare}");
    let crate_prefix = item_path.split("::").next().unwrap_or("");
    let matches: Vec<(&String, &BTreeSet<String>)> = methods
        .iter()
        .filter(|(path, _)| *path == bare || path.ends_with(&suffix))
        .collect();
    match matches.len() {
        0 => BTreeSet::new(),
        1 => matches[0].1.clone(),
        _ => {
            // Multiple keys share the bare name; prefer the one whose crate prefix
            // matches the lookup path to break the ambiguity deterministically.
            tracing::debug!(
                item_path,
                bare,
                candidates = ?matches.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
                "multiple suffix matches for method lookup; preferring same-crate key"
            );
            if let Some((_, m)) = matches
                .iter()
                .find(|(k, _)| k.split("::").next() == Some(crate_prefix))
            {
                (*m).clone()
            } else {
                matches[0].1.clone()
            }
        }
    }
}

fn counts_toward_shadow_coverage(item: &Item) -> bool {
    item.kind != ItemKind::Module
}

/// Normalize a type name for **drift detection only** — lowercase + snake_case,
/// but do NOT strip crate-specific prefixes.
///
/// Prefix stripping (`Egui`, `Bevy`, etc.) is intentionally omitted: if a shadow
/// item is named `EguiVec2` when it should be `Vec2`, that is a naming error that
/// should appear as `Missing`/`Extra`, not a drift match.  Drift detection is
/// reserved for genuine upstream renames (e.g. `Vec3A` → `Vec3Aligned`).
fn normalize_name(name: &str) -> String {
    to_snake_case(name).to_lowercase()
}

/// Simple PascalCase → snake_case conversion.
fn to_snake_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for (i, ch) in s.char_indices() {
        if ch.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(ch.to_lowercase().next().unwrap_or(ch));
    }
    out
}

/// Attempt a fuzzy drift match: find a shadow item whose normalized name is
/// within edit distance 2 of the target's normalized name.
fn find_drift_match<'a>(
    target_item: &Item,
    shadow_names: &HashMap<String, Vec<&'a Item>>,
) -> Option<(&'a Item, f32)> {
    let target_norm = normalize_name(&target_item.name);
    let mut best: Option<(&Item, f32)> = None;

    for (shadow_norm, candidates) in shadow_names {
        let dist = edit_distance(&target_norm, shadow_norm);
        let max_len = target_norm.len().max(shadow_norm.len());
        if max_len == 0 {
            continue;
        }
        let confidence = 1.0 - (dist as f32 / max_len as f32);
        if confidence < 0.75 {
            continue;
        }
        for shadow_item in candidates {
            if shadow_item.kind != target_item.kind {
                continue;
            }
            if best.is_none_or(|(_, c)| confidence > c) {
                best = Some((shadow_item, confidence));
            }
        }
    }

    best
}

fn shadow_impl_status(item: &Item, complete: &ElicitCompleteSet) -> ImplStatus {
    if !item.kind.is_type() {
        return ImplStatus::Missing;
    }

    let path = item.path_str();
    if complete.factory.contains(&path) {
        ImplStatus::CompleteFactory
    } else if complete.concrete.contains(&path) {
        ImplStatus::Complete
    } else {
        ImplStatus::Missing
    }
}

fn shadow_can_be_direct(item: &Item, prereqs: &HashMap<String, TraitPrereqs>) -> String {
    if !item.kind.is_type() {
        return String::new();
    }
    prereqs
        .get(&item.path_str())
        .map(|p| p.can_be_direct().to_string())
        .unwrap_or_else(|| "false".to_string())
}

fn shadow_missing_external_traits(item: &Item, prereqs: &HashMap<String, TraitPrereqs>) -> String {
    if !item.kind.is_type() {
        return String::new();
    }
    prereqs
        .get(&item.path_str())
        .map(|p| p.external_blockers_absent().join(";"))
        .unwrap_or_else(|| "Serialize(absent);Deserialize(absent);JsonSchema(absent)".to_string())
}

fn shadow_missing_our_traits(item: &Item, prereqs: &HashMap<String, TraitPrereqs>) -> String {
    if !item.kind.is_type() {
        return String::new();
    }
    prereqs
        .get(&item.path_str())
        .map(|p| p.missing_our_traits().join(";"))
        .unwrap_or_else(|| {
            [
                "Elicitation",
                "ElicitIntrospect",
                "ElicitSpec",
                "ElicitPromptTree",
                "ToCodeLiteral",
            ]
            .join(";")
        })
}

fn shadow_verification_gap(row: &ShadowRow) -> bool {
    if !matches!(row.status, ShadowStatus::Covered | ShadowStatus::Drifted)
        || !row.item_kind.is_type()
    {
        return false;
    }

    row.shadow_elicit_impl != ImplStatus::Complete.to_string()
        && row.shadow_elicit_impl != ImplStatus::CompleteFactory.to_string()
}

/// Simple iterative Levenshtein edit distance.
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let m = a.len();
    let n = b.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for (i, row) in dp.iter_mut().enumerate().take(m + 1) {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate().take(n + 1) {
        *cell = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1]
            } else {
                1 + dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1])
            };
        }
    }
    dp[m][n]
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::collect::ElicitCompleteSet;
    use crate::inventory::{Inventory, Item, ItemKind, Stability};

    #[test]
    fn covers_full_public_surface_not_just_types() {
        let target = Inventory {
            crate_name: "upstream".to_string(),
            crate_version: "1.0.0".to_string(),
            items: vec![
                Item {
                    path: vec!["upstream".to_string(), "Widget".to_string()],
                    kind: ItemKind::Struct,
                    name: "Widget".to_string(),
                    is_generic: false,
                    lifetime_params: Vec::new(),
                    type_params: Vec::new(),
                    alias_target: None,
                    stability: Stability::Stable,
                },
                Item {
                    path: vec!["upstream".to_string(), "build_widget".to_string()],
                    kind: ItemKind::Function,
                    name: "build_widget".to_string(),
                    is_generic: false,
                    lifetime_params: Vec::new(),
                    type_params: Vec::new(),
                    alias_target: None,
                    stability: Stability::Stable,
                },
            ],
        };
        let shadow = Inventory {
            crate_name: "elicit_upstream".to_string(),
            crate_version: "1.0.0".to_string(),
            items: vec![Item {
                path: vec!["elicit_upstream".to_string(), "Widget".to_string()],
                kind: ItemKind::Struct,
                name: "Widget".to_string(),
                is_generic: false,
                lifetime_params: Vec::new(),
                type_params: Vec::new(),
                alias_target: None,
                stability: Stability::Stable,
            }],
        };

        let report = build_shadow_report(
            &target,
            &shadow,
            &ElicitCompleteSet::default(),
            &HashMap::new(),
            &ShadowBuildMaps {
                target_methods: &HashMap::new(),
                shadow_methods: &HashMap::new(),
                target_trait_impls: &HashMap::new(),
                shadow_trait_impls: &HashMap::new(),
            },
        );

        let function_row_index = report
            .rows
            .iter()
            .position(|row| row.item_path == "upstream::build_widget");
        assert!(function_row_index.is_some(), "expected function row");
        let function_row = &report.rows[function_row_index.unwrap_or_default()];
        assert_eq!(function_row.item_kind, ItemKind::Function);
        assert_eq!(function_row.status, ShadowStatus::Missing);
        assert_eq!(report.missing_count, 1);
    }

    #[test]
    fn ignores_modules_in_shadow_coverage() {
        let target = Inventory {
            crate_name: "upstream".to_string(),
            crate_version: "1.0.0".to_string(),
            items: vec![
                Item {
                    path: vec!["upstream".to_string()],
                    kind: ItemKind::Module,
                    name: "upstream".to_string(),
                    is_generic: false,
                    lifetime_params: Vec::new(),
                    type_params: Vec::new(),
                    alias_target: None,
                    stability: Stability::Stable,
                },
                Item {
                    path: vec!["upstream".to_string(), "nested".to_string()],
                    kind: ItemKind::Module,
                    name: "nested".to_string(),
                    is_generic: false,
                    lifetime_params: Vec::new(),
                    type_params: Vec::new(),
                    alias_target: None,
                    stability: Stability::Stable,
                },
                Item {
                    path: vec!["upstream".to_string(), "Widget".to_string()],
                    kind: ItemKind::Struct,
                    name: "Widget".to_string(),
                    is_generic: false,
                    lifetime_params: Vec::new(),
                    type_params: Vec::new(),
                    alias_target: None,
                    stability: Stability::Stable,
                },
            ],
        };
        let shadow = Inventory {
            crate_name: "elicit_upstream".to_string(),
            crate_version: "1.0.0".to_string(),
            items: vec![Item {
                path: vec!["elicit_upstream".to_string(), "Widget".to_string()],
                kind: ItemKind::Struct,
                name: "Widget".to_string(),
                is_generic: false,
                lifetime_params: Vec::new(),
                type_params: Vec::new(),
                alias_target: None,
                stability: Stability::Stable,
            }],
        };

        let report = build_shadow_report(
            &target,
            &shadow,
            &ElicitCompleteSet::default(),
            &HashMap::new(),
            &ShadowBuildMaps {
                target_methods: &HashMap::new(),
                shadow_methods: &HashMap::new(),
                target_trait_impls: &HashMap::new(),
                shadow_trait_impls: &HashMap::new(),
            },
        );

        assert_eq!(report.covered_count, 1);
        assert_eq!(report.missing_count, 0);
        assert_eq!(report.coverage_pct, 100.0);
        assert!(
            report
                .rows
                .iter()
                .all(|row| row.item_kind != ItemKind::Module)
        );
    }
}
