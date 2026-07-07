//! Shadow coverage gap classification and consolidated gap reports.

use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::impl_coverage::ImplStatus;
use crate::inventory::ItemKind;
use crate::shadow::{ShadowReport, ShadowStatus};

/// Why a shadow crate item is flagged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShadowGapKind {
    /// Upstream type not present in shadow crate.  Needs to be added.
    Missing,
    /// Probable rename — shadow has a type with a similar but different name.
    Drifted,
    /// Shadow has a type not present in upstream, and it doesn't match any
    /// known infrastructure naming convention.  May be stale or misnamed.
    PossiblyStale,
    /// Shadow has a type not present in upstream, but it follows an
    /// infrastructure naming convention (`*Params`, `*Plugin`, `*Ctx`, etc.).
    /// These are expected additions — tool parameter structs, plugin wrappers,
    /// context objects — and are NOT gaps.
    InfrastructureExtra,
    /// A matched shadow type exists, but it is not yet fully `ElicitComplete`.
    ShadowVerificationGap,
}

/// Full per-row worklist state for a shadow coverage row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShadowCoverageKind {
    Covered,
    Missing,
    Drifted,
    PossiblyStale,
    InfrastructureExtra,
}

impl std::fmt::Display for ShadowCoverageKind {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Covered => write!(f, "Covered"),
            Self::Missing => write!(f, "Missing"),
            Self::Drifted => write!(f, "Drifted"),
            Self::PossiblyStale => write!(f, "PossiblyStale"),
            Self::InfrastructureExtra => write!(f, "InfrastructureExtra"),
        }
    }
}

/// Full diagnosis for one per-crate shadow coverage row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowRowAssessment {
    pub coverage_kind: ShadowCoverageKind,
    pub primary_gap_kind: Option<ShadowGapKind>,
    pub verification_gap: bool,
    pub verification_ready: bool,
    pub action: String,
}

impl std::fmt::Display for ShadowGapKind {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => write!(f, "Missing"),
            Self::Drifted => write!(f, "Drifted"),
            Self::PossiblyStale => write!(f, "PossiblyStale"),
            Self::InfrastructureExtra => write!(f, "InfrastructureExtra"),
            Self::ShadowVerificationGap => write!(f, "ShadowVerificationGap"),
        }
    }
}

/// One row in the consolidated shadow gaps report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowGapEntry {
    pub target_crate: String,
    pub shadow_crate: String,
    pub item_path: String,
    pub item_kind: ItemKind,
    pub gap_kind: ShadowGapKind,
    /// For `Drifted` rows: the shadow item that was matched.
    pub matched_shadow_item: String,
    /// Drift confidence score (0.0–1.0), empty for non-drifted rows.
    pub drift_confidence: String,
    pub shadow_elicit_impl: String,
    pub shadow_can_be_direct: String,
    pub shadow_missing_external_traits: String,
    pub shadow_missing_our_traits: String,
    pub action: String,
    pub notes: String,
}

/// Bare-name suffixes that identify our own shadow-crate infrastructure types.
const INFRA_SUFFIXES: &[&str] = &[
    "Params",
    "ParamsStyle",
    "Plugin",
    "Ctx",
    "Descriptor",
    "Factory",
    "Hook",
    "Json",
];

/// Returns `true` when the bare name of an "extra" shadow item matches a known
/// infrastructure naming convention.
#[instrument(skip(bare_name))]
pub fn is_shadow_infrastructure_name(bare_name: &str) -> bool {
    is_infrastructure_name(bare_name)
}

#[instrument]
fn is_infrastructure_name(bare_name: &str) -> bool {
    INFRA_SUFFIXES.iter().any(|sfx| bare_name.ends_with(sfx))
}

#[instrument(skip(row), fields(item_path = %row.item_path))]
pub fn assess_shadow_row(row: &crate::shadow::ShadowRow) -> ShadowRowAssessment {
    let coverage_kind = classify_shadow_coverage_kind(row);
    let primary_gap_kind = primary_gap_for_coverage(&coverage_kind);
    let verification_gap = is_shadow_verification_gap(row);
    let verification_ready = matches!(
        row.shadow_elicit_impl.as_str(),
        "Complete" | "CompleteFactory"
    );

    let mut action = shadow_coverage_action(row, &coverage_kind);
    if verification_gap {
        let verification_action = build_shadow_verification_action(row);
        if action.is_empty() {
            action = verification_action;
        } else {
            action.push_str("; then ");
            action.push_str(&verification_action);
        }
    }

    ShadowRowAssessment {
        coverage_kind,
        primary_gap_kind,
        verification_gap,
        verification_ready,
        action,
    }
}

/// Build the consolidated shadow gaps list from multiple per-pair reports.
#[instrument(skip(pairs), fields(num_reports = pairs.len()))]
pub fn build_shadow_gaps(
    pairs: &[(&str, &str, &ShadowReport)],
) -> ElicitDocResult<Vec<ShadowGapEntry>> {
    let mut entries = Vec::new();

    for (target_crate, shadow_crate, report) in pairs {
        for row in &report.rows {
            let assessment = assess_shadow_row(row);
            let gap_kind = match row.status {
                ShadowStatus::Covered => continue,
                _ => match assessment.primary_gap_kind {
                    Some(gap_kind) => gap_kind,
                    None => {
                        return Err(crate::error::ElicitDocError::invariant(format!(
                            "non-covered shadow row `{}` ({:?}, {:?}) did not classify to a gap kind",
                            row.item_path, row.item_kind, row.status
                        )));
                    }
                },
            };
            entries.push(ShadowGapEntry {
                target_crate: target_crate.to_string(),
                shadow_crate: shadow_crate.to_string(),
                item_path: row.item_path.clone(),
                item_kind: row.item_kind,
                gap_kind,
                matched_shadow_item: row.shadow_item.clone(),
                drift_confidence: row.drift_confidence.clone(),
                shadow_elicit_impl: row.shadow_elicit_impl.clone(),
                shadow_can_be_direct: row.shadow_can_be_direct.clone(),
                shadow_missing_external_traits: row.shadow_missing_external_traits.clone(),
                shadow_missing_our_traits: row.shadow_missing_our_traits.clone(),
                action: String::new(),
                notes: row.notes.clone(),
            });
        }

        for row in &report.rows {
            if !is_shadow_verification_gap(row) {
                continue;
            }

            entries.push(ShadowGapEntry {
                target_crate: target_crate.to_string(),
                shadow_crate: shadow_crate.to_string(),
                item_path: row.item_path.clone(),
                item_kind: row.item_kind,
                gap_kind: ShadowGapKind::ShadowVerificationGap,
                matched_shadow_item: row.shadow_item.clone(),
                drift_confidence: row.drift_confidence.clone(),
                shadow_elicit_impl: row.shadow_elicit_impl.clone(),
                shadow_can_be_direct: row.shadow_can_be_direct.clone(),
                shadow_missing_external_traits: row.shadow_missing_external_traits.clone(),
                shadow_missing_our_traits: row.shadow_missing_our_traits.clone(),
                action: build_shadow_verification_action(row),
                notes: row.notes.clone(),
            });
        }
    }

    entries.sort_by(|a, b| {
        shadow_gap_order(&a.gap_kind)
            .cmp(&shadow_gap_order(&b.gap_kind))
            .then(a.target_crate.cmp(&b.target_crate))
            .then(a.item_path.cmp(&b.item_path))
    });

    tracing::info!(
        total_gaps = entries.len(),
        missing = entries
            .iter()
            .filter(|e| e.gap_kind == ShadowGapKind::Missing)
            .count(),
        drifted = entries
            .iter()
            .filter(|e| e.gap_kind == ShadowGapKind::Drifted)
            .count(),
        possibly_stale = entries
            .iter()
            .filter(|e| e.gap_kind == ShadowGapKind::PossiblyStale)
            .count(),
        infra_extra = entries
            .iter()
            .filter(|e| e.gap_kind == ShadowGapKind::InfrastructureExtra)
            .count(),
        verification = entries
            .iter()
            .filter(|e| e.gap_kind == ShadowGapKind::ShadowVerificationGap)
            .count(),
        "built shadow gaps report"
    );

    Ok(entries)
}

#[instrument(skip(row))]
fn classify_shadow_coverage_kind(row: &crate::shadow::ShadowRow) -> ShadowCoverageKind {
    match row.status {
        ShadowStatus::Covered => ShadowCoverageKind::Covered,
        ShadowStatus::Missing => ShadowCoverageKind::Missing,
        ShadowStatus::Drifted => ShadowCoverageKind::Drifted,
        ShadowStatus::Extra => {
            let bare = row.item_path.split("::").last().unwrap_or(&row.item_path);
            if is_infrastructure_name(bare) {
                ShadowCoverageKind::InfrastructureExtra
            } else {
                ShadowCoverageKind::PossiblyStale
            }
        }
    }
}

#[instrument(skip(coverage_kind))]
fn primary_gap_for_coverage(coverage_kind: &ShadowCoverageKind) -> Option<ShadowGapKind> {
    match coverage_kind {
        ShadowCoverageKind::Covered => None,
        ShadowCoverageKind::Missing => Some(ShadowGapKind::Missing),
        ShadowCoverageKind::Drifted => Some(ShadowGapKind::Drifted),
        ShadowCoverageKind::PossiblyStale => Some(ShadowGapKind::PossiblyStale),
        ShadowCoverageKind::InfrastructureExtra => Some(ShadowGapKind::InfrastructureExtra),
    }
}

#[instrument(skip(row, coverage_kind))]
fn shadow_coverage_action(
    row: &crate::shadow::ShadowRow,
    coverage_kind: &ShadowCoverageKind,
) -> String {
    match coverage_kind {
        ShadowCoverageKind::Covered => String::new(),
        ShadowCoverageKind::Missing => {
            if row.item_kind.is_type() {
                format!(
                    "Add a shadow for upstream `{}` and make the new wrapper `ElicitComplete`",
                    row.item_path
                )
            } else {
                format!(
                    "Add a shadow item for upstream `{}` so the full public API surface is represented",
                    row.item_path
                )
            }
        }
        ShadowCoverageKind::Drifted => format!(
            "Rename or replace `{}` so upstream `{}` is shadowed exactly",
            row.shadow_item, row.item_path
        ),
        ShadowCoverageKind::PossiblyStale => format!(
            "Audit `{}`: remove it if stale, or rename/remap it to an upstream public item",
            row.item_path
        ),
        ShadowCoverageKind::InfrastructureExtra => {
            "Shadow-only infrastructure item; keep unless it should instead map to an upstream API item"
                .to_string()
        }
    }
}

#[instrument(skip(k))]
fn shadow_gap_order(k: &ShadowGapKind) -> u8 {
    match k {
        ShadowGapKind::Missing => 0,
        ShadowGapKind::Drifted => 1,
        ShadowGapKind::PossiblyStale => 2,
        ShadowGapKind::InfrastructureExtra => 3,
        ShadowGapKind::ShadowVerificationGap => 4,
    }
}

#[instrument(skip(row))]
fn is_shadow_verification_gap(row: &crate::shadow::ShadowRow) -> bool {
    if !matches!(row.status, ShadowStatus::Covered | ShadowStatus::Drifted)
        || !row.item_kind.is_type()
    {
        return false;
    }

    row.shadow_elicit_impl != ImplStatus::Complete.to_string()
        && row.shadow_elicit_impl != ImplStatus::CompleteFactory.to_string()
}

#[instrument(skip(row))]
fn build_shadow_verification_action(row: &crate::shadow::ShadowRow) -> String {
    let missing_our = row.shadow_missing_our_traits.as_str();
    let missing_external = row.shadow_missing_external_traits.as_str();
    let can_be_direct = row.shadow_can_be_direct == "true";

    if !missing_our.is_empty() && can_be_direct {
        format!(
            "Finish `{}` by adding our traits: {}; then add `impl ElicitComplete`",
            row.shadow_item,
            missing_our.replace(';', ", ")
        )
    } else if !missing_our.is_empty() {
        format!(
            "Finish `{}` by adding our traits: {}; also add external traits: {}",
            row.shadow_item,
            missing_our.replace(';', ", "),
            missing_external.replace(';', ", ")
        )
    } else if can_be_direct {
        format!("Add `impl ElicitComplete for {} {{}}`", row.shadow_item)
    } else {
        format!(
            "Add external traits to `{}` so it can support `ElicitComplete`: {}",
            row.shadow_item,
            missing_external.replace(';', ", ")
        )
    }
}
