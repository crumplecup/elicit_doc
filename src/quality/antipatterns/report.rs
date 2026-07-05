//! Markdown and CSV writers for antipattern quality reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::quality::antipatterns::{
    AntipatternFinding, AntipatternScanReport, WorkspaceAntipatternsSummary,
};

/// Write the full antipattern inventory CSV.
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_antipatterns_csv(
    reports: &[AntipatternScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer =
        csv::Writer::from_path(path)?;
    writer
        .write_record(["crate", "rule_id", "context", "file", "line", "snippet"])?;

    for report in reports {
        for finding in &report.findings {
            writer
                .write_record([
                    &finding.crate_name,
                    &finding.rule_id.to_string(),
                    &finding.context,
                    &finding.file.display().to_string(),
                    &finding.line.to_string(),
                    &finding.snippet,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote antipatterns CSV");
    Ok(())
}

/// Write the antipattern markdown checklist.
#[instrument(skip(reports, path), fields(path = %path.display(), finding_count = reports.iter().map(|r| r.findings.len()).sum::<usize>()))]
pub fn write_antipatterns_checklist(
    reports: &[AntipatternScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let total: usize = reports.iter().map(|report| report.findings.len()).sum();
    let mut out = String::new();
    writeln!(out, "# Antipatterns checklist").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "**Open items:** {total}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Probe-based inventory of known antipatterns in crate `src/` trees. \
         Resolution strategies are out of scope for this checklist.\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    for report in reports {
        if report.findings.is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        write_finding_sections(&mut out, &report.findings)?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote antipatterns checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_finding_sections(out: &mut String, findings: &[AntipatternFinding]) -> ElicitDocResult<()> {
    let mut by_rule: BTreeMap<String, Vec<&AntipatternFinding>> = BTreeMap::new();
    for finding in findings {
        by_rule
            .entry(finding.rule_id.to_string())
            .or_default()
            .push(finding);
    }

    for (rule_id, entries) in by_rule {
        writeln!(out, "### {rule_id}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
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

/// Write workspace antipattern summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_antipatterns_quality_summary(
    summary: &WorkspaceAntipatternsSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Antipatterns summary").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Workspace totals: **{}** sites — box_dyn_error **{}**.\n",
        summary.total, summary.box_dyn_error
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(out, "| Crate | Total | Box dyn error |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "| --- | ---: | ---: |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} |",
            row.crate_name, row.total, row.box_dyn_error
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** |",
        summary.total, summary.box_dyn_error
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote antipatterns quality summary");
    Ok(())
}
