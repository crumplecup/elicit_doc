//! Framework std trait coverage — compare std type inventory against impl-crate trait impls.

mod report;

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::collect::type_has_trait_impl;
use crate::inventory::{Inventory, Item, ItemKind};
use crate::skip_list::SkipMap;

pub use report::{
    write_framework_checklist_md, write_framework_coverage_csv, write_framework_gaps_csv,
    write_framework_summary_md,
};

/// Whether a std type has the tracked framework trait impl.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameworkTraitStatus {
    /// `impl Trait for T` found in the impl crate.
    Complete,
    /// No impl and not in the skip patch set.
    Missing,
    /// Documented intentional exclusion in `{store}/patches/{project}.json`.
    Skipped,
}

impl std::fmt::Display for FrameworkTraitStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Complete => write!(f, "Complete"),
            Self::Missing => write!(f, "Missing"),
            Self::Skipped => write!(f, "Skipped"),
        }
    }
}

/// One row in a framework trait coverage report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkTraitEntry {
    pub type_path: String,
    pub type_kind: ItemKind,
    pub is_generic: bool,
    pub trait_status: FrameworkTraitStatus,
    pub skip_reason: Option<String>,
}

/// Coverage report for one std source family (`std`, merged with core/alloc).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkTraitReport {
    pub source_crate: String,
    pub trait_name: String,
    pub impl_crate: String,
    /// When false, nightly/unstable std types were excluded from the denominator.
    pub include_nightly: bool,
    pub entries: Vec<FrameworkTraitEntry>,
    pub complete_count: usize,
    pub missing_count: usize,
    pub skipped_count: usize,
}

impl FrameworkTraitReport {
    #[instrument(skip(self))]
    pub fn coverage_pct(&self) -> f32 {
        let accountable = self.entries.len().saturating_sub(self.skipped_count);
        if accountable == 0 {
            0.0
        } else {
            self.complete_count as f32 / accountable as f32 * 100.0
        }
    }

    #[instrument(skip(self))]
    pub fn summary(&self) -> String {
        format!(
            "{} {} trait {} ({} complete, {} missing, {} skipped, {:.1}% of accountable)",
            self.entries.len(),
            self.trait_name,
            self.source_crate,
            self.complete_count,
            self.missing_count,
            self.skipped_count,
            self.coverage_pct()
        )
    }
}

/// One actionable gap row for framework trait coverage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkGapEntry {
    pub source_crate: String,
    pub type_path: String,
    pub type_kind: ItemKind,
    pub trait_name: String,
    pub impl_crate: String,
    pub action: String,
}

/// Merge concrete and generic type items from multiple std-family inventories, deduped by path.
///
/// Includes stable and nightly types; apply [`framework_std_type_in_scope`] when assessing.
#[instrument(skip(inventories))]
pub fn merge_std_inventories(inventories: &[Inventory]) -> Inventory {
    let mut items: Vec<Item> = Vec::new();
    let mut seen = HashSet::new();
    for inventory in inventories {
        for item in framework_std_type_items(inventory, true) {
            let path = item.path_str();
            if seen.insert(path) {
                items.push(item.clone());
            }
        }
    }
    items.sort_by(|left, right| left.path.cmp(&right.path));
    Inventory {
        crate_name: "std".to_string(),
        crate_version: inventories
            .first()
            .map(|inventory| inventory.crate_version.clone())
            .unwrap_or_else(|| "unknown".to_string()),
        items,
    }
}

/// Std-family inventory rows that count toward framework trait coverage.
#[instrument(skip(inventory))]
pub fn framework_std_type_items(
    inventory: &Inventory,
    include_nightly: bool,
) -> impl Iterator<Item = &Item> {
    inventory
        .items
        .iter()
        .filter(move |item| framework_std_type_in_scope(item, include_nightly))
}

/// Whether a std inventory row belongs in the framework coverage denominator.
#[instrument(skip(item))]
pub fn framework_std_type_in_scope(item: &Item, include_nightly: bool) -> bool {
    if !include_nightly && item.is_unstable {
        return false;
    }
    item.kind.is_type() || is_rustdoc_primitive(item)
}

/// Rustdoc primitive pages (`std::i32`, `core::f32`, …) stored as [`ItemKind::Other`].
fn is_rustdoc_primitive(item: &Item) -> bool {
    item.kind == ItemKind::Other
        && item.path.len() == 2
        && matches!(item.path.first().map(String::as_str), Some("std" | "core" | "alloc"))
}

/// Build a framework trait coverage report from std inventory and impl-crate trait paths.
#[instrument(skip(source, impl_paths, skip_map))]
pub fn build_framework_trait_report(
    source: &Inventory,
    trait_name: &str,
    impl_crate: &str,
    impl_paths: &HashSet<String>,
    skip_map: &SkipMap,
    include_nightly: bool,
) -> FrameworkTraitReport {
    let mut entries = Vec::new();
    let mut complete_count = 0usize;
    let mut missing_count = 0usize;
    let mut skipped_count = 0usize;

    for item in framework_std_type_items(source, include_nightly) {
        let type_path = item.path_str();
        let (trait_status, skip_reason) = if skip_map.contains_key(&type_path) {
            skipped_count += 1;
            (
                FrameworkTraitStatus::Skipped,
                skip_map.get(&type_path).cloned(),
            )
        } else if type_has_trait_impl(impl_paths, &type_path) {
            complete_count += 1;
            (FrameworkTraitStatus::Complete, None)
        } else {
            missing_count += 1;
            (FrameworkTraitStatus::Missing, None)
        };
        entries.push(FrameworkTraitEntry {
            type_path,
            type_kind: item.kind,
            is_generic: item.is_generic,
            trait_status,
            skip_reason,
        });
    }

    FrameworkTraitReport {
        source_crate: source.crate_name.clone(),
        trait_name: trait_name.to_string(),
        impl_crate: impl_crate.to_string(),
        include_nightly,
        entries,
        complete_count,
        missing_count,
        skipped_count,
    }
}

/// Build consolidated gap rows from a framework trait report.
#[instrument(skip(report))]
pub fn build_framework_gaps(report: &FrameworkTraitReport) -> Vec<FrameworkGapEntry> {
    report
        .entries
        .iter()
        .filter(|entry| entry.trait_status == FrameworkTraitStatus::Missing)
        .map(|entry| FrameworkGapEntry {
            source_crate: report.source_crate.clone(),
            type_path: entry.type_path.clone(),
            type_kind: entry.type_kind,
            trait_name: report.trait_name.clone(),
            impl_crate: report.impl_crate.clone(),
            action: format!(
                "Add `impl {} for {}` in {}",
                report.trait_name, entry.type_path, report.impl_crate
            ),
        })
        .collect()
}
