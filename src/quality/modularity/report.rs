//! Markdown and CSV writers for modularity quality reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::modularity::{
    ModularityFinding, ModularityKind, ModularityScanReport, WorkspaceModularitySummary,
};

/// Write the full modularity inventory CSV (includes sub-checklist items).
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_modularity_csv(
    reports: &[ModularityScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "crate",
        "kind",
        "context",
        "file",
        "line",
        "lines",
        "checklist",
    ])?;

    for report in reports {
        for finding in report.inventory_findings() {
            writer.write_record([
                &finding.crate_name,
                &finding.kind.to_string(),
                &finding.context,
                &finding.file.display().to_string(),
                &finding.line.to_string(),
                &finding.lines.to_string(),
                &finding.is_checklist_item(report.thresholds).to_string(),
            ])?;
        }
    }

    writer.flush()?;
    tracing::info!(path = %path.display(), "wrote modularity CSV");
    Ok(())
}

/// Write the modularity markdown checklist (checklist cutoff only).
#[instrument(skip(reports, path), fields(path = %path.display()))]
pub fn write_modularity_checklist(
    reports: &[ModularityScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let checklist_total: usize = reports
        .iter()
        .map(|report| report.checklist_findings().len())
        .sum();
    let inventory_total: usize = reports.iter().map(|report| report.findings.len()).sum();

    let thresholds = reports
        .first()
        .map(|report| report.thresholds)
        .unwrap_or_default();

    let mut out = String::new();
    writeln!(out, "# Modularity checklist")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "**Open items:** {checklist_total}\n")?;
    writeln!(
        out,
        "Large `src/` files and functions ranked by line count. The CSV inventory also \
         lists smaller units above the inventory floor (files >= {}, functions >= {}). \
         Checklist cutoffs: files >= {}, functions >= {}.\n",
        thresholds.file_inventory_min_lines,
        thresholds.function_inventory_min_lines,
        thresholds.file_checklist_min_lines,
        thresholds.function_checklist_min_lines,
    )?;

    for report in reports {
        let checklist = report.checklist_findings();
        if checklist.is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name)?;
        write_checklist_sections(&mut out, checklist)?;
    }

    if checklist_total == 0 {
        writeln!(
            out,
            "_No checklist items at the current cutoffs ({inventory_total} smaller units remain in \
             `modularity.csv`)._\n"
        )?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote modularity checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_checklist_sections(
    out: &mut String,
    findings: Vec<&ModularityFinding>,
) -> ElicitDocResult<()> {
    let mut by_kind: BTreeMap<String, Vec<&ModularityFinding>> = BTreeMap::new();
    for finding in findings {
        by_kind
            .entry(finding.kind.to_string())
            .or_default()
            .push(finding);
    }

    for (kind, entries) in by_kind {
        writeln!(out, "### {kind}\n")?;
        for entry in entries {
            let file = entry.file.display();
            match entry.kind {
                ModularityKind::File => {
                    writeln!(out, "- [ ] `{file}` — **{} lines**", entry.lines)?;
                }
                ModularityKind::Function => {
                    writeln!(
                        out,
                        "- [ ] `{}` — `{file}:{}` — **{} lines**",
                        entry.context, entry.line, entry.lines
                    )?;
                }
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

/// Write workspace modularity summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_modularity_quality_summary(
    summary: &WorkspaceModularitySummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Modularity summary")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "---\n")?;
    writeln!(
        out,
        "Workspace totals: **{}** inventory rows, **{}** checklist items — large files **{}**, \
         large functions **{}**.\n",
        summary.inventory_total,
        summary.checklist_total,
        summary.large_files,
        summary.large_functions,
    )?;

    writeln!(
        out,
        "| Crate | Inventory | Checklist | Large files | Large functions | Largest file | Largest fn |"
    )?;
    writeln!(out, "| --- | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} | {} |",
            row.crate_name,
            row.inventory_total,
            row.checklist_total,
            row.large_files,
            row.large_functions,
            row.largest_file_lines,
            row.largest_function_lines,
        )?;
    }
    writeln!(out)?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** | **{}** | **{}** | — | — |",
        summary.inventory_total,
        summary.checklist_total,
        summary.large_files,
        summary.large_functions,
    )?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote modularity quality summary");
    Ok(())
}
