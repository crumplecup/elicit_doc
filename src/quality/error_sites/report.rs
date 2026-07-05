//! Markdown and CSV writers for error-site intermediate inventory.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::quality::error_sites::{
    ErrorOriginClass, ErrorSiteFinding, ErrorSitePartitionReport, ErrorSiteScanReport,
    ForeignErrorTypeFinding, ForeignErrorTypeReport, PartitionedErrorSiteFinding,
    WorkspaceErrorSitePartitionSummary, WorkspaceErrorSitesSummary, WorkspaceForeignErrorTypeSummary,
};

/// Write the full error-site inventory CSV (intermediate artifact).
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_error_sites_csv(
    reports: &[ErrorSiteScanReport],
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
            "site_kind",
            "context",
            "file",
            "line",
            "source_snippet",
            "site_snippet",
        ])?;

    for report in reports {
        for finding in &report.findings {
            writer
                .write_record([
                    &finding.crate_name,
                    &finding.kind.to_string(),
                    &finding.context,
                    &finding.file.display().to_string(),
                    &finding.line.to_string(),
                    &finding.source_snippet,
                    &finding.site_snippet,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote error-sites CSV");
    Ok(())
}

/// Write the error-site markdown checklist (intermediate artifact).
#[instrument(skip(reports, path), fields(path = %path.display(), finding_count = reports.iter().map(|r| r.findings.len()).sum::<usize>()))]
pub fn write_error_sites_checklist(
    reports: &[ErrorSiteScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let total: usize = reports.iter().map(|report| report.findings.len()).sum();
    let mut out = String::new();
    writeln!(out, "# Error sites checklist (intermediate)").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "**Sites:** {total}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Inventory of control-flow sites where a `Result` error is propagated, converted, \
         returned, or constructed. This is an **intermediate** artifact: a follow-up pass \
         partitions rows into **internal** (`ElicitDocError` / crate-local) vs **other** \
         (std, third-party, unresolved). Resolution strategies are out of scope.\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    for report in reports {
        if report.findings.is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        write_finding_sections(&mut out, &report.findings)?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote error-sites checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_finding_sections(out: &mut String, findings: &[ErrorSiteFinding]) -> ElicitDocResult<()> {
    let mut by_kind: BTreeMap<String, Vec<&ErrorSiteFinding>> = BTreeMap::new();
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
                "- [ ] `{}` — `{file}:{}` — source `{source}` — `{site}`",
                entry.context,
                entry.line,
                source = entry.source_snippet,
                site = entry.site_snippet
            ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
        writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    Ok(())
}

/// Write workspace error-site summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_error_sites_quality_summary(
    summary: &WorkspaceErrorSitesSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Error sites summary (intermediate)").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Workspace totals: **{}** sites — `?` **{}**, map_err **{}**, return Err **{}**, \
         if let Err **{}**, match Err **{}**, ok_or **{}**.\n",
        summary.total,
        summary.question_mark,
        summary.map_err,
        summary.return_err,
        summary.if_let_err,
        summary.match_err,
        summary.ok_or
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(
        out,
        "| Crate | Total | `?` | map_err | return Err | if let Err | match Err | ok_or |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} | {} | {} |",
            row.crate_name,
            row.total,
            row.question_mark,
            row.map_err,
            row.return_err,
            row.if_let_err,
            row.match_err,
            row.ok_or
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** |",
        summary.total,
        summary.question_mark,
        summary.map_err,
        summary.return_err,
        summary.if_let_err,
        summary.match_err,
        summary.ok_or
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote error-sites quality summary");
    Ok(())
}

/// Write the partitioned error-site inventory CSV (Phase 2).
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_error_sites_partitioned_csv(
    reports: &[ErrorSitePartitionReport],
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
            "site_kind",
            "origin_class",
            "origin_detail",
            "rationale",
            "context",
            "file",
            "line",
            "source_snippet",
            "site_snippet",
        ])?;

    for report in reports {
        for finding in &report.findings {
            writer
                .write_record([
                    &finding.crate_name,
                    &finding.kind.to_string(),
                    &finding.origin_class.to_string(),
                    &finding.origin_detail,
                    &finding.rationale,
                    &finding.context,
                    &finding.file.display().to_string(),
                    &finding.line.to_string(),
                    &finding.source_snippet,
                    &finding.site_snippet,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote error-sites partitioned CSV");
    Ok(())
}

/// Write the foreign-error candidate checklist (`other` + `edge` rows).
#[instrument(skip(reports, path), fields(path = %path.display()))]
pub fn write_foreign_errors_checklist(
    reports: &[ErrorSitePartitionReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let foreign: Vec<&PartitionedErrorSiteFinding> = reports
        .iter()
        .flat_map(|report| report.findings.iter())
        .filter(|finding| {
            matches!(
                finding.origin_class,
                ErrorOriginClass::Other | ErrorOriginClass::Edge
            )
        })
        .collect();

    let mut out = String::new();
    writeln!(out, "# Foreign error candidates checklist").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "**Open items:** {}\n", foreign.len()).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Derived from Phase 2 partition of error sites. Rows classified **other** \
         (std / third-party before conversion) or **edge** (unresolved callee) form \
         the pool for foreign-error typing. Resolution strategies are out of scope.\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    let mut by_crate: BTreeMap<&str, Vec<&PartitionedErrorSiteFinding>> = BTreeMap::new();
    for finding in foreign {
        by_crate
            .entry(finding.crate_name.as_str())
            .or_default()
            .push(finding);
    }

    for (crate_name, findings) in by_crate {
        writeln!(out, "## `{crate_name}`\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        write_partitioned_sections(&mut out, findings)?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote foreign-errors checklist");
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_partitioned_sections(
    out: &mut String,
    findings: Vec<&PartitionedErrorSiteFinding>,
) -> ElicitDocResult<()> {
    let mut by_class: BTreeMap<String, Vec<&PartitionedErrorSiteFinding>> = BTreeMap::new();
    for finding in findings {
        by_class
            .entry(finding.origin_class.to_string())
            .or_default()
            .push(finding);
    }

    for (class, entries) in by_class {
        writeln!(out, "### {class}\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        let mut by_detail: BTreeMap<&str, Vec<&PartitionedErrorSiteFinding>> = BTreeMap::new();
        for entry in entries {
            by_detail
                .entry(entry.origin_detail.as_str())
                .or_default()
                .push(entry);
        }
        for (detail, detail_entries) in by_detail {
            writeln!(out, "#### `{detail}`\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
            for entry in detail_entries {
                let file = entry.file.display();
                writeln!(
                    out,
                    "- [ ] `{}` — `{file}:{}` — `{}` — source `{source}`",
                    entry.context,
                    entry.line,
                    entry.kind,
                    source = entry.source_snippet
                ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
            }
            writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
    }
    Ok(())
}

/// Write workspace partition summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_error_sites_partition_summary(
    summary: &WorkspaceErrorSitePartitionSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Error sites partition summary").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Workspace totals: **{}** sites — internal **{}**, other **{}**, edge **{}**, \
         foreign pool **{}** (other + edge).\n",
        summary.total,
        summary.internal,
        summary.other,
        summary.edge,
        summary.foreign_pool
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(
        out,
        "| Crate | Total | Internal | Other | Edge | Foreign pool |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "| --- | ---: | ---: | ---: | ---: | ---: |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} |",
            row.crate_name,
            row.total,
            row.internal,
            row.other,
            row.edge,
            row.foreign_pool
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** | **{}** | **{}** | **{}** |",
        summary.total,
        summary.internal,
        summary.other,
        summary.edge,
        summary.foreign_pool
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote error-sites partition summary");
    Ok(())
}

/// Write inferred foreign error type inventory CSV.
#[instrument(skip(reports, path), fields(path = %path.display(), crate_count = reports.len()))]
pub fn write_foreign_error_types_csv(
    reports: &[ForeignErrorTypeReport],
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
            "foreign_error_type",
            "rule_id",
            "confidence",
            "chain_break",
            "site_kind",
            "context",
            "file",
            "line",
            "source_snippet",
            "site_snippet",
        ])?;

    for report in reports {
        for finding in &report.findings {
            writer
                .write_record([
                    &finding.crate_name,
                    &finding.foreign_error_type,
                    &finding.rule_id,
                    &finding.confidence.to_string(),
                    &finding.chain_break.to_string(),
                    &finding.kind.to_string(),
                    &finding.context,
                    &finding.file.display().to_string(),
                    &finding.line.to_string(),
                    &finding.source_snippet,
                    &finding.site_snippet,
                ])?;
        }
    }

    writer
        .flush()?;
    tracing::info!(path = %path.display(), "wrote foreign-error-types CSV");
    Ok(())
}

/// Write chain-break checklist grouped by inferred foreign error type.
#[instrument(skip(reports, path), fields(path = %path.display()))]
pub fn write_foreign_error_types_checklist(
    reports: &[ForeignErrorTypeReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let chain_breaks: Vec<&ForeignErrorTypeFinding> = reports
        .iter()
        .flat_map(|report| report.findings.iter())
        .filter(|finding| finding.chain_break)
        .collect();

    let mut out = String::new();
    writeln!(out, "# Foreign error types checklist (chain breaks)").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "**Chain breaks:** {}\n", chain_breaks.len()).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Sites where a std / third-party `Result` error is converted via `.map_err(…)` — \
         the point where error-chain preservation is lost. Grouped by inferred foreign type. \
         Full inferred inventory (including non-chain-break sites) is in \
         `foreign-error-types.csv`. Resolution strategies live in \
         `foreign-error-attenuation.*`.\n"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    let mut by_type: BTreeMap<&str, Vec<&ForeignErrorTypeFinding>> = BTreeMap::new();
    for finding in chain_breaks {
        by_type
            .entry(finding.foreign_error_type.as_str())
            .or_default()
            .push(finding);
    }

    for (foreign_type, findings) in by_type {
        writeln!(out, "## `{foreign_type}`\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        for finding in findings {
            let file = finding.file.display();
            writeln!(
                out,
                "- [ ] `{}` — `{file}:{}` — `{}` — source `{source}` — rule `{rule}`",
                finding.context,
                finding.line,
                finding.kind,
                source = finding.source_snippet,
                rule = finding.rule_id
            ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
        }
        writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote foreign-error-types checklist");
    Ok(())
}

/// Write workspace foreign error type summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_foreign_error_types_summary(
    summary: &WorkspaceForeignErrorTypeSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Foreign error types summary").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "---\n").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "Inferred foreign exposure: **{}** sites, **{}** chain breaks (`.map_err` conversion).\n",
        summary.inferred_sites, summary.chain_breaks
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    writeln!(
        out,
        "| Foreign error type | Chain breaks | Total inferred |"
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(out, "| --- | ---: | ---: |").map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    for row in &summary.types {
        writeln!(
            out,
            "| `{}` | {} | {} |",
            row.foreign_error_type, row.chain_breaks, row.total
        ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    }
    writeln!(out).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;
    writeln!(
        out,
        "| **Total** | **{}** | **{}** |",
        summary.chain_breaks, summary.inferred_sites
    ).map_err(|e| ElicitDocError::io_detail(e.to_string()))?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote foreign-error-types summary");
    Ok(())
}
