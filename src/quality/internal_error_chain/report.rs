//! Markdown and CSV writers for internal error-chain reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::internal_error_chain::{
    InternalErrorChainScanReport, InternalErrorComplianceFinding, InternalErrorTypeNode,
    WorkspaceInternalErrorChainSummary,
};

/// Write the internal error type graph CSV.
#[instrument(skip(reports, path), fields(path = %path.display()))]
pub fn write_internal_error_type_graph_csv(
    reports: &[InternalErrorChainScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "crate",
        "type_path",
        "node_class",
        "probe_id",
        "source_target",
        "reaches_foreign",
        "chain_depth",
        "file",
        "line",
        "snippet",
    ])?;

    for report in reports {
        for node in &report.type_graph.nodes {
            writer.write_record([
                &node.crate_name,
                &node.type_path,
                &node.node_class.to_string(),
                &node.probe_id.to_string(),
                &node.source_target.clone().unwrap_or_default(),
                &node.reaches_foreign.to_string(),
                &node.chain_depth.to_string(),
                &node.file.display().to_string(),
                &node.line.to_string(),
                &node.snippet,
            ])?;
        }
    }

    writer.flush()?;
    tracing::info!(path = %path.display(), "wrote internal error type graph CSV");
    Ok(())
}

/// Write the internal error compliance CSV.
#[instrument(skip(reports, path), fields(path = %path.display()))]
pub fn write_internal_error_compliance_csv(
    reports: &[InternalErrorChainScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "crate",
        "rule_id",
        "foreign_error_type",
        "internal_constructor",
        "context",
        "file",
        "line",
        "snippet",
    ])?;

    for report in reports {
        for finding in &report.compliance.findings {
            writer.write_record([
                &finding.crate_name,
                &finding.rule_id.to_string(),
                &finding.foreign_error_type.clone().unwrap_or_default(),
                &finding.internal_constructor.clone().unwrap_or_default(),
                &finding.context,
                &finding.file.display().to_string(),
                &finding.line.to_string(),
                &finding.snippet,
            ])?;
        }
    }

    writer.flush()?;
    tracing::info!(path = %path.display(), "wrote internal error compliance CSV");
    Ok(())
}

/// Write the internal error-chain checklist (type graph + compliance violations).
#[instrument(skip(reports, path), fields(path = %path.display()))]
pub fn write_internal_error_chain_checklist(
    reports: &[InternalErrorChainScanReport],
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let type_nodes: usize = reports.iter().map(|r| r.type_graph.nodes.len()).sum();
    let compliance: usize = reports.iter().map(|r| r.compliance.findings.len()).sum();

    let mut out = String::new();
    writeln!(out, "# Internal error chain checklist")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(
        out,
        "**Type graph nodes:** {type_nodes} — **Compliance violations:** {compliance}\n"
    )?;
    writeln!(
        out,
        "Static inventory of crate error types (internal leaves vs links vs foreign bridges) \
         and call sites that stringify or discard typed foreign errors.\n"
    )?;

    for report in reports {
        if report.type_graph.nodes.is_empty() && report.compliance.findings.is_empty() {
            continue;
        }
        writeln!(out, "## `{}`\n", report.crate_name)?;
        if !report.type_graph.nodes.is_empty() {
            writeln!(out, "### Type graph\n")?;
            write_type_graph_section(&mut out, &report.type_graph.nodes)?;
        }
        if !report.compliance.findings.is_empty() {
            writeln!(out, "### Compliance violations\n")?;
            write_compliance_section(&mut out, &report.compliance.findings)?;
        }
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote internal error-chain checklist");
    Ok(())
}

#[instrument(skip(out, nodes))]
fn write_type_graph_section(out: &mut String, nodes: &[InternalErrorTypeNode]) -> ElicitDocResult<()> {
    let mut by_class: BTreeMap<String, Vec<&InternalErrorTypeNode>> = BTreeMap::new();
    for node in nodes {
        by_class
            .entry(node.node_class.to_string())
            .or_default()
            .push(node);
    }
    for (class, entries) in by_class {
        writeln!(out, "#### {class}\n")?;
        for entry in entries {
            let target = entry.source_target.as_deref().unwrap_or("—");
            writeln!(
                out,
                "- [x] `{}` → `{target}` (depth {}, foreign={}) — `{}:{}`",
                entry.type_path,
                entry.chain_depth,
                entry.reaches_foreign,
                entry.file.display(),
                entry.line
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}

#[instrument(skip(out, findings))]
fn write_compliance_section(
    out: &mut String,
    findings: &[InternalErrorComplianceFinding],
) -> ElicitDocResult<()> {
    let mut by_rule: BTreeMap<String, Vec<&InternalErrorComplianceFinding>> = BTreeMap::new();
    for finding in findings {
        by_rule
            .entry(finding.rule_id.to_string())
            .or_default()
            .push(finding);
    }
    for (rule_id, entries) in by_rule {
        writeln!(out, "#### {rule_id}\n")?;
        for entry in entries {
            let foreign = entry.foreign_error_type.as_deref().unwrap_or("—");
            let constructor = entry.internal_constructor.as_deref().unwrap_or("—");
            writeln!(
                out,
                "- [ ] `{}` — `{}:{}` — foreign `{foreign}` — constructor `{constructor}` — `{}`",
                entry.context,
                entry.file.display(),
                entry.line,
                entry.snippet
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}

/// Write workspace internal error-chain summary markdown.
#[instrument(skip(summary, path), fields(path = %path.display()))]
pub fn write_internal_error_chain_summary(
    summary: &WorkspaceInternalErrorChainSummary,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Internal error chain summary")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "---\n")?;
    writeln!(
        out,
        "Workspace totals: **{}** type nodes — **{}** internal leaves, **{}** internal links, \
         **{}** foreign bridges — **{}** compliance violations (**{}** stringify, **{}** discard).\n",
        summary.type_nodes,
        summary.internal_leaves,
        summary.internal_links,
        summary.foreign_bridges,
        summary.compliance_findings,
        summary.stringify_violations,
        summary.discard_violations
    )?;

    writeln!(
        out,
        "| Crate | Nodes | Leaves | Links | Bridges | Violations | Stringify | Discard |"
    )?;
    writeln!(out, "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for row in &summary.crates {
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} | {} | {} |",
            row.crate_name,
            row.type_nodes,
            row.internal_leaves,
            row.internal_links,
            row.foreign_bridges,
            row.compliance_findings,
            row.stringify_violations,
            row.discard_violations
        )?;
    }
    writeln!(out)?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote internal error-chain summary");
    Ok(())
}
