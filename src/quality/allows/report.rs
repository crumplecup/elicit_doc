//! Markdown and CSV writers for allow-attribute quality reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::allows::{AllowFinding, AllowScanReport, WorkspaceAllowsSummary};

/// Write the full allow-attribute inventory CSV.
#[instrument(fields(path = %path.display()))]
pub fn write_allows_csv(reports: &[AllowScanReport], path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(["crate", "rule_id", "context", "file", "line", "snippet"])?;

    for report in reports {
        for finding in report.findings() {
            writer.write_record([
                finding.crate_name(),
                &finding.rule_id().to_string(),
                finding.context(),
                &finding.file().display().to_string(),
                &finding.line().to_string(),
                finding.snippet(),
            ])?;
        }
    }

    writer.flush()?;
    tracing::info!(path = %path.display(), "wrote allows CSV");
    Ok(())
}

/// Write the allow-attribute markdown checklist.
#[instrument(fields(path = %path.display()))]
pub fn write_allows_checklist(reports: &[AllowScanReport], path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let total: usize = reports.iter().map(|report| report.findings().len()).sum();
    let mut out = String::new();
    writeln!(out, "# Allow attributes checklist")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "**Open items:** {total}\n")?;
    writeln!(
        out,
        "Inventory of `#[allow(...)]` and `#![allow(...)]` attributes in crate \
         `src/` and `tests/` trees. Project policy: fix root causes instead of \
         suppressing rustc or clippy warnings.\n"
    )?;

    for report in reports {
        if report.findings().is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name())?;
        write_finding_sections(&mut out, report.findings())?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote allows checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_finding_sections(out: &mut String, findings: &[AllowFinding]) -> ElicitDocResult<()> {
    let mut by_rule: BTreeMap<String, Vec<&AllowFinding>> = BTreeMap::new();
    for finding in findings {
        by_rule
            .entry(finding.rule_id().to_string())
            .or_default()
            .push(finding);
    }

    for (rule_id, entries) in by_rule {
        writeln!(out, "### {rule_id}\n")?;
        for entry in entries {
            let file = entry.file().display();
            writeln!(
                out,
                "- [ ] `{}` — `{file}:{}` — `{}`",
                entry.context(),
                entry.line(),
                entry.snippet()
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}

/// Write workspace allow-attribute summary markdown.
#[instrument(fields(path = %path.display()))]
pub fn write_allows_quality_summary(
    summary: &WorkspaceAllowsSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Allow attributes summary")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "---\n")?;
    writeln!(
        out,
        "Workspace totals: **{}** sites — allow attributes **{}**.\n",
        summary.total(),
        summary.attr()
    )?;

    writeln!(out, "| Crate | Total | Allow attributes |")?;
    writeln!(out, "| --- | ---: | ---: |")?;
    for row in summary.crates() {
        writeln!(
            out,
            "| `{}` | {} | {} |",
            row.crate_name(),
            row.total(),
            row.attr()
        )?;
    }
    writeln!(out)?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** |",
        summary.total(),
        summary.attr()
    )?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote allows quality summary");
    Ok(())
}
