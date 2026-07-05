//! Markdown and CSV writers for foreign-error handling attenuation.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::quality::error_attenuator::{
    ForeignErrorAttenuationReport, ForeignErrorHandlingClass, WorkspaceForeignErrorAttenuationSummary,
};

/// Write the attenuation inventory CSV (good vs bad + resolution per site).
#[instrument(skip(reports, path))]
pub fn write_foreign_error_attenuation_csv(
    reports: &[ForeignErrorAttenuationReport],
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
            "handling_class",
            "resolution_id",
            "foreign_error_type",
            "inference_rule_id",
            "confidence",
            "context",
            "file",
            "line",
            "site_kind",
            "source_snippet",
            "site_snippet",
            "resolution",
            "good_pattern",
            "bad_pattern",
        ])?;

    for report in reports {
        for finding in &report.findings {
            writer
                .write_record([
                    &finding.crate_name,
                    &finding.handling_class.to_string(),
                    &finding.resolution_id.to_string(),
                    &finding.foreign_error_type,
                    &finding.inference_rule_id,
                    &finding.confidence.to_string(),
                    &finding.context,
                    &finding.file.display().to_string(),
                    &finding.line.to_string(),
                    &finding.kind.to_string(),
                    &finding.source_snippet,
                    &finding.site_snippet,
                    &finding.resolution,
                    &finding.good_pattern,
                    &finding.bad_pattern,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote foreign-error-attenuation CSV");
    Ok(())
}

/// Write migration checklist with good/bad code and baked-in resolution.
#[instrument(skip(reports, path))]
pub fn write_foreign_error_attenuation_checklist(
    reports: &[ForeignErrorAttenuationReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Foreign error handling attenuation\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Positive probe (`error-chain-preserved.*`) vs negative probe \
         (`foreign-error-types.*` chain breaks). Each row pairs **bad code** at the site with \
         **good code** and a baked-in **resolution** strategy.\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    for report in reports {
        writeln!(out, "## `{}`\n", report.crate_name).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        write_class_section(
            &mut out,
            report,
            ForeignErrorHandlingClass::ChainPreserved,
            true,
        )?;
        write_class_section(
            &mut out,
            report,
            ForeignErrorHandlingClass::ChainBreak,
            false,
        )?;
        write_class_section(
            &mut out,
            report,
            ForeignErrorHandlingClass::PendingInfrastructure,
            false,
        )?;
        write_class_section(
            &mut out,
            report,
            ForeignErrorHandlingClass::Neutral,
            false,
        )?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote foreign-error-attenuation checklist");
    Ok(())
}

#[instrument(skip(out, report))]
fn write_class_section(
    out: &mut String,
    report: &ForeignErrorAttenuationReport,
    class: ForeignErrorHandlingClass,
    checked: bool,
) -> ElicitDocResult<()> {
    let rows: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.handling_class == class)
        .collect();
    if rows.is_empty() {
        return Ok(());
    }

    let title = match class {
        ForeignErrorHandlingClass::ChainPreserved => "Chain preserved (good code)",
        ForeignErrorHandlingClass::ChainBreak => "Chain break (bad code → migrate)",
        ForeignErrorHandlingClass::PendingInfrastructure => {
            "Pending infrastructure (good code after `From` wiring)"
        }
        ForeignErrorHandlingClass::Neutral => "Neutral (manual review)",
    };
    writeln!(out, "### {title}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    let mut by_type: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for row in rows {
        by_type.entry(row.foreign_error_type.as_str()).or_default().push(row);
    }

    for (foreign_type, type_rows) in by_type {
        writeln!(out, "#### `{foreign_type}`\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        for row in type_rows {
            let mark = if checked { 'x' } else { ' ' };
            writeln!(
                out,
                "- [{mark}] `{context}` — `{file}:{line}` — `{resolution_id}`",
                context = row.context,
                file = row.file.display(),
                line = row.line,
                resolution_id = row.resolution_id,
            ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
            if !row.bad_pattern.is_empty() {
                writeln!(out, "  - bad: `{}`", row.bad_pattern).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
            }
            if !row.good_pattern.is_empty() {
                writeln!(out, "  - good: `{}`", row.good_pattern).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
            }
            writeln!(out, "  - resolution: {}", row.resolution).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
        writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }

    Ok(())
}

/// Write workspace attenuation metrics summary.
#[instrument(skip(summary, path))]
pub fn write_foreign_error_attenuation_summary(
    summary: &WorkspaceForeignErrorAttenuationSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Foreign error handling attenuation summary\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    let rate = summary
        .preservation_rate
        .map(|r| format!("{:.1}%", r * 100.0))
        .unwrap_or_else(|| "n/a".to_string());
    writeln!(
        out,
        "Typed foreign sites: **{}** — preserved **{}**, chain breaks **{}**, pending infra **{}**, \
         neutral **{}**.\n",
        summary.typed_sites,
        summary.chain_preserved,
        summary.chain_breaks,
        summary.pending_infrastructure,
        summary.neutral,
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "**Preservation rate** (preserved / (preserved + chain breaks)): **{rate}**. \
         **Migration backlog** (chain breaks + pending infra): **{}**.\n",
        summary.migration_backlog,
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(out, "## Resolution strategies\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for (resolution_id, count) in &summary.resolutions {
        writeln!(out, "- `{resolution_id}`: {count}").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(out, "## By foreign error type\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| Foreign error type | Preserved | Chain breaks | Pending infra | Total | Preservation rate | Primary resolution |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| --- | ---: | ---: | ---: | ---: | ---: | --- |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.types {
        let rate = row
            .preservation_rate
            .map(|r| format!("{:.0}%", r * 100.0))
            .unwrap_or_else(|| "n/a".to_string());
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} | `{}` |",
            row.foreign_error_type,
            row.chain_preserved,
            row.chain_breaks,
            row.pending_infrastructure,
            row.total,
            rate,
            row.primary_resolution_id,
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote foreign-error-attenuation summary");
    Ok(())
}
