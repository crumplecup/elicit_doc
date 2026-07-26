//! CSV and checklist writers for framework std trait coverage.

use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::framework_std::{
    FrameworkGapEntry, FrameworkTraitReport, FrameworkTraitStatus,
};
use crate::skip_list::SkipMap;

/// Write framework trait coverage CSV.
#[instrument(skip(report, path), fields(path = %path.display()))]
pub fn write_framework_coverage_csv(report: &FrameworkTraitReport, path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "type_path",
        "type_kind",
        "is_generic",
        "trait_status",
        "skip_reason",
    ])?;
    let mut rows: Vec<_> = report.entries.iter().collect();
    rows.sort_by(|left, right| left.type_path.cmp(&right.type_path));
    for entry in rows {
        writer.write_record([
            &entry.type_path,
            &entry.type_kind.to_string(),
            &entry.is_generic.to_string(),
            &entry.trait_status.to_string(),
            &entry.skip_reason.clone().unwrap_or_default(),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

/// Write actionable checklist markdown for missing trait impls.
#[instrument(skip(report, skip_map, path), fields(path = %path.display()))]
pub fn write_framework_checklist_md(
    report: &FrameworkTraitReport,
    skip_map: &SkipMap,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let missing: Vec<_> = report
        .entries
        .iter()
        .filter(|entry| entry.trait_status == FrameworkTraitStatus::Missing)
        .collect();
    let skipped: Vec<_> = report
        .entries
        .iter()
        .filter(|entry| entry.trait_status == FrameworkTraitStatus::Skipped)
        .collect();

    let accountable = report.entries.len().saturating_sub(report.skipped_count);
    let mut out = String::new();
    writeln!(
        out,
        "# {} `{}` coverage checklist\n",
        report.source_crate, report.trait_name
    )?;
    writeln!(
        out,
        "**Impl crate:** `{}`  \n**Scope:** {}  \n**Accountable types:** {}  \n**Complete:** {} ({:.1}%)  \n**Missing:** {}  \n**Skipped (patched):** {}\n",
        report.impl_crate,
        if report.include_nightly {
            "stable + nightly std types"
        } else {
            "stable std types only (pass `--include-nightly` for unstable items)"
        },
        accountable,
        report.complete_count,
        report.coverage_pct(),
        report.missing_count,
        report.skipped_count,
    )?;

    writeln!(out, "## Missing `{}` impl ({})", report.trait_name, missing.len())?;
    if missing.is_empty() {
        writeln!(out, "\n_All accountable types have `{}` impls._\n", report.trait_name)?;
    } else {
        writeln!(out)?;
        for entry in missing {
            writeln!(
                out,
                "- [ ] `{}` ({}) — add in `{}`",
                entry.type_path, entry.type_kind, report.impl_crate
            )?;
        }
        writeln!(out)?;
    }

    writeln!(out, "## Documented exceptions ({})", skipped.len())?;
    if skipped.is_empty() {
        writeln!(
            out,
            "\n_No patch entries. Add `{}/patches/{}.json` to document intentional exclusions._\n",
            "~/.elicit_doc/{{project}}",
            report.source_crate
        )?;
    } else {
        writeln!(out)?;
        for entry in skipped {
            let reason = entry
                .skip_reason
                .as_deref()
                .or_else(|| skip_map.get(&entry.type_path).map(String::as_str))
                .unwrap_or("documented in patch set");
            writeln!(out, "- `{}` — {}", entry.type_path, reason)?;
        }
        writeln!(out)?;
    }

    std::fs::write(path, out)?;
    Ok(())
}

/// Write consolidated framework gap CSV.
#[instrument(skip(gaps, path), fields(path = %path.display()))]
pub fn write_framework_gaps_csv(gaps: &[FrameworkGapEntry], path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "source_crate",
        "type_path",
        "type_kind",
        "trait_name",
        "impl_crate",
        "action",
    ])?;
    for gap in gaps {
        writer.write_record([
            &gap.source_crate,
            &gap.type_path,
            &gap.type_kind.to_string(),
            &gap.trait_name,
            &gap.impl_crate,
            &gap.action,
        ])?;
    }
    writer.flush()?;
    Ok(())
}

/// Write a short executive summary for framework std coverage.
#[instrument(skip(report, path), fields(path = %path.display()))]
pub fn write_framework_summary_md(report: &FrameworkTraitReport, path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let accountable = report.entries.len().saturating_sub(report.skipped_count);
    let body = format!(
        "# Framework trait coverage summary\n\n\
        **Profile:** std type list vs `{trait}` in `{impl_crate}`  \n\
         **Scope:** {scope}  \n\
         **Source inventory:** `{source}` (std + core + alloc)  \n\
         **Total types:** {total}  \n\
         **Accountable:** {accountable}  \n\
         **Complete:** {complete} ({pct:.1}%)  \n\
         **Missing:** {missing}  \n\
         **Skipped:** {skipped}\n\n\
         Open `std.checklist.md` for the actionable gap list.\n",
        trait = report.trait_name,
        impl_crate = report.impl_crate,
        scope = if report.include_nightly {
            "stable + nightly std types"
        } else {
            "stable std types only"
        },
        source = report.source_crate,
        total = report.entries.len(),
        accountable = accountable,
        complete = report.complete_count,
        pct = report.coverage_pct(),
        missing = report.missing_count,
        skipped = report.skipped_count,
    );
    std::fs::write(path, body)?;
    Ok(())
}
