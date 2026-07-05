//! Markdown and CSV writers for panic-source quality reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::quality::panics::{PanicFinding, PanicScanReport, WorkspacePanicsSummary};

/// Write the full panic-source inventory CSV.
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_panics_csv(reports: &[PanicScanReport], path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer =
        csv::Writer::from_path(path)?;
    writer
        .write_record(["crate", "kind", "context", "file", "line", "snippet"])?;

    for report in reports {
        for finding in &report.findings {
            writer
                .write_record([
                    &finding.crate_name,
                    &finding.kind.to_string(),
                    &finding.context,
                    &finding.file.display().to_string(),
                    &finding.line.to_string(),
                    &finding.snippet,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote panics CSV");
    Ok(())
}

/// Write the panic-source markdown checklist.
#[instrument(skip(reports, path), fields(path = %path.display(), finding_count = reports.iter().map(|r| r.findings.len()).sum::<usize>()))]
pub fn write_panics_checklist(reports: &[PanicScanReport], path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let total: usize = reports.iter().map(|report| report.findings.len()).sum();
    let mut out = String::new();
    writeln!(out, "# Panic sources checklist").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "**Open items:** {total}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Inventory of `panic!`, `unreachable!`, `.expect(…)`, and `compile_error!` \
         sites. Resolution strategies are out of scope for this checklist.\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    for report in reports {
        if report.findings.is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        write_finding_sections(&mut out, &report.findings)?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote panics checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_finding_sections(out: &mut String, findings: &[PanicFinding]) -> ElicitDocResult<()> {
    let mut by_kind: BTreeMap<String, Vec<&PanicFinding>> = BTreeMap::new();
    for finding in findings {
        by_kind
            .entry(finding.kind.to_string())
            .or_default()
            .push(finding);
    }

    for (kind, entries) in by_kind {
        writeln!(out, "### {kind}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        for entry in entries {
            let file = entry.file.display();
            writeln!(
                out,
                "- [ ] `{}` — `{file}:{}` — `{}`",
                entry.context, entry.line, entry.snippet
            ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
        writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    Ok(())
}

/// Write workspace panic-source summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_panics_quality_summary(
    summary: &WorkspacePanicsSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Panic sources summary").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Workspace totals: **{}** sites — panic **{}**, unreachable **{}**, \
         expect **{}**, compile_error **{}**.\n",
        summary.total,
        summary.panic,
        summary.unreachable,
        summary.expect,
        summary.compile_error
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(
        out,
        "| Crate | Total | Panic | Unreachable | Expect | Compile error |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "| --- | ---: | ---: | ---: | ---: | ---: |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} |",
            row.crate_name,
            row.total,
            row.panic,
            row.unreachable,
            row.expect,
            row.compile_error
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** | **{}** | **{}** | **{}** |",
        summary.total,
        summary.panic,
        summary.unreachable,
        summary.expect,
        summary.compile_error
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote panics quality summary");
    Ok(())
}
