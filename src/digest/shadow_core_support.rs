//! Per-target summary of elicitation-core and shadow support for upstream types.
//!
//! Each [`TrackedTarget`](crate::pipeline::TrackedTarget) drives both impl-dep core
//! metrics and shadow mirror metrics for one upstream crate version.

use std::collections::HashSet;
use tracing::instrument;

use serde::{Deserialize, Serialize};

use crate::gaps::assess_impl_entry;
use crate::impl_coverage::{ImplCoverageReport, ImplStatus};
use crate::inventory::Inventory;
use crate::pipeline::{
    INTERFACE_SHADOW_CRATES, compare_tracked_target_roster, is_interface_shadow_crate,
};
use crate::trenchcoat::WrapperCoverageMap;

/// Roster comparison for workspace members vs [`TRACKED_TARGETS`](crate::pipeline::TRACKED_TARGETS).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackedTargetRosterDigest {
    pub workspace_elicit_members: Vec<String>,
    pub interface_crates: Vec<String>,
    pub gaps: TrackedTargetRosterGapRecord,
}

/// Serializable mirror of [`TrackedTargetRosterGap`](crate::pipeline::TrackedTargetRosterGap).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackedTargetRosterGapRecord {
    pub members_without_tracked_target: Vec<String>,
}

/// Core + shadow support summary for one [`TrackedTarget`](crate::pipeline::TrackedTarget).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ShadowCoreSupportSummary {
    pub target_crate: String,
    pub shadow_crate: String,
    /// Whether impl-dep builds are configured for this target in `TRACKED_TARGETS`.
    pub elicitation_impl: bool,
    pub target_types: usize,
    /// Whether a shadow-dep inventory was available when building this summary.
    pub target_inventory_available: bool,
    /// Whether a cached impl coverage report exists for this upstream crate.
    pub impl_report_available: bool,
    pub our_traits_done: usize,
    pub missing_our_traits: usize,
    pub direct_elicit_complete: usize,
    pub wrapper_covered_types: usize,
    pub coverage_pct: f32,
    pub status: ShadowCoreSupportStatus,
}

/// Assessment state for one tracked upstream target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShadowCoreSupportStatus {
    /// Impl-dep configured and impl coverage report is available.
    CoreTracked,
    /// Impl-dep configured; inventory exists but impl report is not ready yet.
    CorePending,
    /// Not wired in elicitation; core metrics use shadow-dep inventory only.
    ShadowOnly,
    /// No upstream inventory on either impl-dep or shadow-dep build.
    Missing,
}

impl std::fmt::Display for ShadowCoreSupportStatus {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CoreTracked => write!(f, "CoreTracked"),
            Self::CorePending => write!(f, "CorePending"),
            Self::ShadowOnly => write!(f, "ShadowOnly"),
            Self::Missing => write!(f, "Missing"),
        }
    }
}

/// Combined digest written after assess / finalize.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ShadowCoreSupportDigest {
    pub roster: TrackedTargetRosterDigest,
    pub summaries: Vec<ShadowCoreSupportSummary>,
}

pub type ShadowTargetRosterDigest = TrackedTargetRosterDigest;

/// Inputs for one tracked target when building [`ShadowCoreSupportDigest`].
pub type ShadowCoreSupportPairInput<'a> = (
    &'a str,
    &'a str,
    bool,
    Option<&'a Inventory>,
    Option<&'a ImplCoverageReport>,
);

/// Owned pair inputs before borrowing for digest construction.
pub type ShadowCoreSupportPairOwned = (
    String,
    String,
    bool,
    Option<Inventory>,
    Option<ImplCoverageReport>,
);

#[instrument(skip(workspace_members))]
pub fn build_tracked_target_roster_digest(
    workspace_members: &[String],
) -> TrackedTargetRosterDigest {
    let gaps = compare_tracked_target_roster(workspace_members);
    TrackedTargetRosterDigest {
        workspace_elicit_members: workspace_members.to_vec(),
        interface_crates: workspace_members
            .iter()
            .filter(|member| is_interface_shadow_crate(member))
            .cloned()
            .collect(),
        gaps: TrackedTargetRosterGapRecord {
            members_without_tracked_target: gaps.members_without_tracked_target,
        },
    }
}

#[instrument(skip(target, shadow, elicitation_impl, target_inventory, impl_report, wrapper_coverage))]
pub fn build_shadow_core_support_summary(
    target: &str,
    shadow: &str,
    elicitation_impl: bool,
    target_inventory: Option<&Inventory>,
    impl_report: Option<&ImplCoverageReport>,
    wrapper_coverage: &WrapperCoverageMap,
) -> ShadowCoreSupportSummary {
    let target_inventory_available = target_inventory.is_some();

    if let Some(report) = impl_report {
        let assessments: Vec<_> = report
            .entries
            .iter()
            .map(|entry| {
                assess_impl_entry(
                    target,
                    entry,
                    None,
                    wrapper_coverage.get(&entry.type_path).map(Vec::as_slice),
                )
            })
            .collect();
        let target_types = report.entries.len();
        let our_traits_done = assessments
            .iter()
            .filter(|assessment| assessment.our_traits_complete)
            .count();
        let direct_elicit_complete = report
            .entries
            .iter()
            .filter(|entry| {
                matches!(
                    entry.elicit_impl,
                    ImplStatus::Complete | ImplStatus::CompleteFactory
                )
            })
            .count();
        let wrapper_covered_types = report
            .entries
            .iter()
            .filter(|entry| {
                wrapper_coverage
                    .get(&entry.type_path)
                    .is_some_and(|providers| {
                        providers
                            .iter()
                            .any(|provider| provider.wrapper_elicit_complete)
                    })
            })
            .count();
        let coverage_pct = if target_types == 0 {
            0.0
        } else {
            our_traits_done as f32 / target_types as f32 * 100.0
        };

        return ShadowCoreSupportSummary {
            target_crate: target.to_string(),
            shadow_crate: shadow.to_string(),
            elicitation_impl,
            target_types,
            target_inventory_available,
            impl_report_available: true,
            our_traits_done,
            missing_our_traits: target_types.saturating_sub(our_traits_done),
            direct_elicit_complete,
            wrapper_covered_types,
            coverage_pct,
            status: ShadowCoreSupportStatus::CoreTracked,
        };
    }

    let target_types = target_inventory
        .map(|inventory| inventory.type_items().count())
        .unwrap_or(0);
    let wrapper_covered_types = target_inventory
        .map(|inventory| {
            inventory
                .type_items()
                .filter(|item| {
                    wrapper_coverage
                        .get(&item.path_str())
                        .is_some_and(|providers| {
                            providers
                                .iter()
                                .any(|provider| provider.wrapper_elicit_complete)
                        })
                })
                .count()
        })
        .unwrap_or(0);

    let status = if !target_inventory_available {
        ShadowCoreSupportStatus::Missing
    } else if elicitation_impl {
        ShadowCoreSupportStatus::CorePending
    } else {
        ShadowCoreSupportStatus::ShadowOnly
    };

    ShadowCoreSupportSummary {
        target_crate: target.to_string(),
        shadow_crate: shadow.to_string(),
        elicitation_impl,
        target_types,
        target_inventory_available,
        impl_report_available: false,
        our_traits_done: 0,
        missing_our_traits: target_types,
        direct_elicit_complete: 0,
        wrapper_covered_types,
        coverage_pct: if target_types == 0 || elicitation_impl {
            0.0
        } else {
            wrapper_covered_types as f32 / target_types as f32 * 100.0
        },
        status,
    }
}

#[instrument(skip(workspace_members, pair_inputs, wrapper_coverage))]
pub fn build_shadow_core_support_digest(
    workspace_members: &[String],
    pair_inputs: &[ShadowCoreSupportPairInput<'_>],
    wrapper_coverage: &WrapperCoverageMap,
) -> ShadowCoreSupportDigest {
    let mut summaries: Vec<ShadowCoreSupportSummary> = pair_inputs
        .iter()
        .map(
            |(target, shadow, elicitation_impl, inventory, impl_report)| {
                build_shadow_core_support_summary(
                    target,
                    shadow,
                    *elicitation_impl,
                    inventory.as_deref(),
                    impl_report.as_deref(),
                    wrapper_coverage,
                )
            },
        )
        .collect();
    summaries.sort_by(|left, right| left.target_crate.cmp(&right.target_crate));

    ShadowCoreSupportDigest {
        roster: build_tracked_target_roster_digest(workspace_members),
        summaries,
    }
}

#[instrument(skip(roster))]
pub fn render_tracked_target_roster_markdown(roster: &TrackedTargetRosterDigest) -> String {
    let mut out = String::new();
    out.push_str("# Tracked target roster\n\n");
    out.push_str(
        "_Each entry in `TRACKED_TARGETS` drives shadow mirror coverage; `elicitation_impl` controls whether impl-dep core metrics run._\n\n",
    );
    out.push_str("Excluded interface crates: ");
    out.push_str(
        &INTERFACE_SHADOW_CRATES
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", "),
    );
    out.push_str("\n\n");

    out.push_str("## Workspace `elicit_*` members\n\n");
    if roster.workspace_elicit_members.is_empty() {
        out.push_str("_None discovered._\n\n");
    } else {
        let without_target: HashSet<&str> = roster
            .gaps
            .members_without_tracked_target
            .iter()
            .map(String::as_str)
            .collect();

        for member in &roster.workspace_elicit_members {
            let suffix = if is_interface_shadow_crate(member) {
                " _(interface)_"
            } else if without_target.contains(member.as_str()) {
                " _(not in `TRACKED_TARGETS`)_"
            } else {
                ""
            };
            out.push_str(&format!("- `{member}`{suffix}\n"));
        }
        out.push('\n');
    }

    write_gap_list(
        &mut out,
        "## Workspace members not in `TRACKED_TARGETS`",
        &roster.gaps.members_without_tracked_target,
        "Add a `TrackedTarget` entry or classify the member as interface.",
    );

    out
}

#[instrument(skip(roster))]
pub fn render_shadow_target_roster_markdown(roster: &TrackedTargetRosterDigest) -> String {
    render_tracked_target_roster_markdown(roster)
}

#[instrument(skip(items))]
fn write_gap_list(out: &mut String, heading: &str, items: &[String], action: &str) {
    out.push_str(heading);
    out.push_str("\n\n");
    if items.is_empty() {
        out.push_str("_None — workspace mirrors match the configured target list._\n\n");
        return;
    }
    for item in items {
        out.push_str(&format!("- `{item}`\n"));
    }
    out.push_str(&format!("\n_{action}_\n\n"));
}

#[instrument(skip(digest))]
pub fn render_shadow_core_support_markdown(digest: &ShadowCoreSupportDigest) -> String {
    let mut out = render_tracked_target_roster_markdown(&digest.roster);

    out.push_str("# Target support by upstream crate\n\n");
    out.push_str(
        "_Core metrics come from impl coverage when `elicitation_impl` is true; shadow-only targets use shadow-dep inventory for wrapper coverage._\n",
    );
    out.push_str(
        "Core trenchcoats use distinct wrapper names; shadow crates reuse upstream bare names.\n\n",
    );
    out.push_str(
        "| Upstream | Shadow | Core impl | Types | Status | OurTraitsDone | Wrapper-covered | Core coverage |\n",
    );
    out.push_str(
        "|----------|--------|-----------|------:|--------|--------------:|----------------:|--------------:|\n",
    );

    for summary in &digest.summaries {
        out.push_str(&format!(
            "| `{}` | `{}` | {} | {} | {} | {} | {} | {:.1}% |\n",
            summary.target_crate,
            summary.shadow_crate,
            yes_no(summary.elicitation_impl),
            summary.target_types,
            summary.status,
            display_metric(summary.impl_report_available, summary.our_traits_done),
            summary.wrapper_covered_types,
            summary.coverage_pct,
        ));
    }

    let core_pending: Vec<_> = digest
        .summaries
        .iter()
        .filter(|summary| summary.status == ShadowCoreSupportStatus::CorePending)
        .collect();
    if !core_pending.is_empty() {
        out.push_str("\n## Targets awaiting impl coverage reports\n\n");
        out.push_str(
            "These targets have `elicitation_impl: true` and inventories but no impl report yet — usually a failed impl-dep build or stale cache.\n\n",
        );
        for summary in core_pending {
            out.push_str(&format!(
                "- `{}` ↔ `{}`: {} types inventoried\n",
                summary.target_crate, summary.shadow_crate, summary.target_types,
            ));
        }
    }

    let shadow_only: Vec<_> = digest
        .summaries
        .iter()
        .filter(|summary| summary.status == ShadowCoreSupportStatus::ShadowOnly)
        .collect();
    if !shadow_only.is_empty() {
        out.push_str("\n## Shadow-only targets (not wired in elicitation)\n\n");
        out.push_str(
            "Tracked for mirror coverage; set `elicitation_impl: true` and add the dep to elicitation for full core metrics.\n\n",
        );
        for summary in shadow_only {
            out.push_str(&format!(
                "- `{}` ↔ `{}`: {} types via shadow inventory\n",
                summary.target_crate, summary.shadow_crate, summary.target_types,
            ));
        }
    }

    out
}

#[instrument(skip(available, value))]
fn display_metric(available: bool, value: usize) -> String {
    if available {
        value.to_string()
    } else {
        "—".to_string()
    }
}

#[instrument(skip(value))]
fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::TraitPrereqs;
    use crate::impl_coverage::{ImplCoverageEntry, ImplStatus, TestStatus};
    use crate::inventory::{Item, ItemKind};
    use crate::trenchcoat::{WrapperCoverage, WrapperCoverageMap};

    fn struct_item(path: &[&str]) -> Item {
        Item {
            path: path.iter().map(|segment| segment.to_string()).collect(),
            kind: ItemKind::Struct,
            name: path[path.len() - 1].to_string(),
            is_generic: false,
            lifetime_params: Vec::new(),
            type_params: Vec::new(),
            alias_target: None,
            is_unstable: false,
        }
    }

    fn inventory(name: &str, items: Vec<Item>) -> Inventory {
        Inventory {
            crate_name: name.to_string(),
            crate_version: "1".to_string(),
            items,
        }
    }

    #[test]
    fn tracked_target_uses_impl_report_metrics() {
        let report = ImplCoverageReport {
            source_crate: "url".to_string(),
            source_version: "1".to_string(),
            entries: vec![ImplCoverageEntry {
                type_path: "url::Url".to_string(),
                type_kind: ItemKind::Struct,
                is_generic: false,
                lifetime_params: Vec::new(),
                type_params: Vec::new(),
                elicit_impl: ImplStatus::Complete,
                proof_test: TestStatus::Missing,
                composition_test: TestStatus::Missing,
                prereqs: TraitPrereqs {
                    elicitation_trait: true,
                    elicit_introspect: true,
                    elicit_spec: true,
                    elicit_prompt_tree: true,
                    to_code_literal: true,
                    ..TraitPrereqs::default()
                },
                notes: String::new(),
            }],
            complete_count: 1,
            missing_impl_count: 0,
            missing_test_count: 1,
            flagged_concrete_count: 0,
        };

        let summary = build_shadow_core_support_summary(
            "url",
            "elicit_url",
            true,
            None,
            Some(&report),
            &WrapperCoverageMap::new(),
        );

        assert_eq!(summary.status, ShadowCoreSupportStatus::CoreTracked);
        assert_eq!(summary.our_traits_done, 1);
        assert_eq!(summary.direct_elicit_complete, 1);
    }

    #[test]
    fn inventory_without_impl_report_is_core_pending() {
        let inv = inventory("bevy", vec![struct_item(&["bevy", "Color"])]);
        let summary = build_shadow_core_support_summary(
            "bevy",
            "elicit_bevy",
            true,
            Some(&inv),
            None,
            &WrapperCoverageMap::new(),
        );

        assert_eq!(summary.status, ShadowCoreSupportStatus::CorePending);
    }

    #[test]
    fn shadow_only_target_uses_wrapper_coverage_pct() {
        let inv = inventory("axum", vec![struct_item(&["axum", "Router"])]);
        let mut wrappers = WrapperCoverageMap::new();
        wrappers.insert(
            "axum::Router".to_string(),
            vec![WrapperCoverage {
                wrapper_path: "elicitation::AxumRouter".to_string(),
                wrapper_elicit_complete: true,
                wrapper_prereqs: TraitPrereqs::default(),
            }],
        );

        let summary = build_shadow_core_support_summary(
            "axum",
            "elicit_axum",
            false,
            Some(&inv),
            None,
            &wrappers,
        );

        assert_eq!(summary.status, ShadowCoreSupportStatus::ShadowOnly);
        assert_eq!(summary.wrapper_covered_types, 1);
        assert!((summary.coverage_pct - 100.0).abs() < f32::EPSILON);
    }
}
