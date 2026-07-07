//! Shadow coverage report types.

use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::inventory::ItemKind;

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
    #[instrument(skip(self, f))]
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
    pub target_item: crate::inventory::Item,
    pub shadow_item: crate::inventory::Item,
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
    #[instrument(skip(self))]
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
    #[instrument(skip(self))]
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

/// Per-crate method and trait-impl maps passed into [`super::build::build_shadow_report`].
///
/// Grouping these reduces the function's arity below the clippy `too_many_arguments` limit.
pub struct ShadowBuildMaps<'a> {
    /// Method names keyed by canonical type path — target crate.
    pub target_methods: &'a std::collections::HashMap<String, std::collections::BTreeSet<String>>,
    /// Method names keyed by canonical type path — shadow crate.
    pub shadow_methods: &'a std::collections::HashMap<String, std::collections::BTreeSet<String>>,
    /// Trait implementors keyed by trait canonical path — target crate.
    pub target_trait_impls:
        &'a std::collections::HashMap<String, std::collections::BTreeSet<String>>,
    /// Trait implementors keyed by trait canonical path — shadow crate.
    pub shadow_trait_impls:
        &'a std::collections::HashMap<String, std::collections::BTreeSet<String>>,
}
