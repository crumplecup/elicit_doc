//! Markdown and CSV writers for derive-pattern quality reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::quality::derives::{DeriveFinding, DeriveScanReport, WorkspaceDerivesSummary};

/// Write the full derive-pattern inventory CSV.
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_derives_csv(reports: &[DeriveScanReport], path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer =
        csv::Writer::from_path(path)?;
    writer
        .write_record([
            "crate",
            "rule_id",
            "struct_name",
            "method_name",
            "qualified_name",
            "recommendation",
            "file",
            "line",
            "evidence",
        ])?;

    for report in reports {
        for finding in &report.findings {
            writer
                .write_record([
                    &finding.crate_name,
                    &finding.rule_id.to_string(),
                    &finding.struct_name,
                    &finding.method_name.clone().unwrap_or_default(),
                    &finding.qualified_name,
                    &finding.recommendation,
                    &finding.file.display().to_string(),
                    &finding.line.to_string(),
                    &finding.evidence,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote derives CSV");
    Ok(())
}

/// Write the derive-pattern markdown checklist.
#[instrument(skip(reports, path), fields(path = %path.display(), finding_count = reports.iter().map(|r| r.findings.len()).sum::<usize>()))]
pub fn write_derives_checklist(reports: &[DeriveScanReport], path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let total: usize = reports.iter().map(|report| report.findings.len()).sum();
    let mut out = String::new();
    writeln!(out, "# Derive patterns checklist").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "**Open items:** {total}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Replace manual builders, getters, setters, simple `new()`, and public \
         struct fields with `derive_builder`, `derive_getters`, `derive_setters`, \
         or `derive_new`.\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    for report in reports {
        if report.findings.is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        write_finding_sections(&mut out, &report.findings)?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote derives checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_finding_sections(out: &mut String, findings: &[DeriveFinding]) -> ElicitDocResult<()> {
    let mut by_rule: BTreeMap<String, Vec<&DeriveFinding>> = BTreeMap::new();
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
            let method = entry
                .method_name
                .as_deref()
                .map(|name| format!(" `{name}`"))
                .unwrap_or_default();
            writeln!(
                out,
                "- [ ] `{}`{method} — `{file}:{}` — {}",
                entry.qualified_name, entry.line, entry.recommendation
            ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
            writeln!(out, "  - _{evidence}_", evidence = entry.evidence).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
        writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    Ok(())
}

/// Write workspace derive-pattern summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_derives_quality_summary(
    summary: &WorkspaceDerivesSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Derive patterns summary").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Workspace totals: **{}** findings — builder **{}**, getter **{}**, \
         setter **{}**, new **{}**, pub field **{}**.\n",
        summary.total,
        summary.builder,
        summary.getter,
        summary.setter,
        summary.new,
        summary.pub_field
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(
        out,
        "| Crate | Total | Builder | Getter | Setter | New | Pub field |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "| --- | ---: | ---: | ---: | ---: | ---: | ---: |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} | {} |",
            row.crate_name,
            row.total,
            row.builder,
            row.getter,
            row.setter,
            row.new,
            row.pub_field
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** |",
        summary.total,
        summary.builder,
        summary.getter,
        summary.setter,
        summary.new,
        summary.pub_field
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote derives quality summary");
    Ok(())
}
