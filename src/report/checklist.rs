//! Markdown checklist report writers.

use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::gaps::{ImplRowKind, assess_impl_entry};
use crate::impl_coverage::{ImplCoverageEntry, ImplCoverageReport};
use crate::shadow::ShadowReport;
use crate::skip_list::{MethodSkipMap, SkipMap};
use crate::trenchcoat::{WrapperCoverage, WrapperCoverageMap, lookup_wrapper_coverage};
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

#[instrument(skip(entry, assessment))]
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
#[instrument(skip(entry))]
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
#[instrument(skip(entry))]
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

#[instrument(skip(out, heading, description, entries))]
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
        std::fs::create_dir_all(parent)?;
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

    std::fs::write(path, &out)?;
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
        std::fs::create_dir_all(parent)?;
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

    std::fs::write(path, &out)?;
    tracing::info!(path = %path.display(), "wrote shadow checklist");
    Ok(())
}
