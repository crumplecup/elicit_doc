//! CSV report serialization.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::amenable_gaps::{AmenableCoverageReport, AmenableGapEntry, AmenableGapKind};
use crate::collect::TypeFeatureProbe;
use crate::error::{ElicitDocError, ElicitDocResult};
use crate::gaps::{
    ImplGapKind, ImplRowKind, ShadowCoverageKind, assess_impl_entry, assess_shadow_row,
};
use crate::impl_coverage::{ImplCoverageEntry, ImplCoverageReport};
use crate::inventory::Stability;
use crate::shadow::ShadowReport;
use crate::skip_list::{MethodSkipMap, SkipMap};
use crate::trenchcoat::{WrapperCoverage, WrapperCoverageMap, lookup_wrapper_coverage};

/// Count entries in `report` whose elicitation-owned traits are all covered,
/// taking trenchcoat/wrapper coverage into account.
///
/// This is the authoritative coverage count used in checklist headers and CLI
/// summaries. It produces higher (correct) numbers than the raw-trait-only
/// `ImplCoverageReport::coverage_complete_count()` because it credits wrapper
/// types that carry the required traits on behalf of the raw foreign type.
#[instrument(skip(report, wrapper_coverage), fields(source_crate = %report.source_crate))]
pub fn wrapper_aware_covered_count(
    report: &ImplCoverageReport,
    wrapper_coverage: Option<&WrapperCoverageMap>,
) -> usize {
    let empty: &[WrapperCoverage] = &[];
    report
        .entries
        .iter()
        .filter(|entry| {
            let wrappers = wrapper_coverage
                .and_then(|m| lookup_wrapper_coverage(m, &entry.type_path))
                .map(Vec::as_slice)
                .unwrap_or(empty);
            let assessment = assess_impl_entry(&report.source_crate, entry, None, Some(wrappers));
            assessment.our_traits_complete
        })
        .count()
}

/// Convert a bool trait presence into a two-value availability string.
///
/// - `"present"` — impl was found in the dep's rustdoc JSON
/// - `"absent"` — no impl found (dep was built with its activated features)
fn trait_avail(present: bool) -> &'static str {
    if present { "present" } else { "absent" }
}

/// Write an [`ImplCoverageReport`] to a CSV file at `path`.
#[instrument(skip(report, path), fields(path = %path.display()))]
pub fn write_impl_coverage_csv(
    report: &ImplCoverageReport,
    type_feature_probes: Option<&HashMap<String, TypeFeatureProbe>>,
    wrapper_coverage: Option<&WrapperCoverageMap>,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let mut wtr = csv::Writer::from_path(path).map_err(|e| ElicitDocError::csv(e.to_string()))?;

    wtr.write_record([
        "type_path",
        "type_kind",
        "api_family",
        "is_generic",
        "lifetime_params",
        "type_params",
        "elicit_impl",
        "proof_test",
        "composition_test",
        "row_kind",
        "primary_gap_kind",
        "our_traits_complete",
        "direct_our_traits_complete",
        "covered_indirectly",
        "coverage_provider",
        "wrapper_paths",
        "direct_missing_our_traits",
        "feature_unlock_possible",
        "feature_owner_crate",
        "blocked_reason",
        // ElicitComplete supertrait prereqs (present / absent / feature_gated)
        "has_serialize",
        "has_deserialize",
        "has_json_schema",
        "has_elicitation",
        "has_elicit_introspect",
        "has_elicit_spec",
        "has_elicit_prompt_tree",
        "has_to_code_literal",
        "can_be_direct",
        "missing_external_traits",
        "missing_our_traits",
        "candidate_unlock_features",
        "action",
        "notes",
    ])
    .map_err(|e| ElicitDocError::csv(e.to_string()))?;

    let mut rows: Vec<_> = report
        .entries
        .iter()
        .map(|entry| {
            let assessment = assess_impl_entry(
                &report.source_crate,
                entry,
                type_feature_probes.and_then(|m| m.get(&entry.type_path)),
                wrapper_coverage
                    .and_then(|m| lookup_wrapper_coverage(m, &entry.type_path).map(Vec::as_slice)),
            );
            (entry, assessment)
        })
        .collect();
    rows.sort_by(
        |(left_entry, left_assessment), (right_entry, right_assessment)| {
            let left_family = api_family(&left_entry.type_path);
            let right_family = api_family(&right_entry.type_path);
            impl_row_kind_order(&left_assessment.row_kind)
                .cmp(&impl_row_kind_order(&right_assessment.row_kind))
                .then(left_family.cmp(&right_family))
                .then(left_entry.type_path.cmp(&right_entry.type_path))
        },
    );

    for (entry, assessment) in rows {
        let p = &entry.prereqs;
        let avail = |present: bool| trait_avail(present);
        wtr.write_record([
            &entry.type_path,
            &entry.type_kind.to_string(),
            &api_family(&entry.type_path),
            &entry.is_generic.to_string(),
            &entry.lifetime_params.join(";"),
            &entry.type_params.join(";"),
            &entry.elicit_impl.to_string(),
            &entry.proof_test.to_string(),
            &entry.composition_test.to_string(),
            &assessment.row_kind.to_string(),
            &assessment
                .primary_gap_kind
                .as_ref()
                .map(ImplGapKind::to_string)
                .unwrap_or_default(),
            &assessment.our_traits_complete.to_string(),
            &assessment.direct_our_traits_complete.to_string(),
            &assessment.covered_indirectly.to_string(),
            &assessment.coverage_provider,
            &assessment.wrapper_paths,
            &assessment.direct_missing_our_traits,
            &assessment.feature_gated_external.to_string(),
            &assessment.feature_owner_crate,
            &assessment.blocked_reason,
            avail(p.serialize),
            avail(p.deserialize),
            avail(p.json_schema),
            avail(p.elicitation_trait),
            avail(p.elicit_introspect),
            avail(p.elicit_spec),
            avail(p.elicit_prompt_tree),
            avail(p.to_code_literal),
            &assessment.can_be_direct.to_string(),
            &assessment.missing_external_traits,
            &assessment.missing_our_traits,
            &assessment.candidate_unlock_features,
            &assessment.action,
            &entry.notes,
        ])
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    }

    wtr.flush()
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    tracing::info!(path = %path.display(), rows = report.entries.len(), "wrote impl coverage CSV");
    Ok(())
}

/// Write a [`ShadowReport`] to a CSV file at `path`.
#[instrument(skip(report, path), fields(path = %path.display()))]
pub fn write_shadow_csv(report: &ShadowReport, path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let mut wtr = csv::Writer::from_path(path).map_err(|e| ElicitDocError::csv(e.to_string()))?;

    wtr.write_record([
        "item_path",
        "item_kind",
        "api_family",
        "status",
        "coverage_kind",
        "primary_gap_kind",
        "shadow_item",
        "drift_confidence",
        "shadow_elicit_impl",
        "verification_gap",
        "verification_ready",
        "shadow_can_be_direct",
        "shadow_missing_external_traits",
        "shadow_missing_our_traits",
        "action",
        "notes",
    ])
    .map_err(|e| ElicitDocError::csv(e.to_string()))?;

    let mut rows: Vec<_> = report
        .rows
        .iter()
        .map(|row| (row, assess_shadow_row(row)))
        .collect();
    rows.sort_by(
        |(left_row, left_assessment), (right_row, right_assessment)| {
            let left_family = api_family(&left_row.item_path);
            let right_family = api_family(&right_row.item_path);
            shadow_row_kind_order(
                &left_assessment.coverage_kind,
                left_assessment.verification_gap,
            )
            .cmp(&shadow_row_kind_order(
                &right_assessment.coverage_kind,
                right_assessment.verification_gap,
            ))
            .then(left_family.cmp(&right_family))
            .then(left_row.item_path.cmp(&right_row.item_path))
        },
    );

    for (row, assessment) in rows {
        wtr.write_record([
            &row.item_path,
            &row.item_kind.to_string(),
            &api_family(&row.item_path),
            &row.status.to_string(),
            &assessment.coverage_kind.to_string(),
            &assessment
                .primary_gap_kind
                .as_ref()
                .map(|kind| kind.to_string())
                .unwrap_or_default(),
            &row.shadow_item,
            &row.drift_confidence,
            &row.shadow_elicit_impl,
            &assessment.verification_gap.to_string(),
            &assessment.verification_ready.to_string(),
            &row.shadow_can_be_direct,
            &row.shadow_missing_external_traits,
            &row.shadow_missing_our_traits,
            &assessment.action,
            &row.notes,
        ])
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    }

    wtr.flush()
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    tracing::info!(path = %path.display(), rows = report.rows.len(), "wrote shadow CSV");
    Ok(())
}

fn api_family(path: &str) -> String {
    let mut parts = path.split("::");
    let mut family = Vec::with_capacity(3);
    for _ in 0..3 {
        if let Some(part) = parts.next() {
            family.push(part);
        } else {
            break;
        }
    }
    family.join("::")
}

fn impl_row_kind_order(kind: &ImplRowKind) -> u8 {
    match kind {
        ImplRowKind::MissingOurTraits => 0,
        ImplRowKind::ReadyForElicitComplete => 1,
        ImplRowKind::FeatureGatedExternal => 2,
        ImplRowKind::ExternallyBlocked => 3,
        ImplRowKind::Covered => 4,
    }
}

fn shadow_row_kind_order(kind: &ShadowCoverageKind, verification_gap: bool) -> u8 {
    match (kind, verification_gap) {
        (ShadowCoverageKind::Missing, _) => 0,
        (ShadowCoverageKind::Drifted, _) => 1,
        (ShadowCoverageKind::Covered, true) => 2,
        (ShadowCoverageKind::PossiblyStale, _) => 3,
        (ShadowCoverageKind::InfrastructureExtra, _) => 4,
        (ShadowCoverageKind::Covered, false) => 5,
    }
}

/// Write the consolidated impl gaps list to a CSV file at `path`.
#[instrument(skip(entries, path), fields(path = %path.display()))]
pub fn write_impl_gaps_csv(
    entries: &[crate::gaps::ImplGapEntry],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let mut wtr = csv::Writer::from_path(path).map_err(|e| ElicitDocError::csv(e.to_string()))?;

    wtr.write_record([
        "source_crate",
        "type_path",
        "type_kind",
        "is_generic",
        "gap_kind",
        "our_traits_complete",
        "coverage_provider",
        "wrapper_paths",
        "can_be_direct",
        "elicit_complete_gap",
        "feature_gated_external",
        "blocked_by_orphan_rule",
        "missing_external_traits",
        "missing_our_traits",
        "feature_owner_crate",
        "candidate_unlock_features",
        "action",
    ])
    .map_err(|e| ElicitDocError::csv(e.to_string()))?;

    for e in entries {
        wtr.write_record([
            &e.source_crate,
            &e.type_path,
            &e.type_kind.to_string(),
            &e.is_generic.to_string(),
            &e.gap_kind.to_string(),
            &e.our_traits_complete.to_string(),
            &e.coverage_provider,
            &e.wrapper_paths,
            &e.can_be_direct.to_string(),
            &e.elicit_complete_gap.to_string(),
            &e.feature_gated_external.to_string(),
            &e.blocked_by_orphan_rule.to_string(),
            &e.missing_external_traits,
            &e.missing_our_traits,
            &e.feature_owner_crate,
            &e.candidate_unlock_features,
            &e.action,
        ])
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    }

    wtr.flush()
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    tracing::info!(path = %path.display(), rows = entries.len(), "wrote impl gaps CSV");
    Ok(())
}

/// Write the consolidated shadow gaps list to a CSV file at `path`.
#[instrument(skip(entries, path), fields(path = %path.display()))]
pub fn write_shadow_gaps_csv(
    entries: &[crate::gaps::ShadowGapEntry],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let mut wtr = csv::Writer::from_path(path).map_err(|e| ElicitDocError::csv(e.to_string()))?;

    wtr.write_record([
        "target_crate",
        "shadow_crate",
        "item_path",
        "item_kind",
        "gap_kind",
        "matched_shadow_item",
        "drift_confidence",
        "shadow_elicit_impl",
        "shadow_can_be_direct",
        "shadow_missing_external_traits",
        "shadow_missing_our_traits",
        "action",
        "notes",
    ])
    .map_err(|e| ElicitDocError::csv(e.to_string()))?;

    for e in entries {
        wtr.write_record([
            &e.target_crate,
            &e.shadow_crate,
            &e.item_path,
            &e.item_kind.to_string(),
            &e.gap_kind.to_string(),
            &e.matched_shadow_item,
            &e.drift_confidence,
            &e.shadow_elicit_impl,
            &e.shadow_can_be_direct,
            &e.shadow_missing_external_traits,
            &e.shadow_missing_our_traits,
            &e.action,
            &e.notes,
        ])
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    }

    wtr.flush()
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    tracing::info!(path = %path.display(), rows = entries.len(), "wrote shadow gaps CSV");
    Ok(())
}

/// Write the trenchcoat report to a CSV file at `path`.
#[instrument(skip(entries, path), fields(path = %path.display()))]
pub fn write_trenchcoats_csv(
    entries: &[crate::trenchcoat::TrenchcoatEntry],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let mut wtr = csv::Writer::from_path(path).map_err(|e| ElicitDocError::csv(e.to_string()))?;

    wtr.write_record([
        "foreign_crate",
        "foreign_type",
        "wrapper_path",
        "wrapper_elicit_complete",
        "wrapper_missing_our_traits",
        "foreign_missing_our_traits",
    ])
    .map_err(|e| ElicitDocError::csv(e.to_string()))?;

    for e in entries {
        wtr.write_record([
            &e.foreign_crate,
            &e.foreign_type,
            &e.wrapper_path,
            &e.wrapper_elicit_complete.to_string(),
            &e.wrapper_missing_our_traits,
            &e.foreign_missing_our_traits,
        ])
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    }

    wtr.flush()
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    tracing::info!(path = %path.display(), rows = entries.len(), "wrote trenchcoats CSV");
    Ok(())
}

// ── Checklist ────────────────────────────────────────────────────────────────

/// Which tier of work remains for a type in the implementation checklist.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum ChecklistTier {
    /// Trenchcoat needed; all five elicitation-owned traits already present on raw type.
    TrenchcoatOnly,
    /// Trenchcoat needed; some of our traits present, rest still missing.
    TrenchcoatAndSomeTraits,
    /// Trenchcoat needed; none of our traits implemented yet.
    TrenchcoatAndAllTraits,
    /// Has a lifetime parameter — trenchcoat must own the data.
    LifetimeBound,
    /// Could be unblocked by enabling upstream features.
    FeatureGated,
}

fn checklist_tier(
    entry: &ImplCoverageEntry,
    assessment: &crate::gaps::ImplRowAssessment,
) -> Option<ChecklistTier> {
    // Covered = ElicitComplete present (directly or via wrapper). Truly done.
    if assessment.row_kind == ImplRowKind::Covered {
        return None;
    }
    if entry.lifetime_blocks_elicitation() {
        return Some(ChecklistTier::LifetimeBound);
    }
    if assessment.feature_gated_external {
        return Some(ChecklistTier::FeatureGated);
    }
    // our_traits_complete but not Covered: trenchcoat has all 5 traits, needs `impl ElicitComplete`.
    if assessment.our_traits_complete {
        return Some(ChecklistTier::TrenchcoatOnly);
    }
    let p = &entry.prereqs;
    let any_our = p.elicitation_trait
        || p.elicit_introspect
        || p.elicit_spec
        || p.elicit_prompt_tree
        || p.to_code_literal;
    if any_our {
        Some(ChecklistTier::TrenchcoatAndSomeTraits)
    } else {
        Some(ChecklistTier::TrenchcoatAndAllTraits)
    }
}

/// Format the type path with generic/lifetime params for checklist display.
fn fmt_type_label(entry: &ImplCoverageEntry) -> String {
    if entry.lifetime_params.is_empty() && entry.type_params.is_empty() {
        return entry.type_path.clone();
    }
    let mut params = Vec::new();
    for lp in &entry.lifetime_params {
        if lp.starts_with('\'') {
            params.push(lp.clone());
        } else {
            params.push(format!("'{lp}"));
        }
    }
    for tp in &entry.type_params {
        params.push(tp.clone());
    }
    format!("{}<{}>", entry.type_path, params.join(", "))
}

/// Which of our five traits are present vs missing, as two short strings.
fn our_trait_status(entry: &ImplCoverageEntry) -> (String, String) {
    let p = &entry.prereqs;
    let all = [
        ("Elicitation", p.elicitation_trait),
        ("ElicitIntrospect", p.elicit_introspect),
        ("ElicitSpec", p.elicit_spec),
        ("ElicitPromptTree", p.elicit_prompt_tree),
        ("ToCodeLiteral", p.to_code_literal),
    ];
    let present: Vec<&str> = all.iter().filter(|(_, ok)| *ok).map(|(n, _)| *n).collect();
    let missing: Vec<&str> = all.iter().filter(|(_, ok)| !ok).map(|(n, _)| *n).collect();
    (present.join(", "), missing.join(", "))
}

fn write_section(
    out: &mut String,
    heading: &str,
    description: &str,
    entries: &[(String, String)], // (label, detail)
) {
    if entries.is_empty() {
        return;
    }
    let _ = writeln!(out, "## {heading}");
    let _ = writeln!(out);
    let _ = writeln!(out, "{description}");
    let _ = writeln!(out);
    for (label, detail) in entries {
        if detail.is_empty() {
            let _ = writeln!(out, "- [ ] `{label}`");
        } else {
            let _ = writeln!(out, "- [ ] `{label}` — {detail}");
        }
    }
    let _ = writeln!(out);
}

/// Write a markdown implementation checklist for a single source crate.
///
/// Types are grouped into tiers by how much work remains before a trenchcoat
/// can be made `ElicitComplete`.  Covered types are omitted.  Types listed in
/// `skip` are excluded from both the coverage count and the open-task sections,
/// and instead appear in a dedicated "Exceptions" section.
#[instrument(skip(report, wrapper_coverage, skip, path), fields(path = %path.display(), crate_name = %report.source_crate))]
pub fn write_impl_checklist_md(
    report: &ImplCoverageReport,
    wrapper_coverage: Option<&WrapperCoverageMap>,
    skip: Option<&SkipMap>,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let empty_skip = SkipMap::new();
    let skip = skip.unwrap_or(&empty_skip);

    let empty_wrappers: &[WrapperCoverage] = &[];
    let mut rows: Vec<(&ImplCoverageEntry, crate::gaps::ImplRowAssessment)> = report
        .entries
        .iter()
        .filter(|entry| !skip.contains_key(&entry.type_path))
        .map(|entry| {
            let wrappers = wrapper_coverage
                .and_then(|m| lookup_wrapper_coverage(m, &entry.type_path))
                .map(Vec::as_slice)
                .unwrap_or(empty_wrappers);
            let assessment = assess_impl_entry(&report.source_crate, entry, None, Some(wrappers));
            (entry, assessment)
        })
        .collect();
    rows.sort_by(|(a, _), (b, _)| a.type_path.cmp(&b.type_path));

    let complete = rows
        .iter()
        .filter(|(_, assessment)| assessment.row_kind == ImplRowKind::Covered)
        .count();
    let total = rows.len();
    let pct = if total == 0 {
        100.0
    } else {
        complete as f32 / total as f32 * 100.0
    };

    let mut out = String::new();
    let _ = writeln!(
        out,
        "# `{}` implementation checklist ({})",
        report.source_crate, report.source_version
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "_Generated by elicit_doc · {complete}/{total} ElicitComplete ({pct:.1}%)_"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Every type needs a trenchcoat that can be `ElicitComplete`."
    );
    let _ = writeln!(
        out,
        "The sections below are ordered by how much work remains."
    );
    let _ = writeln!(out);

    let mut tc_only: Vec<(String, String)> = Vec::new();
    let mut tc_some: Vec<(String, String)> = Vec::new();
    let mut tc_all: Vec<(String, String)> = Vec::new();
    let mut lifetime_bound: Vec<(String, String)> = Vec::new();
    let mut feature_gated: Vec<(String, String)> = Vec::new();

    for (entry, assessment) in &rows {
        let Some(tier) = checklist_tier(entry, assessment) else {
            continue;
        };
        let label = fmt_type_label(entry);
        let kind = entry.type_kind.to_string();
        let detail = match tier {
            ChecklistTier::TrenchcoatOnly => {
                if assessment.wrapper_paths.is_empty() {
                    format!("{kind} — our traits complete; declare `impl ElicitComplete`")
                } else {
                    format!(
                        "{kind} — trenchcoat `{}`; declare `impl ElicitComplete`",
                        assessment.wrapper_paths
                    )
                }
            }
            ChecklistTier::TrenchcoatAndSomeTraits => {
                let (present, missing) = our_trait_status(entry);
                format!("{kind} — present: {present}; missing: {missing}")
            }
            ChecklistTier::TrenchcoatAndAllTraits => {
                format!("{kind} — implement all five our-traits + add trenchcoat")
            }
            ChecklistTier::LifetimeBound => {
                let (present, missing) = our_trait_status(entry);
                let detail = if missing.is_empty() {
                    format!("{kind} — lifetime-bound; trenchcoat must own the data")
                } else {
                    format!(
                        "{kind} — lifetime-bound; trenchcoat must own the data; missing: {missing}"
                    )
                };
                let _ = present;
                detail
            }
            ChecklistTier::FeatureGated => {
                format!(
                    "{kind} — enable features: {}",
                    assessment.candidate_unlock_features
                )
            }
        };

        match tier {
            ChecklistTier::TrenchcoatOnly => tc_only.push((label, detail)),
            ChecklistTier::TrenchcoatAndSomeTraits => tc_some.push((label, detail)),
            ChecklistTier::TrenchcoatAndAllTraits => tc_all.push((label, detail)),
            ChecklistTier::LifetimeBound => lifetime_bound.push((label, detail)),
            ChecklistTier::FeatureGated => feature_gated.push((label, detail)),
        }
    }

    write_section(
        &mut out,
        "Needs ElicitComplete (our traits complete)",
        "All five elicitation-owned traits are present (directly or via trenchcoat). \
         The remaining step is to add `Serialize + Deserialize + JsonSchema` to the trenchcoat \
         and declare `impl ElicitComplete`.",
        &tc_only,
    );
    write_section(
        &mut out,
        "Trenchcoat + complete our traits",
        "Some elicitation-owned traits are already present. \
         Add the missing ones to the raw type, then create a trenchcoat.",
        &tc_some,
    );
    write_section(
        &mut out,
        "Trenchcoat + all our traits",
        "No elicitation-owned traits implemented yet. \
         Implement all five on the raw type, then create a trenchcoat.",
        &tc_all,
    );
    write_section(
        &mut out,
        "Lifetime-bound (trenchcoat must own the data)",
        "These types carry a lifetime parameter. \
         `Elicitation` requires `'static`, so a trenchcoat must use owned fields.",
        &lifetime_bound,
    );
    write_section(
        &mut out,
        "Feature-gated (enable upstream features)",
        "Enabling additional upstream features may unlock `Serialize + Deserialize + JsonSchema`.",
        &feature_gated,
    );

    // Intentionally-skipped section — sorted for stable output.
    if !skip.is_empty() {
        let mut sorted: Vec<(&String, &String)> = skip.iter().collect();
        sorted.sort_by_key(|(k, _)| k.as_str());
        let _ = writeln!(out, "## Exceptions");
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "These types are excluded from the coverage count for the reasons listed."
        );
        let _ = writeln!(out);
        for (type_path, reason) in &sorted {
            let _ = writeln!(out, "- `{type_path}` — {reason}");
        }
        let _ = writeln!(out);
    }

    std::fs::write(path, &out).map_err(|e| ElicitDocError::io(e.to_string()))?;
    tracing::info!(path = %path.display(), "wrote impl checklist");
    Ok(())
}

/// Write a markdown method checklist for one shadow crate.
///
/// Render the shadow checklist markdown.
///
/// Sections (in order):
/// 1. **Types to shadow** — upstream Struct/Enum items with no shadow at all, drawn from
///    `report.rows` where `status == Missing`.  Types present in `type_skip` are excluded
///    and listed in a separate "Exceptions" subsection.
/// 2. **Methods to add** — per-type method gaps for already-shadowed types.
/// 3. **Complete types** — already-shadowed types with full method coverage.
///
/// `method_skip` removes deprecated/intentionally-skipped methods from section 2.
#[instrument(
    skip(report, type_skip, method_skip, path),
    fields(shadow = %report.shadow_crate, path = %path.display())
)]
pub fn write_shadow_checklist_md(
    report: &ShadowReport,
    type_skip: Option<&SkipMap>,
    method_skip: Option<&MethodSkipMap>,
    path: &Path,
) -> ElicitDocResult<()> {
    use crate::inventory::ItemKind;
    use crate::shadow::{ShadowStatus, TypeMethodCoverage};

    let empty_type_skip = SkipMap::new();
    let type_skip = type_skip.unwrap_or(&empty_type_skip);
    let empty_method_skip = MethodSkipMap::new();
    let method_skip = method_skip.unwrap_or(&empty_method_skip);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    // Adjust totals: skipped methods are removed from both numerator and denominator.
    // Applies to both already-covered types and not-yet-shadowed types.
    let count_skipped = |tc: &TypeMethodCoverage| -> usize {
        method_skip
            .get(&tc.upstream_type)
            .map(|entry| {
                tc.missing
                    .iter()
                    .filter(|m| entry.methods.contains(*m))
                    .count()
            })
            .unwrap_or(0)
    };
    let skipped_covered: usize = report.method_coverage.iter().map(&count_skipped).sum();
    let skipped_missing: usize = report.missing_type_methods.iter().map(&count_skipped).sum();
    let skipped_total = skipped_covered + skipped_missing;
    let total_methods: usize = report
        .method_coverage
        .iter()
        .map(TypeMethodCoverage::upstream_count)
        .sum::<usize>()
        .saturating_sub(skipped_covered)
        + report
            .missing_type_methods
            .iter()
            .map(|tc| tc.missing.len())
            .sum::<usize>()
            .saturating_sub(skipped_missing);
    let covered_methods: usize = report
        .method_coverage
        .iter()
        .map(|tc| tc.covered.len())
        .sum();
    let _ = skipped_total; // used in sub-expressions above; suppress unused warning
    let pct = if total_methods == 0 {
        100.0_f32
    } else {
        covered_methods as f32 / total_methods as f32 * 100.0
    };

    let mut out = String::new();
    let _ = writeln!(
        out,
        "# `{}` → `{}` method checklist",
        report.target_crate, report.shadow_crate
    );
    let _ = writeln!(out);
    let missing_type_count = report
        .rows
        .iter()
        .filter(|r| {
            r.status == ShadowStatus::Missing
                && matches!(
                    r.item_kind,
                    ItemKind::Struct | ItemKind::Enum | ItemKind::TypeAlias
                )
                && !type_skip.contains_key(r.item_path.as_str())
        })
        .count();
    // Count traits that have at least one shadow type still missing the impl.
    let trait_gap_count = report
        .trait_coverage
        .iter()
        .filter(|tc| {
            !tc.missing_on_shadow.is_empty() && !type_skip.contains_key(tc.trait_path.as_str())
        })
        .count();
    let fn_const_gap_count = report
        .rows
        .iter()
        .filter(|r| {
            r.status == ShadowStatus::Missing
                && matches!(
                    r.item_kind,
                    ItemKind::Function | ItemKind::Constant | ItemKind::Macro
                )
                && !type_skip.contains_key(r.item_path.as_str())
        })
        .count();
    let missing_note = if missing_type_count > 0 {
        format!(" · {missing_type_count} types need shadows")
    } else {
        String::new()
    };
    let trait_gap_note = if trait_gap_count > 0 {
        format!(" · {trait_gap_count} trait gaps")
    } else {
        String::new()
    };
    let fn_const_gap_note = if fn_const_gap_count > 0 {
        format!(" · {fn_const_gap_count} fn/const gaps")
    } else {
        String::new()
    };
    let _ = writeln!(
        out,
        "_Generated by elicit_doc · {covered_methods}/{total_methods} methods covered \
         ({pct:.1}%) · {} types tracked{missing_note}{trait_gap_note}{fn_const_gap_note}_",
        report.method_coverage.len() + report.missing_type_methods.len()
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Methods are matched by name only (signatures are type-mapped in the shadow crate). \
         The shadow crate is a drop-in replacement: every upstream method name must appear \
         in the corresponding shadow type, generated via `reflect_methods!`."
    );
    let _ = writeln!(out);

    // ── Section 1: Types with no shadow at all ───────────────────────────────
    {
        let missing_rows: Vec<&crate::shadow::ShadowRow> = report
            .rows
            .iter()
            .filter(|r| {
                r.status == ShadowStatus::Missing
                    && matches!(
                        r.item_kind,
                        ItemKind::Struct | ItemKind::Enum | ItemKind::TypeAlias
                    )
            })
            .collect();

        if !missing_rows.is_empty() {
            let actionable: Vec<&&crate::shadow::ShadowRow> = missing_rows
                .iter()
                .filter(|r| !type_skip.contains_key(r.item_path.as_str()))
                .collect();
            let intentionally_skipped: Vec<(&crate::shadow::ShadowRow, &str)> = missing_rows
                .iter()
                .filter_map(|r| {
                    type_skip
                        .get(r.item_path.as_str())
                        .map(|reason| (*r, reason.as_str()))
                })
                .collect();

            let _ = writeln!(out, "## Types to shadow");
            let _ = writeln!(out);
            if actionable.is_empty() {
                let _ = writeln!(
                    out,
                    "_All missing concrete types have documented exceptions in the patch set._"
                );
                let _ = writeln!(out);
            } else {
                // Build a lookup from upstream_type → method list for missing types.
                let method_lookup: std::collections::HashMap<
                    &str,
                    &crate::shadow::TypeMethodCoverage,
                > = report
                    .missing_type_methods
                    .iter()
                    .map(|tc| (tc.upstream_type.as_str(), tc))
                    .collect();

                for row in &actionable {
                    let kind = format!("{:?}", row.item_kind);
                    if let Some(tc) = method_lookup.get(row.item_path.as_str()) {
                        let n = tc.missing.len();
                        let _ =
                            writeln!(out, "- [ ] `{}` — {} — {} methods", row.item_path, kind, n);
                        for m in &tc.missing {
                            let _ = writeln!(out, "  - [ ] `{m}`");
                        }
                    } else {
                        let _ = writeln!(out, "- [ ] `{}` — {}", row.item_path, kind);
                    }
                }
                let _ = writeln!(out);
            }
            if !intentionally_skipped.is_empty() {
                let _ = writeln!(out, "### Exceptions");
                let _ = writeln!(out);
                for (row, reason) in &intentionally_skipped {
                    let _ = writeln!(out, "- `{}` — {}", row.item_path, reason);
                }
                let _ = writeln!(out);
            }
        }
    }

    // ── Section: Traits to implement ─────────────────────────────────────────
    // Use trait_coverage for actionable items (per-type lists) and fall back to
    // raw Missing trait rows for traits with no type-level coverage data.
    {
        let trait_rows: Vec<&crate::shadow::ShadowRow> = report
            .rows
            .iter()
            .filter(|r| r.status == ShadowStatus::Missing && r.item_kind == ItemKind::Trait)
            .collect();

        // Partition into: traits with coverage detail (from trait_coverage), and
        // traits without any coverage data (blanket/marker traits with no relevant shadow types).
        let coverage_by_path: std::collections::HashMap<&str, &crate::shadow::TraitImplCoverage> =
            report
                .trait_coverage
                .iter()
                .map(|tc| (tc.trait_path.as_str(), tc))
                .collect();

        let actionable_with_types: Vec<(
            &crate::shadow::ShadowRow,
            &crate::shadow::TraitImplCoverage,
        )> = trait_rows
            .iter()
            .filter(|r| !type_skip.contains_key(r.item_path.as_str()))
            .filter_map(|r| {
                coverage_by_path
                    .get(r.item_path.as_str())
                    .filter(|tc| !tc.missing_on_shadow.is_empty())
                    .map(|tc| (*r, *tc))
            })
            .collect();

        // Traits that are still genuinely missing: no relevant shadow types found,
        // OR relevant types exist but none have been identified as missing/covered yet.
        // Excludes traits already in actionable_with_types (missing_on_shadow non-empty)
        // and traits that are fully covered (covered_on_shadow non-empty, nothing missing).
        let actionable_no_types: Vec<&&crate::shadow::ShadowRow> = trait_rows
            .iter()
            .filter(|r| !type_skip.contains_key(r.item_path.as_str()))
            .filter(|r| match coverage_by_path.get(r.item_path.as_str()) {
                None => true,
                Some(tc) if !tc.missing_on_shadow.is_empty() => false,
                Some(tc) if !tc.covered_on_shadow.is_empty() => false,
                Some(_) => true,
            })
            .collect();

        let intentionally_skipped: Vec<(&crate::shadow::ShadowRow, &str)> = trait_rows
            .iter()
            .filter_map(|r| {
                type_skip
                    .get(r.item_path.as_str())
                    .map(|reason| (*r, reason.as_str()))
            })
            .collect();

        if !actionable_with_types.is_empty()
            || !actionable_no_types.is_empty()
            || !intentionally_skipped.is_empty()
        {
            let _ = writeln!(out, "## Traits to implement");
            let _ = writeln!(out);
            let _ = writeln!(
                out,
                "Shadow types must implement these upstream traits \
                 to serve as drop-in replacements in generic bounds. \
                 Do not create a shadow trait — implement the upstream trait directly."
            );
            let _ = writeln!(out);

            // Traits with known affected shadow types — most actionable.
            for (row, tc) in &actionable_with_types {
                let _ = writeln!(out, "### `{}`", row.item_path);
                let _ = writeln!(out);
                let _ = writeln!(out, "Missing on:");
                for name in &tc.missing_on_shadow {
                    let _ = writeln!(out, "- [ ] `{name}`");
                }
                if !tc.covered_on_shadow.is_empty() {
                    let _ = writeln!(out);
                    let _ = writeln!(out, "Already implemented on:");
                    for name in &tc.covered_on_shadow {
                        let _ = writeln!(out, "- [x] `{name}`");
                    }
                }
                let _ = writeln!(out);
            }

            // Traits with no relevant shadow types (blanket/marker traits).
            if !actionable_no_types.is_empty() {
                for row in &actionable_no_types {
                    let _ = writeln!(out, "- [ ] `{}`", row.item_path);
                }
                let _ = writeln!(out);
            }

            if !intentionally_skipped.is_empty() {
                let _ = writeln!(out, "### Exceptions");
                let _ = writeln!(out);
                for (row, reason) in &intentionally_skipped {
                    let _ = writeln!(out, "- `{}` — {}", row.item_path, reason);
                }
                let _ = writeln!(out);
            }
        }
    }

    // ── Section: Free functions, constants, and macros ────────────────────────
    {
        let other_rows: Vec<&crate::shadow::ShadowRow> = report
            .rows
            .iter()
            .filter(|r| {
                r.status == ShadowStatus::Missing
                    && matches!(
                        r.item_kind,
                        ItemKind::Function | ItemKind::Constant | ItemKind::Macro
                    )
            })
            .collect();

        if !other_rows.is_empty() {
            let actionable: Vec<&&crate::shadow::ShadowRow> = other_rows
                .iter()
                .filter(|r| !type_skip.contains_key(r.item_path.as_str()))
                .collect();
            let intentionally_skipped: Vec<(&crate::shadow::ShadowRow, &str)> = other_rows
                .iter()
                .filter_map(|r| {
                    type_skip
                        .get(r.item_path.as_str())
                        .map(|reason| (*r, reason.as_str()))
                })
                .collect();

            if !actionable.is_empty() || !intentionally_skipped.is_empty() {
                let _ = writeln!(out, "## Free functions, constants, and macros to expose");
                let _ = writeln!(out);
                let _ = writeln!(out, "These upstream items have no shadow equivalent.");
                let _ = writeln!(out);
                for row in &actionable {
                    let kind = row.item_kind.to_string().to_lowercase();
                    let _ = writeln!(out, "- [ ] `{}` — {kind}", row.item_path);
                }
                if !actionable.is_empty() {
                    let _ = writeln!(out);
                }
                if !intentionally_skipped.is_empty() {
                    let _ = writeln!(out, "### Exceptions");
                    let _ = writeln!(out);
                    for (row, reason) in &intentionally_skipped {
                        let _ = writeln!(out, "- `{}` — {}", row.item_path, reason);
                    }
                    let _ = writeln!(out);
                }
            }
        }
    }

    // For each type, partition missing into (actionable, skipped).
    type TypeEntry<'a> = (
        &'a TypeMethodCoverage,
        Vec<&'a str>,
        Vec<&'a str>,
        Option<&'a str>,
    );
    let type_data: Vec<TypeEntry<'_>> = report
        .method_coverage
        .iter()
        .map(|tc| {
            let skip_entry = method_skip.get(&tc.upstream_type);
            let actionable: Vec<&str> = tc
                .missing
                .iter()
                .filter(|m| skip_entry.map(|e| !e.methods.contains(*m)).unwrap_or(true))
                .map(String::as_str)
                .collect();
            let skipped: Vec<&str> = tc
                .missing
                .iter()
                .filter(|m| skip_entry.map(|e| e.methods.contains(*m)).unwrap_or(false))
                .map(String::as_str)
                .collect();
            let reason = skip_entry.map(|e| e.reason.as_str());
            (tc, actionable, skipped, reason)
        })
        .collect();

    // Split into types-with-gaps and fully-covered types (skipped don't count as gaps).
    let mut with_gaps: Vec<&TypeEntry<'_>> = type_data
        .iter()
        .filter(|(_, act, _, _)| !act.is_empty())
        .collect();
    with_gaps.sort_by_key(|(tc, _, _, _)| tc.upstream_type.as_str());

    let mut complete: Vec<&TypeEntry<'_>> = type_data
        .iter()
        .filter(|(_, act, _, _)| act.is_empty())
        .collect();
    complete.sort_by_key(|(tc, _, _, _)| tc.upstream_type.as_str());

    if !with_gaps.is_empty() {
        let _ = writeln!(out, "## Methods to add");
        let _ = writeln!(out);
        for (tc, actionable, skipped, reason) in &with_gaps {
            let n_covered = tc.covered.len();
            let n_actionable = actionable.len();
            let n_skipped = skipped.len();
            let n_total = n_covered + n_actionable;
            let _ = writeln!(
                out,
                "### `{}` ↔ `{}` ({n_covered}/{n_total})",
                tc.upstream_type, tc.shadow_type
            );
            let _ = writeln!(out);
            for name in actionable.iter() {
                let _ = writeln!(out, "- [ ] `{name}`");
            }
            for name in &tc.covered {
                let _ = writeln!(out, "- [x] `{name}`");
            }
            if n_skipped > 0 {
                let _ = writeln!(out);
                let reason_str = reason.unwrap_or("exception documented in patch set");
                let _ = writeln!(out, "_Skipped ({reason_str}):_");
                for name in skipped.iter() {
                    let _ = writeln!(out, "- `{name}`");
                }
            }
            if !tc.extra.is_empty() {
                let _ = writeln!(out);
                let _ = writeln!(out, "_Extra methods in shadow (not in upstream):_");
                for name in &tc.extra {
                    let _ = writeln!(out, "- `{name}`");
                }
            }
            let _ = writeln!(out);
        }
    }

    if !complete.is_empty() {
        let _ = writeln!(out, "## Complete types");
        let _ = writeln!(out);
        for (tc, _, _, _) in &complete {
            let n = tc.covered.len();
            let _ = writeln!(
                out,
                "- [x] `{}` ↔ `{}` ({n}/{n} methods)",
                tc.upstream_type, tc.shadow_type
            );
        }
        let _ = writeln!(out);
    }

    std::fs::write(path, &out).map_err(|e| ElicitDocError::io(e.to_string()))?;
    tracing::info!(path = %path.display(), "wrote shadow checklist");
    Ok(())
}

/// Write an [`AmenableCoverageReport`] to a CSV file at `path`, one row
/// per std type.
#[instrument(skip(report, path), fields(path = %path.display()))]
pub fn write_amenable_coverage_csv(
    report: &AmenableCoverageReport,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let mut wtr = csv::Writer::from_path(path).map_err(|e| ElicitDocError::csv(e.to_string()))?;

    wtr.write_record([
        "type_path",
        "type_kind",
        "stability",
        "has_provenance",
        "kani",
        "creusot",
        "verus",
    ])
    .map_err(|e| ElicitDocError::csv(e.to_string()))?;

    for entry in &report.entries {
        let stability = match &entry.stability {
            Stability::Stable => "stable".to_string(),
            Stability::Unstable { feature_name } => format!("unstable({feature_name})"),
        };
        wtr.write_record([
            entry.type_path.as_str(),
            &entry.type_kind.to_string(),
            stability.as_str(),
            trait_avail(entry.has_provenance),
            trait_avail(entry.kani),
            trait_avail(entry.creusot),
            trait_avail(entry.verus),
        ])
        .map_err(|e| ElicitDocError::csv(e.to_string()))?;
    }

    wtr.flush().map_err(|e| ElicitDocError::io(e.to_string()))?;
    tracing::info!(
        path = %path.display(),
        rows = report.entries.len(),
        covered = report.covered_count(),
        "wrote amenable coverage CSV"
    );
    Ok(())
}

/// Write [`AmenableGapEntry`] rows as an actionable markdown checklist —
/// one `- [ ]` line per concrete next step (add a `RustStdType` impl, or
/// add a proof for one named verifier), grouped by gap kind so the
/// cheapest wins (missing proofs on already-`Provenance`-covered types)
/// are easy to separate from types that haven't been started at all.
///
/// `exceptions` reuses the same intentional-gap patch mechanism the
/// elicitation checklists use (see [`crate::skip_list`] — the type/loader
/// names there are shared infrastructure, unchanged): entries keyed by
/// type path have been reviewed and a considered disposition reached (not
/// merely left unconsidered), so they're pulled out of the actionable
/// sections and listed separately in an "Exceptions" section with the
/// reason recorded, excluded from the actionable count.
#[instrument(skip(gaps, exceptions, path), fields(path = %path.display()))]
pub fn write_amenable_gaps_checklist_md(
    gaps: &[AmenableGapEntry],
    exceptions: Option<&SkipMap>,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let empty_exceptions = SkipMap::new();
    let exceptions = exceptions.unwrap_or(&empty_exceptions);
    let is_exception = |g: &&AmenableGapEntry| exceptions.contains_key(&g.type_path);

    let missing_provenance: Vec<&AmenableGapEntry> = gaps
        .iter()
        .filter(|g| matches!(g.kind, AmenableGapKind::MissingProvenance) && !is_exception(g))
        .collect();
    let missing_proof: Vec<&AmenableGapEntry> = gaps
        .iter()
        .filter(|g| matches!(g.kind, AmenableGapKind::MissingProof { .. }) && !is_exception(g))
        .collect();
    let blocked_nightly: Vec<&AmenableGapEntry> = gaps
        .iter()
        .filter(|g| matches!(g.kind, AmenableGapKind::BlockedNightly { .. }) && !is_exception(g))
        .collect();
    let mut exception_entries: Vec<&AmenableGapEntry> = gaps.iter().filter(is_exception).collect();
    exception_entries.sort_by(|a, b| a.type_path.cmp(&b.type_path));
    let actionable_count = missing_provenance.len() + missing_proof.len();

    let mut out = String::new();
    let _ = writeln!(out, "# amenable std-lib coverage gaps");
    let _ = writeln!(out);
    let _ = writeln!(out, "{actionable_count} actionable item(s).");
    if !blocked_nightly.is_empty() {
        let _ = writeln!(
            out,
            "{} additional type(s) blocked on nightly-only features (not actionable on a stable toolchain).",
            blocked_nightly.len()
        );
    }
    if !exception_entries.is_empty() {
        let _ = writeln!(
            out,
            "{} additional type(s) reviewed and recorded as exceptions (see below).",
            exception_entries.len()
        );
    }
    let _ = writeln!(out);

    if !missing_provenance.is_empty() {
        let _ = writeln!(
            out,
            "## Missing Provenance ({} type(s))",
            missing_provenance.len()
        );
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "No `impl RustStdType for X` at all — nothing else can be checked until this exists."
        );
        let _ = writeln!(out);
        for gap in &missing_provenance {
            let _ = writeln!(
                out,
                "- [ ] `{}` ({}): add `impl RustStdType`",
                gap.type_path, gap.type_kind
            );
        }
        let _ = writeln!(out);
    }

    if !missing_proof.is_empty() {
        let _ = writeln!(out, "## Missing proofs ({} item(s))", missing_proof.len());
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "`Provenance` is already covered for these — only a verifier-specific proof is missing."
        );
        let _ = writeln!(out);
        for gap in &missing_proof {
            let AmenableGapKind::MissingProof { verifier } = gap.kind else {
                continue;
            };
            let _ = writeln!(
                out,
                "- [ ] `{}` ({}): add a {verifier} proof",
                gap.type_path, gap.type_kind
            );
        }
        let _ = writeln!(out);
    }

    if !blocked_nightly.is_empty() {
        let _ = writeln!(
            out,
            "## Blocked on nightly ({} type(s))",
            blocked_nightly.len()
        );
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "Not actionable: gated behind an unstable feature not nameable from a stable toolchain. Not counted in the actionable total above."
        );
        let _ = writeln!(out);
        for gap in &blocked_nightly {
            let AmenableGapKind::BlockedNightly { ref feature_name } = gap.kind else {
                continue;
            };
            let _ = writeln!(
                out,
                "- `{}` ({}): blocked on unstable feature `{feature_name}`",
                gap.type_path, gap.type_kind
            );
        }
        let _ = writeln!(out);
    }

    if !exception_entries.is_empty() {
        let _ = writeln!(out, "## Exceptions ({} type(s))", exception_entries.len());
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "Reviewed and recorded with a reason in the patch set — not counted in the actionable total above."
        );
        let _ = writeln!(out);
        for gap in &exception_entries {
            let reason = exceptions
                .get(&gap.type_path)
                .map(String::as_str)
                .unwrap_or("exception documented in patch set");
            let _ = writeln!(
                out,
                "- `{}` ({}): {} — {reason}",
                gap.type_path, gap.type_kind, gap.kind
            );
        }
        let _ = writeln!(out);
    }

    std::fs::write(path, &out).map_err(|e| ElicitDocError::io(e.to_string()))?;
    tracing::info!(
        path = %path.display(),
        gaps = gaps.len(),
        exceptions = exception_entries.len(),
        "wrote amenable gaps checklist"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::TraitPrereqs;
    use crate::impl_coverage::{ImplCoverageEntry, ImplStatus, TestStatus};
    use crate::inventory::ItemKind;
    use crate::shadow::{ShadowRow, ShadowStatus};

    #[test]
    fn impl_csv_rows_include_actionable_gap_columns() {
        let report = ImplCoverageReport {
            source_crate: "reqwest".to_string(),
            source_version: "1.0.0".to_string(),
            entries: vec![ImplCoverageEntry {
                type_path: "reqwest::async_impl::client::Client".to_string(),
                type_kind: ItemKind::Struct,
                is_generic: false,
                lifetime_params: Vec::new(),
                type_params: Vec::new(),
                elicit_impl: ImplStatus::Missing,
                proof_test: TestStatus::Missing,
                composition_test: TestStatus::Missing,
                prereqs: TraitPrereqs {
                    serialize: false,
                    deserialize: false,
                    json_schema: false,
                    elicitation_trait: true,
                    elicit_introspect: true,
                    elicit_spec: false,
                    elicit_prompt_tree: false,
                    to_code_literal: false,
                },
                notes: String::new(),
            }],
            complete_count: 0,
            missing_impl_count: 1,
            missing_test_count: 1,
            flagged_concrete_count: 0,
        };
        let path =
            std::env::temp_dir().join(format!("elicit_doc-report-{}-impl.csv", std::process::id()));
        let write_result = write_impl_coverage_csv(&report, None, None, &path);
        assert!(write_result.is_ok(), "impl csv: {write_result:?}");
        let csv_result = std::fs::read_to_string(&path);
        assert!(csv_result.is_ok(), "read impl csv: {csv_result:?}");
        let csv = csv_result.unwrap_or_default();
        std::fs::remove_file(&path).ok();

        assert!(csv.contains("row_kind"));
        assert!(csv.contains("primary_gap_kind"));
        assert!(csv.contains("action"));
        assert!(csv.contains("MissingOurTraits"));
        assert!(csv.contains("direct_missing_our_traits"));
        assert!(csv.contains("coverage_provider"));
        assert!(csv.contains(
            "Add support traits to `reqwest::async_impl::client::Client`: ElicitSpec, ElicitPromptTree, ToCodeLiteral"
        ));
    }

    #[test]
    fn shadow_csv_rows_include_actionable_gap_columns() {
        let report = ShadowReport {
            target_crate: "reqwest".to_string(),
            target_version: "1.0.0".to_string(),
            shadow_crate: "elicit_reqwest".to_string(),
            shadow_version: "1.0.0".to_string(),
            rows: vec![
                ShadowRow {
                    item_path: "reqwest::async_impl::client::ClientBuilder".to_string(),
                    item_kind: ItemKind::Struct,
                    status: ShadowStatus::Missing,
                    shadow_item: String::new(),
                    drift_confidence: String::new(),
                    shadow_elicit_impl: String::new(),
                    shadow_can_be_direct: String::new(),
                    shadow_missing_external_traits: String::new(),
                    shadow_missing_our_traits: String::new(),
                    notes: String::new(),
                },
                ShadowRow {
                    item_path: "reqwest::async_impl::client::Client".to_string(),
                    item_kind: ItemKind::Struct,
                    status: ShadowStatus::Covered,
                    shadow_item: "elicit_reqwest::Client".to_string(),
                    drift_confidence: String::new(),
                    shadow_elicit_impl: ImplStatus::Missing.to_string(),
                    shadow_can_be_direct: "true".to_string(),
                    shadow_missing_external_traits: String::new(),
                    shadow_missing_our_traits: "ElicitSpec".to_string(),
                    notes: String::new(),
                },
            ],
            covered_count: 1,
            missing_count: 1,
            extra_count: 0,
            drifted_count: 0,
            coverage_pct: 50.0,
            verification_gap_count: 1,
            method_coverage: Vec::new(),
            missing_type_methods: Vec::new(),
            trait_coverage: Vec::new(),
        };
        let path = std::env::temp_dir().join(format!(
            "elicit_doc-report-{}-shadow.csv",
            std::process::id()
        ));
        let write_result = write_shadow_csv(&report, &path);
        assert!(write_result.is_ok(), "shadow csv: {write_result:?}");
        let csv_result = std::fs::read_to_string(&path);
        assert!(csv_result.is_ok(), "read shadow csv: {csv_result:?}");
        let csv = csv_result.unwrap_or_default();
        std::fs::remove_file(&path).ok();

        assert!(csv.contains("coverage_kind"));
        assert!(csv.contains("verification_gap"));
        assert!(
            csv.contains("Add a shadow for upstream `reqwest::async_impl::client::ClientBuilder`")
        );
        assert!(csv.contains("Finish `elicit_reqwest::Client` by adding our traits"));
    }
}
