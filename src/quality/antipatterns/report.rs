//! Markdown and CSV writers for antipattern quality reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::antipatterns::{
    AntipatternFinding, AntipatternScanReportWithExceptions, DocumentedAntipatternFinding,
    WorkspaceAntipatternsSummary,
};

/// Write the open antipattern inventory CSV.
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_antipatterns_csv(
    reports: &[AntipatternScanReportWithExceptions],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(["crate", "rule_id", "context", "file", "line", "snippet"])?;

    for report in reports {
        for finding in report.open_findings() {
            write_finding_row(&mut writer, finding)?;
        }
    }

    writer.flush()?;
    tracing::info!(path = %path.display(), "wrote antipatterns CSV");
    Ok(())
}

#[instrument(skip(writer, finding))]
fn write_finding_row(
    writer: &mut csv::Writer<std::fs::File>,
    finding: &AntipatternFinding,
) -> ElicitDocResult<()> {
    writer.write_record([
        &finding.crate_name,
        &finding.rule_id.to_string(),
        &finding.context,
        &finding.file.display().to_string(),
        &finding.line.to_string(),
        &finding.snippet,
    ])?;
    Ok(())
}

/// Write the antipattern markdown checklist.
#[instrument(skip(reports, path), fields(path = %path.display()))]
pub fn write_antipatterns_checklist(
    reports: &[AntipatternScanReportWithExceptions],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let open_total: usize = reports
        .iter()
        .map(|report| report.open_findings().len())
        .sum();
    let documented_total: usize = reports
        .iter()
        .map(|report| report.documented_findings().len())
        .sum();

    let mut out = String::new();
    writeln!(out, "# Antipatterns checklist")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "**Open items:** {open_total}\n")?;
    if documented_total > 0 {
        writeln!(out, "**Documented exceptions:** {documented_total}\n")?;
    }
    writeln!(
        out,
        "Probe-based inventory of known antipatterns in crate `src/` trees. \
         Struct and enum variant fields should own their data instead of storing `&'static` \
         references in the ADT payload. Underscore-prefixed function parameters often indicate \
         trait impls that ignore required inputs. Document accepted exceptions in \
         `~/.elicit_doc/{{project}}/quality/patches/antipatterns/{{crate}}.json`.\n"
    )?;

    for report in reports {
        if report.open_findings().is_empty() && report.documented_findings().is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name())?;
        if !report.open_findings().is_empty() {
            write_finding_sections(&mut out, report.open_findings())?;
        }
        if !report.documented_findings().is_empty() {
            write_documented_sections(&mut out, report.documented_findings())?;
        }
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote antipatterns checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_finding_sections(
    out: &mut String,
    findings: &[AntipatternFinding],
) -> ElicitDocResult<()> {
    let mut by_rule: BTreeMap<String, Vec<&AntipatternFinding>> = BTreeMap::new();
    for finding in findings {
        by_rule
            .entry(finding.rule_id.to_string())
            .or_default()
            .push(finding);
    }

    for (rule_id, entries) in by_rule {
        writeln!(out, "### {rule_id}\n")?;
        for entry in entries {
            let file = entry.file.display();
            writeln!(
                out,
                "- [ ] `{}` — `{file}:{}` — `{}`",
                entry.context, entry.line, entry.snippet
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_documented_sections(
    out: &mut String,
    findings: &[DocumentedAntipatternFinding],
) -> ElicitDocResult<()> {
    writeln!(out, "### Documented exceptions\n")?;
    for entry in findings {
        let finding = entry.finding();
        let file = finding.file.display();
        writeln!(
            out,
            "- [x] `{}` — `{file}:{}` — `{}` — _{}_",
            finding.context, finding.line, finding.snippet, entry.reason()
        )?;
    }
    writeln!(out)?;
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
    writeln!(out, "# Antipatterns summary")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "---\n")?;
    writeln!(
        out,
        "Workspace totals: **{}** sites — box_dyn_error **{}**, unused_underscore_arg **{}**, \
         struct_static_ref **{}**.\n",
        summary.total,
        summary.box_dyn_error,
        summary.unused_underscore_arg,
        summary.struct_static_ref
    )?;

    writeln!(
        out,
        "| Crate | Total | Box dyn error | Unused underscore arg | Struct static ref |"
    )?;
    writeln!(out, "| --- | ---: | ---: | ---: | ---: |")?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} |",
            row.crate_name,
            row.total,
            row.box_dyn_error,
            row.unused_underscore_arg,
            row.struct_static_ref
        )?;
    }
    writeln!(out)?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** | **{}** | **{}** |",
        summary.total,
        summary.box_dyn_error,
        summary.unused_underscore_arg,
        summary.struct_static_ref
    )?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote antipatterns quality summary");
    Ok(())
}
