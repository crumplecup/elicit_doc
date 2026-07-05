//! Markdown and CSV writers for error-chain preservation reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::quality::error_chain::{
    ErrorChainFinding, ErrorChainScanReport, WorkspaceErrorChainSummary,
};

/// Write the error-chain preservation inventory CSV.
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_error_chain_csv(
    reports: &[ErrorChainScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer =
        csv::Writer::from_path(path)?;
    writer
        .write_record([
            "crate",
            "rule_id",
            "foreign_error_type",
            "context",
            "file",
            "line",
            "snippet",
        ])?;

    for report in reports {
        for finding in &report.findings {
            writer
                .write_record([
                    &finding.crate_name,
                    &finding.rule_id.to_string(),
                    &finding.foreign_error_type.clone().unwrap_or_default(),
                    &finding.context,
                    &finding.file.display().to_string(),
                    &finding.line.to_string(),
                    &finding.snippet,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote error-chain CSV");
    Ok(())
}

/// Write the error-chain preservation checklist (positive patterns).
#[instrument(skip(reports, path), fields(path = %path.display()))]
pub fn write_error_chain_checklist(
    reports: &[ErrorChainScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let total: usize = reports.iter().map(|report| report.findings.len()).sum();
    let propagation: usize = reports
        .iter()
        .map(|report| report.preserved_propagation_count())
        .sum();

    let mut out = String::new();
    writeln!(out, "# Error chain preserved checklist").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "**Items:** {total} (**{propagation}** propagation sites via `?`)\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Foreign errors wrapped in a `source`-bearing type, carried by an umbrella \
         `ErrorKind` payload, and propagated with `?` (directly or after chain-preserving \
         `map_err`). These are **reference patterns** for error-chain preservation. \
         Contrast with `foreign-error-types.checklist.md` (chain breaks).\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    for report in reports {
        if report.findings.is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        write_finding_sections(&mut out, &report.findings)?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote error-chain checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_finding_sections(out: &mut String, findings: &[ErrorChainFinding]) -> ElicitDocResult<()> {
    let mut by_rule: BTreeMap<String, Vec<&ErrorChainFinding>> = BTreeMap::new();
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
            let foreign = entry
                .foreign_error_type
                .as_deref()
                .unwrap_or("—");
            writeln!(
                out,
                "- [x] `{}` — `{file}:{}` — foreign `{foreign}` — `{}`",
                entry.context, entry.line, entry.snippet
            ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
        writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    Ok(())
}

/// Write workspace error-chain summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_error_chain_summary(
    summary: &WorkspaceErrorChainSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Error chain preserved summary").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Workspace totals: **{}** preserved patterns — **{}** propagation sites, \
         **{}** infrastructure (wrapper / kind / `From` bridge).\n",
        summary.total, summary.preserved_propagation, summary.infrastructure
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(out, "| Crate | Total | Propagation | Infrastructure |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "| --- | ---: | ---: | ---: |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} |",
            row.crate_name, row.total, row.preserved_propagation, row.infrastructure
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** | **{}** |",
        summary.total, summary.preserved_propagation, summary.infrastructure
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote error-chain summary");
    Ok(())
}
