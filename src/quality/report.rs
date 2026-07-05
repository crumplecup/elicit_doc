//! Markdown and CSV writers for tracing instrument quality reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::quality::{FunctionRecord, GapReport, ScanReport, WorkspaceTracingSummary};

/// Write the full tracing instrument inventory CSV.
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_tracing_instrument_csv(reports: &[ScanReport], path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer =
        csv::Writer::from_path(path)?;
    writer
        .write_record([
            "crate",
            "qualified_name",
            "kind",
            "visibility",
            "file",
            "line",
            "instrumented",
        ])?;

    for report in reports {
        for record in &report.records {
            let instrumented = if record.instrumented { "yes" } else { "no" };
            writer
                .write_record([
                    &record.crate_name,
                    &record.qualified_name,
                    &record.kind.to_string(),
                    &record.visibility.to_string(),
                    &record.file.display().to_string(),
                    &record.line.to_string(),
                    instrumented,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote tracing instrument CSV");
    Ok(())
}

/// Write the gap-only markdown checklist.
#[instrument(skip(gap_reports, path), fields(path = %path.display(), gap_count = gap_reports.iter().map(|g| g.gaps.len()).sum::<usize>()))]
pub fn write_tracing_instrument_checklist(
    gap_reports: &[GapReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let total_gaps: usize = gap_reports.iter().map(|report| report.gaps.len()).sum();
    let mut out = String::new();
    writeln!(out, "# Tracing instrument checklist").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "**Open gaps:** {total_gaps}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Add `#[instrument]` (or `#[tracing::instrument]`) to each item below.\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    for gap_report in gap_reports {
        if gap_report.gaps.is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", gap_report.crate_name).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        write_gap_sections(&mut out, &gap_report.gaps)?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote tracing instrument checklist");
    Ok(())
}

#[instrument(skip(out, gaps))]
fn write_gap_sections(out: &mut String, gaps: &[FunctionRecord]) -> ElicitDocResult<()> {
    let mut by_module: BTreeMap<String, Vec<&FunctionRecord>> = BTreeMap::new();
    for gap in gaps {
        let module = module_key(&gap.qualified_name);
        by_module.entry(module).or_default().push(gap);
    }

    for (module, entries) in by_module {
        if module.is_empty() {
            writeln!(out, "### crate root\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        } else {
            writeln!(out, "### `{module}`\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
        for entry in entries {
            let file = entry.file.display();
            writeln!(
                out,
                "- [ ] `{}` — `{file}:{}` ({})",
                entry.qualified_name, entry.line, entry.visibility
            ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
        writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    Ok(())
}

#[instrument]
fn module_key(qualified_name: &str) -> String {
    match qualified_name.rsplit_once("::") {
        Some((module, _)) => module.to_string(),
        None => String::new(),
    }
}

/// Write workspace tracing summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_tracing_quality_summary(
    summary: &WorkspaceTracingSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Tracing instrument summary").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Workspace totals: **{}** functions, **{}** instrumented, **{}** gaps ({:.1}% coverage).\n",
        summary.total, summary.instrumented, summary.gaps, summary.coverage_pct
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(
        out,
        "| Crate | Functions | Instrumented | Gaps | Coverage |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "| --- | ---: | ---: | ---: | ---: |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {:.1}% |",
            row.crate_name, row.total, row.instrumented, row.gaps, row.coverage_pct
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** | **{}** | **{:.1}%** |",
        summary.total, summary.instrumented, summary.gaps, summary.coverage_pct
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote tracing quality summary");
    Ok(())
}
