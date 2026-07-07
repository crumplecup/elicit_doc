//! Impl coverage gap classification and consolidated gap reports.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::collect::{TraitPrereqs, TypeFeatureProbe};
use crate::impl_coverage::{ImplCoverageEntry, ImplCoverageReport, ImplStatus};
use crate::inventory::ItemKind;
use crate::trenchcoat::{WrapperCoverage, lookup_wrapper_coverage};

/// Full per-row worklist state for a core type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImplRowKind {
    /// Type already has `ElicitComplete`.
    Covered,
    /// Missing one or more elicitation-owned support traits.
    MissingOurTraits,
    /// All prerequisites are present; only `impl ElicitComplete` is missing.
    ReadyForElicitComplete,
    /// Missing external serde/schemars traits may be unlockable via features.
    FeatureGatedExternal,
    /// Direct `ElicitComplete` is not legal under the current upstream API.
    ExternallyBlocked,
}

impl std::fmt::Display for ImplRowKind {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Covered => write!(f, "Covered"),
            Self::MissingOurTraits => write!(f, "MissingOurTraits"),
            Self::ReadyForElicitComplete => write!(f, "ReadyForElicitComplete"),
            Self::FeatureGatedExternal => write!(f, "FeatureGatedExternal"),
            Self::ExternallyBlocked => write!(f, "ExternallyBlocked"),
        }
    }
}

/// Why a type lacks an `ElicitComplete` impl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImplGapKind {
    /// One or more of our five support traits are still missing.
    MissingOurTraits,
    /// All prerequisites are present; only `impl ElicitComplete` is missing.
    ReadyForElicitComplete,
    /// External serde/schemars traits may be unlockable via more dep features.
    FeatureGatedExternal,
}

impl std::fmt::Display for ImplGapKind {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingOurTraits => write!(f, "MissingOurTraits"),
            Self::ReadyForElicitComplete => write!(f, "ReadyForElicitComplete"),
            Self::FeatureGatedExternal => write!(f, "FeatureGatedExternal"),
        }
    }
}

/// One row in the consolidated impl gaps report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImplGapEntry {
    /// Source crate the type lives in (`uuid`, `url`, `elicitation`, …).
    pub source_crate: String,
    /// Canonical type path (e.g. `uuid::Uuid`).
    pub type_path: String,
    pub type_kind: ItemKind,
    pub is_generic: bool,
    /// Primary gap classification.
    pub gap_kind: ImplGapKind,
    /// Which of `Serialize`, `Deserialize`, `JsonSchema` are missing,
    /// annotated with `(absent)` or `(feature_gated)`.
    pub missing_external_traits: String,
    /// Which of our own 5 traits are still absent for this type.
    pub missing_our_traits: String,
    /// All five elicitation-owned support traits are present after direct + wrapper coverage.
    pub our_traits_complete: bool,
    /// Which coverage path currently satisfies the row, if any (`direct`, `wrapper`, `hybrid`).
    pub coverage_provider: String,
    /// Wrapper paths that contribute indirect coverage for this type.
    pub wrapper_paths: String,
    /// The external prerequisites are present, so `ElicitComplete` is legal.
    pub can_be_direct: bool,
    /// This type is a real `ElicitComplete` gap: legal to impl directly, but missing it.
    pub elicit_complete_gap: bool,
    /// External support is missing and the dep exposes candidate features that may unlock it.
    pub feature_gated_external: bool,
    /// External support is missing under the current feature set, so the orphan rule blocks
    /// a direct `ElicitComplete` impl.
    pub blocked_by_orphan_rule: bool,
    /// Cargo package whose features may unlock upstream serde/schemars support.
    pub feature_owner_crate: String,
    /// Feature flags available in the dep that could unlock serde/schemars support.
    ///
    /// Only populated when external support is feature-gated.  Semicolon-separated.
    pub candidate_unlock_features: String,
    /// Short recommended action.
    pub action: String,
}

/// Full diagnosis for one per-crate impl coverage row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImplRowAssessment {
    pub row_kind: ImplRowKind,
    pub primary_gap_kind: Option<ImplGapKind>,
    pub missing_external_traits: String,
    pub missing_our_traits: String,
    pub direct_missing_our_traits: String,
    pub our_traits_complete: bool,
    pub direct_our_traits_complete: bool,
    pub covered_indirectly: bool,
    pub coverage_provider: String,
    pub wrapper_paths: String,
    pub can_be_direct: bool,
    pub elicit_complete_gap: bool,
    pub feature_gated_external: bool,
    pub blocked_by_orphan_rule: bool,
    pub blocked_reason: String,
    pub feature_owner_crate: String,
    pub candidate_unlock_features: String,
    pub action: String,
}

/// Build the consolidated impl gaps list from multiple per-crate reports.
///
/// Only types with `ImplStatus::Missing` are candidates for inclusion. Fully-covered,
/// orphan-blocked "everything but" types are excluded because they are not actionable gaps.
#[instrument(skip(pairs, type_feature_probes), fields(num_reports = pairs.len()))]
pub fn build_impl_gaps(
    pairs: &[(&str, &ImplCoverageReport)],
    type_feature_probes: &HashMap<String, HashMap<String, TypeFeatureProbe>>,
    wrapper_coverage: &HashMap<String, Vec<WrapperCoverage>>,
) -> Vec<ImplGapEntry> {
    let mut entries = Vec::new();

    for (source_crate, report) in pairs {
        for entry in &report.entries {
            if !matches!(entry.elicit_impl, ImplStatus::Missing) {
                continue;
            }

            let feature_probe = type_feature_probes
                .get(*source_crate)
                .and_then(|m| m.get(&entry.type_path));
            let wrappers =
                lookup_wrapper_coverage(wrapper_coverage, &entry.type_path).map(Vec::as_slice);
            if let Some(gap_entry) = classify_impl_gap(source_crate, entry, feature_probe, wrappers)
            {
                entries.push(gap_entry);
            }
        }
    }

    entries.sort_by(|a, b| {
        gap_kind_order(&a.gap_kind)
            .cmp(&gap_kind_order(&b.gap_kind))
            .then(a.source_crate.cmp(&b.source_crate))
            .then(a.type_path.cmp(&b.type_path))
    });

    tracing::info!(
        total_gaps = entries.len(),
        missing_our_traits = entries
            .iter()
            .filter(|e| e.gap_kind == ImplGapKind::MissingOurTraits)
            .count(),
        ready_for_elicit_complete = entries
            .iter()
            .filter(|e| e.gap_kind == ImplGapKind::ReadyForElicitComplete)
            .count(),
        feature_gated = entries
            .iter()
            .filter(|e| e.gap_kind == ImplGapKind::FeatureGatedExternal)
            .count(),
        "built impl gaps report"
    );

    entries
}

/// Classify a single missing impl entry.
///
/// `feature_probe` carries row-specific report-crate feature context for surfaced
/// API types. When the probe shows that additional target-crate features would make
/// the external serde / schemars traits appear, the row is classified as
/// `FeatureGatedExternal` instead of a true orphan-rule blocker.
#[instrument(skip(entry, feature_probe, wrappers), fields(source_crate, type_path = %entry.type_path))]
pub fn assess_impl_entry(
    source_crate: &str,
    entry: &ImplCoverageEntry,
    feature_probe: Option<&TypeFeatureProbe>,
    wrappers: Option<&[WrapperCoverage]>,
) -> ImplRowAssessment {
    let wrapper_paths = join_wrapper_paths(wrappers);
    if matches!(
        entry.elicit_impl,
        ImplStatus::Complete | ImplStatus::CompleteFactory
    ) {
        return covered_row_assessment(entry, wrapper_paths);
    }

    let ctx = compute_impl_context(source_crate, entry, feature_probe, wrappers);
    let (row_kind, primary_gap_kind) = classify_impl_row_kind(&ctx);
    tracing::debug!(
        type_path = %entry.type_path,
        row_kind = %row_kind,
        our_traits_complete = ctx.our_traits_complete,
        direct_our_traits_complete = ctx.direct_our_traits_complete,
        indirect_elicit_complete = ctx.indirect_elicit_complete,
        covered_indirectly = ctx.covered_indirectly,
        wrappers_present = wrappers.map(|w| w.len()).unwrap_or(0),
        "assessed impl entry"
    );
    let messaging = ctx.to_messaging(entry, wrappers);
    let blocked_reason = build_impl_blocked_reason(&messaging);
    let action = build_impl_action(&row_kind, &messaging);

    ImplRowAssessment {
        row_kind,
        primary_gap_kind,
        missing_external_traits: ctx.missing_external.join(";"),
        missing_our_traits: ctx.missing_our.join(";"),
        direct_missing_our_traits: ctx.direct_missing_our.join(";"),
        our_traits_complete: ctx.our_traits_complete,
        direct_our_traits_complete: ctx.direct_our_traits_complete,
        covered_indirectly: ctx.covered_indirectly,
        coverage_provider: ctx.coverage_provider,
        wrapper_paths,
        can_be_direct: ctx.can_be_direct,
        elicit_complete_gap: ctx.elicit_complete_gap,
        feature_gated_external: ctx.feature_gated_external,
        blocked_by_orphan_rule: ctx.blocked_by_orphan_rule,
        blocked_reason,
        feature_owner_crate: ctx.feature_owner_crate,
        candidate_unlock_features: if ctx.feature_gated_external {
            ctx.candidate_unlock_features.join(";")
        } else {
            String::new()
        },
        action,
    }
}

#[derive(Debug)]
struct ImplAssessmentContext {
    missing_external: Vec<String>,
    direct_missing_our: Vec<&'static str>,
    missing_our: Vec<&'static str>,
    direct_our_traits_complete: bool,
    our_traits_complete: bool,
    covered_indirectly: bool,
    can_be_direct: bool,
    feature_gated_external: bool,
    blocked_by_orphan_rule: bool,
    indirect_elicit_complete: bool,
    elicit_complete_gap: bool,
    coverage_provider: String,
    feature_owner_crate: String,
    candidate_unlock_features: Vec<String>,
}

impl ImplAssessmentContext {
    #[instrument]
    fn to_messaging<'a>(
        &'a self,
        entry: &'a ImplCoverageEntry,
        wrappers: Option<&'a [WrapperCoverage]>,
    ) -> ImplGapMessaging<'a> {
        ImplGapMessaging {
            entry,
            missing_our: &self.missing_our,
            direct_missing_our: &self.direct_missing_our,
            effective_missing_our: &self.missing_our,
            missing_external: &self.missing_external,
            can_be_direct: self.can_be_direct,
            feature_gated_external: self.feature_gated_external,
            blocked_by_orphan_rule: self.blocked_by_orphan_rule,
            feature_owner_crate: &self.feature_owner_crate,
            candidate_unlock_features: &self.candidate_unlock_features,
            wrappers,
        }
    }
}

#[instrument(skip(entry, wrapper_paths))]
fn covered_row_assessment(entry: &ImplCoverageEntry, wrapper_paths: String) -> ImplRowAssessment {
    ImplRowAssessment {
        row_kind: ImplRowKind::Covered,
        primary_gap_kind: None,
        missing_external_traits: String::new(),
        missing_our_traits: String::new(),
        direct_missing_our_traits: String::new(),
        our_traits_complete: true,
        direct_our_traits_complete: true,
        covered_indirectly: false,
        coverage_provider: "direct".to_string(),
        wrapper_paths,
        can_be_direct: entry.can_be_direct(),
        elicit_complete_gap: false,
        feature_gated_external: false,
        blocked_by_orphan_rule: false,
        blocked_reason: String::new(),
        feature_owner_crate: String::new(),
        candidate_unlock_features: String::new(),
        action: String::new(),
    }
}

#[instrument(skip(source_crate, entry, feature_probe, wrappers))]
fn compute_impl_context(
    source_crate: &str,
    entry: &ImplCoverageEntry,
    feature_probe: Option<&TypeFeatureProbe>,
    wrappers: Option<&[WrapperCoverage]>,
) -> ImplAssessmentContext {
    let candidate_unlock_features = feature_probe
        .map(|probe| probe.candidate_unlock_features.clone())
        .unwrap_or_default();
    let feature_owner_crate = feature_probe
        .map(|probe| probe.feature_crate.clone())
        .unwrap_or_else(|| source_crate.to_string());

    let missing_external = missing_external_traits(&entry.prereqs);
    let direct_missing_our = entry.effective_missing_our_traits();
    let direct_our_traits_complete = direct_missing_our.is_empty();
    let covered_indirectly = wrappers.is_some_and(|known| {
        known.iter().any(|wrapper| {
            wrapper.wrapper_elicit_complete || wrapper.wrapper_prereqs.our_traits_complete()
        })
    });
    let missing_our = effective_missing_our_traits(&direct_missing_our, wrappers);
    let our_traits_complete = missing_our.is_empty();
    let can_be_direct = entry.can_be_direct();
    let feature_gated_external = !entry.lifetime_blocks_elicitation()
        && !can_be_direct
        && !candidate_unlock_features.is_empty()
        && feature_probe
            .and_then(|probe| probe.probed_prereqs.as_ref())
            .is_some_and(TraitPrereqs::can_be_direct);
    let blocked_by_orphan_rule =
        !entry.lifetime_blocks_elicitation() && !can_be_direct && !feature_gated_external;
    let indirect_elicit_complete = wrappers
        .unwrap_or(&[])
        .iter()
        .any(|wrapper| wrapper.wrapper_elicit_complete);
    let elicit_complete_gap = can_be_direct && !indirect_elicit_complete;
    let coverage_provider = determine_coverage_provider(
        &entry.elicit_impl,
        direct_our_traits_complete,
        indirect_elicit_complete,
        our_traits_complete,
    );

    ImplAssessmentContext {
        missing_external,
        direct_missing_our,
        missing_our,
        direct_our_traits_complete,
        our_traits_complete,
        covered_indirectly,
        can_be_direct,
        feature_gated_external,
        blocked_by_orphan_rule,
        indirect_elicit_complete,
        elicit_complete_gap,
        coverage_provider,
        feature_owner_crate,
        candidate_unlock_features,
    }
}

#[instrument(skip(ctx))]
fn classify_impl_row_kind(ctx: &ImplAssessmentContext) -> (ImplRowKind, Option<ImplGapKind>) {
    if ctx.indirect_elicit_complete {
        (ImplRowKind::Covered, None)
    } else if !ctx.our_traits_complete {
        (
            ImplRowKind::MissingOurTraits,
            Some(ImplGapKind::MissingOurTraits),
        )
    } else if ctx.elicit_complete_gap {
        (
            ImplRowKind::ReadyForElicitComplete,
            Some(ImplGapKind::ReadyForElicitComplete),
        )
    } else if ctx.feature_gated_external {
        (
            ImplRowKind::FeatureGatedExternal,
            Some(ImplGapKind::FeatureGatedExternal),
        )
    } else {
        (ImplRowKind::ExternallyBlocked, None)
    }
}

#[instrument(skip(wrappers))]
fn join_wrapper_paths(wrappers: Option<&[WrapperCoverage]>) -> String {
    wrappers
        .unwrap_or(&[])
        .iter()
        .map(|wrapper| wrapper.wrapper_path.as_str())
        .collect::<Vec<_>>()
        .join(";")
}

#[instrument]
fn classify_impl_gap(
    source_crate: &str,
    entry: &ImplCoverageEntry,
    feature_probe: Option<&TypeFeatureProbe>,
    wrappers: Option<&[WrapperCoverage]>,
) -> Option<ImplGapEntry> {
    let assessment = assess_impl_entry(source_crate, entry, feature_probe, wrappers);
    let gap_kind = assessment.primary_gap_kind.clone()?;

    Some(ImplGapEntry {
        source_crate: source_crate.to_string(),
        type_path: entry.type_path.clone(),
        type_kind: entry.type_kind,
        is_generic: entry.is_generic,
        gap_kind,
        missing_external_traits: assessment.missing_external_traits,
        missing_our_traits: assessment.missing_our_traits,
        our_traits_complete: assessment.our_traits_complete,
        coverage_provider: assessment.coverage_provider,
        wrapper_paths: assessment.wrapper_paths,
        can_be_direct: assessment.can_be_direct,
        elicit_complete_gap: assessment.elicit_complete_gap,
        feature_gated_external: assessment.feature_gated_external,
        blocked_by_orphan_rule: assessment.blocked_by_orphan_rule,
        feature_owner_crate: assessment.feature_owner_crate,
        candidate_unlock_features: assessment.candidate_unlock_features,
        action: assessment.action,
    })
}

#[instrument(skip(k))]
fn gap_kind_order(k: &ImplGapKind) -> u8 {
    match k {
        ImplGapKind::MissingOurTraits => 0,
        ImplGapKind::ReadyForElicitComplete => 1,
        ImplGapKind::FeatureGatedExternal => 2,
    }
}

#[instrument(skip(wrappers))]
fn merge_wrapper_prereqs(wrappers: Option<&[WrapperCoverage]>) -> TraitPrereqs {
    let mut merged = TraitPrereqs::default();
    for wrapper in wrappers.unwrap_or(&[]) {
        merged.merge(&wrapper.wrapper_prereqs);
    }
    merged
}

#[instrument]
fn effective_missing_our_traits(
    direct_missing_our: &[&'static str],
    wrappers: Option<&[WrapperCoverage]>,
) -> Vec<&'static str> {
    let merged_wrapper_prereqs = merge_wrapper_prereqs(wrappers);
    direct_missing_our
        .iter()
        .copied()
        .filter(|trait_name| match *trait_name {
            "Elicitation" => !merged_wrapper_prereqs.elicitation_trait,
            "ElicitIntrospect" => !merged_wrapper_prereqs.elicit_introspect,
            "ElicitSpec" => !merged_wrapper_prereqs.elicit_spec,
            "ElicitPromptTree" => !merged_wrapper_prereqs.elicit_prompt_tree,
            "ToCodeLiteral" => !merged_wrapper_prereqs.to_code_literal,
            _ => true,
        })
        .collect()
}

#[instrument(skip(impl_status, direct_our_traits_complete, indirect_elicit_complete, effective_our_traits_complete))]
fn determine_coverage_provider(
    impl_status: &ImplStatus,
    direct_our_traits_complete: bool,
    indirect_elicit_complete: bool,
    effective_our_traits_complete: bool,
) -> String {
    let direct_complete = matches!(
        impl_status,
        ImplStatus::Complete | ImplStatus::CompleteFactory
    ) || direct_our_traits_complete;
    match (
        direct_complete,
        indirect_elicit_complete || effective_our_traits_complete && !direct_our_traits_complete,
    ) {
        (true, true) => "hybrid".to_string(),
        (true, false) => "direct".to_string(),
        (false, true) => "wrapper".to_string(),
        (false, false) => String::new(),
    }
}

#[instrument(skip(prereqs))]
fn missing_external_traits(prereqs: &TraitPrereqs) -> Vec<String> {
    [
        (prereqs.serialize, "Serialize"),
        (prereqs.deserialize, "Deserialize"),
        (prereqs.json_schema, "JsonSchema"),
    ]
    .into_iter()
    .filter(|(present, _)| !present)
    .map(|(_, name)| format!("{name}(absent)"))
    .collect()
}

/// Shared gap-analysis inputs for action and blocked-reason strings.
struct ImplGapMessaging<'a> {
    entry: &'a ImplCoverageEntry,
    missing_our: &'a [&'a str],
    direct_missing_our: &'a [&'a str],
    effective_missing_our: &'a [&'a str],
    missing_external: &'a [String],
    can_be_direct: bool,
    feature_gated_external: bool,
    blocked_by_orphan_rule: bool,
    feature_owner_crate: &'a str,
    candidate_unlock_features: &'a [String],
    wrappers: Option<&'a [WrapperCoverage]>,
}

#[instrument(skip(msg))]
fn build_missing_our_traits_action(msg: &ImplGapMessaging<'_>) -> String {
    let type_path = &msg.entry.type_path;
    let missing_our = msg.missing_our;
    let direct_missing_our = msg.direct_missing_our;
    let missing_external = msg.missing_external;
    let can_be_direct = msg.can_be_direct;
    let feature_gated_external = msg.feature_gated_external;
    let feature_owner_crate = msg.feature_owner_crate;
    let candidate_unlock_features = msg.candidate_unlock_features;
    let wrappers = msg.wrappers;
    let wrapper_paths = wrappers
        .unwrap_or(&[])
        .iter()
        .map(|wrapper| wrapper.wrapper_path.as_str())
        .collect::<Vec<_>>();
    let wrapper_note = if wrapper_paths.is_empty() {
        String::new()
    } else {
        format!(
            " Known wrappers for indirect coverage: {}.",
            wrapper_paths.join(", ")
        )
    };

    if !wrapper_paths.is_empty() && missing_our.len() < direct_missing_our.len() {
        format!(
            "Finish indirect coverage for `{}` by completing wrapper-provided traits: {}.{}",
            type_path,
            missing_our.join(", "),
            wrapper_note
        )
    } else if can_be_direct {
        format!(
            "Add direct support traits to `{}`: {}; then add `impl ElicitComplete`{}",
            type_path,
            missing_our.join(", "),
            wrapper_note
        )
    } else if feature_gated_external {
        format!(
            "Add support traits to `{}`: {}; also enable `{}` features: {}.{}",
            type_path,
            missing_our.join(", "),
            feature_owner_crate,
            candidate_unlock_features.join(", "),
            wrapper_note
        )
    } else {
        format!(
            "Add support traits to `{}`: {}; external blockers remain: {}.{}",
            type_path,
            missing_our.join(", "),
            missing_external.join(", "),
            wrapper_note
        )
    }
}

#[instrument(skip(row_kind, msg))]
fn build_impl_action(row_kind: &ImplRowKind, msg: &ImplGapMessaging<'_>) -> String {
    match row_kind {
        ImplRowKind::Covered => String::new(),
        ImplRowKind::MissingOurTraits => build_missing_our_traits_action(msg),
        ImplRowKind::ReadyForElicitComplete => format!(
            "Add `impl ElicitComplete for {} {{}}` in elicitation crate",
            msg.entry.type_path
        ),
        ImplRowKind::FeatureGatedExternal => format!(
            "Enable additional `{feature_owner_crate}` features in the workspace: {}; \
             then re-check whether `ElicitComplete` becomes legal for `{}`",
            msg.candidate_unlock_features.join(", "),
            msg.entry.type_path,
            feature_owner_crate = msg.feature_owner_crate
        ),
        ImplRowKind::ExternallyBlocked => format!(
            "`{}` is everything-but complete. Do not flag missing `ElicitComplete`; direct impl is blocked by upstream traits: {}",
            msg.entry.type_path,
            msg.missing_external.join(", ")
        ),
    }
}

#[instrument(skip(msg))]
fn build_impl_blocked_reason(msg: &ImplGapMessaging<'_>) -> String {
    let entry = msg.entry;
    let missing_external = msg.missing_external;
    let direct_missing_our = msg.direct_missing_our;
    let effective_missing_our = msg.effective_missing_our;
    let feature_gated_external = msg.feature_gated_external;
    let blocked_by_orphan_rule = msg.blocked_by_orphan_rule;
    let feature_owner_crate = msg.feature_owner_crate;
    let candidate_unlock_features = msg.candidate_unlock_features;
    let wrappers = msg.wrappers;
    if !direct_missing_our.is_empty() && effective_missing_our.len() < direct_missing_our.len() {
        let wrapper_paths = wrappers
            .unwrap_or(&[])
            .iter()
            .map(|wrapper| wrapper.wrapper_path.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return format!(
            "wrapper coverage reduces direct trait gaps; remaining uncovered traits: {} (wrappers: {})",
            effective_missing_our.join(", "),
            wrapper_paths
        );
    }
    if entry.lifetime_blocks_elicitation() {
        "lifetime-bound type: direct `ElicitComplete` is illegal because `Elicitation` requires `'static`".to_string()
    } else if feature_gated_external {
        format!(
            "workspace is not enabling candidate `{feature_owner_crate}` features that may unlock external traits: {}",
            candidate_unlock_features.join(", ")
        )
    } else if blocked_by_orphan_rule {
        format!(
            "orphan rule blocks direct `ElicitComplete` until upstream provides: {}",
            missing_external.join(", ")
        )
    } else {
        String::new()
    }
}
