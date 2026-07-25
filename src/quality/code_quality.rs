//! Unified code quality report aggregating all quality heuristics.

use std::fmt::Write as _;
use std::path::Path;

use derive_getters::Getters;
use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::{
    WorkspaceAllowsSummary, WorkspaceAntipatternsSummary, WorkspaceDerivesSummary,
    WorkspaceForeignErrorAttenuationSummary, WorkspaceInternalErrorChainSummary,
    WorkspaceModularitySummary, WorkspacePanicsSummary, WorkspaceTracingSummary,
};

/// Summaries produced by the error-handling scan pipeline.
#[derive(Debug, Clone, PartialEq, Getters, derive_new::new)]
#[getter(get = "pub")]
pub struct ErrorHandlingScanSummaries {
    attenuation: WorkspaceForeignErrorAttenuationSummary,
    internal: WorkspaceInternalErrorChainSummary,
}

/// Inputs for the workspace code quality report.
#[derive(Debug, Clone, PartialEq, Getters, derive_new::new)]
#[getter(get = "pub")]
pub struct CodeQualityReportInputs {
    error_handling: ErrorHandlingScanSummaries,
    antipatterns: WorkspaceAntipatternsSummary,
    panics: WorkspacePanicsSummary,
    derives: WorkspaceDerivesSummary,
    allows: WorkspaceAllowsSummary,
    instrument: WorkspaceTracingSummary,
    modularity: WorkspaceModularitySummary,
}

/// One resolution-priority area in the code quality report.
#[derive(Debug, Clone, PartialEq, Eq, Getters)]
#[getter(get = "pub")]
pub struct CodeQualityAreaSummary {
    priority: u8,
    title: String,
    open_items: usize,
    checklist: String,
    summary: String,
    detail: String,
}

/// Workspace code quality report in resolution order.
#[derive(Debug, Clone, PartialEq, Getters)]
#[getter(get = "pub")]
pub struct CodeQualityReport {
    areas: Vec<CodeQualityAreaSummary>,
    total_open_items: usize,
}

/// Build the unified report from per-scanner workspace summaries.
#[instrument(skip(inputs))]
pub fn build_code_quality_report(inputs: &CodeQualityReportInputs) -> CodeQualityReport {
    let error = inputs.error_handling();
    let attenuation = error.attenuation();
    let internal = error.internal();
    let migration_backlog = attenuation.migration_backlog;
    let compliance = internal.compliance_findings;
    let antipatterns = inputs.antipatterns().total;
    let error_open = migration_backlog + compliance + antipatterns;

    let mut error_detail = format!(
        "migration backlog **{migration_backlog}** (chain breaks **{}** + pending infra **{}**), \
         internal compliance **{compliance}**, antipatterns **{antipatterns}**",
        attenuation.chain_breaks,
        attenuation.pending_infrastructure,
    );
    if attenuation.neutral > 0 {
        let _ = write!(
            error_detail,
            ", manual review **{}**",
            attenuation.neutral
        );
    }

    let panic = inputs.panics();
    let panic_detail = format!(
        "panic **{}**, unreachable **{}**, expect **{}**, compile_error **{}**",
        panic.panic, panic.unreachable, panic.expect, panic.compile_error,
    );

    let derives = inputs.derives();
    let derive_detail = format!(
        "builder **{}**, getter **{}**, setter **{}**, new **{}**, pub_field **{}**",
        derives.builder, derives.getter, derives.setter, derives.new, derives.pub_field,
    );

    let allows = inputs.allows();
    let instrument = inputs.instrument();
    let modularity = inputs.modularity();

    let areas = vec![
        CodeQualityAreaSummary {
            priority: 1,
            title: "Error handling".to_string(),
            open_items: error_open,
            checklist: "foreign-error-attenuation.checklist.md".to_string(),
            summary: "foreign-error-attenuation-summary.md".to_string(),
            detail: error_detail,
        },
        CodeQualityAreaSummary {
            priority: 2,
            title: "Panicking APIs".to_string(),
            open_items: panic.total,
            checklist: "panics.checklist.md".to_string(),
            summary: "panics-summary.md".to_string(),
            detail: panic_detail,
        },
        CodeQualityAreaSummary {
            priority: 3,
            title: "Derive patterns".to_string(),
            open_items: derives.total,
            checklist: "derives.checklist.md".to_string(),
            summary: "derives-summary.md".to_string(),
            detail: derive_detail,
        },
        CodeQualityAreaSummary {
            priority: 4,
            title: "Allow attributes".to_string(),
            open_items: *allows.total(),
            checklist: "allows.checklist.md".to_string(),
            summary: "allows-summary.md".to_string(),
            detail: format!("allow attributes **{}**", allows.attr()),
        },
        CodeQualityAreaSummary {
            priority: 5,
            title: "Tracing instrumentation".to_string(),
            open_items: instrument.gaps,
            checklist: "tracing-instrument.checklist.md".to_string(),
            summary: "tracing-summary.md".to_string(),
            detail: format!(
                "**{}** / **{}** public functions instrumented ({:.1}% coverage)",
                instrument.instrumented, instrument.total, instrument.coverage_pct
            ),
        },
        CodeQualityAreaSummary {
            priority: 6,
            title: "Modularity".to_string(),
            open_items: modularity.checklist_total,
            checklist: "modularity.checklist.md".to_string(),
            summary: "modularity-summary.md".to_string(),
            detail: format!(
                "large files **{}**, large functions **{}** (checklist cutoffs; \
                 **{}** inventory rows tracked in CSV)",
                modularity.large_files, modularity.large_functions, modularity.inventory_total
            ),
        },
    ];

    let total_open_items = areas.iter().map(|area| *area.open_items()).sum();

    CodeQualityReport {
        areas,
        total_open_items,
    }
}

/// Write the workspace code quality report markdown.
#[instrument(fields(path = %path.display()))]
pub fn write_code_quality_report(report: &CodeQualityReport, path: &Path) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Code quality report")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "**Total open items:** {}\n", report.total_open_items())?;
    writeln!(
        out,
        "Resolve issues in the order below. Each area has a checklist (action items) \
         and a summary (workspace rollup). Error-handling detail also lives in \
         `internal-error-chain.checklist.md`, `foreign-error-types.checklist.md`, \
         and `antipatterns.checklist.md`.\n"
    )?;

    writeln!(out, "## Resolution order\n")?;
    writeln!(
        out,
        "| Priority | Area | Open items | Checklist | Summary |"
    )?;
    writeln!(out, "| ---: | --- | ---: | --- | --- |")?;
    for area in report.areas() {
        writeln!(
            out,
            "| {} | {} | {} | [`{}`]({}) | [`{}`]({}) |",
            area.priority(),
            area.title(),
            area.open_items(),
            area.checklist(),
            area.checklist(),
            area.summary(),
            area.summary(),
        )?;
    }
    writeln!(out)?;

    for area in report.areas() {
        writeln!(out, "## {}. {}\n", area.priority(), area.title())?;
        writeln!(out, "**Open items:** {}\n", area.open_items())?;
        writeln!(out, "_{}_\n", area.detail())?;
        writeln!(
            out,
            "- Checklist: [`{}`]({})\n- Summary: [`{}`]({})\n",
            area.checklist(),
            area.checklist(),
            area.summary(),
            area.summary(),
        )?;
    }

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote code quality report");
    Ok(())
}

/// Write the bird's-eye workspace rollup across all quality heuristics.
#[instrument(fields(path = %path.display()))]
pub fn write_quality_workspace_summary(
    report: &CodeQualityReport,
    path: &Path,
) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = String::new();
    writeln!(out, "# Quality workspace summary")?;
    writeln!(
        out,
        "\n_Generated: {}_\n",
        crate::summary::today_string_for_reports()
    )?;
    writeln!(out, "**Total open items:** {}\n", report.total_open_items())?;
    writeln!(
        out,
        "Bird's-eye view after running quality heuristics on the workspace. \
         Per-heuristic rollups live in `*-summary.md` files; resolution priority and \
         area notes are in [`quality-report.md`](quality-report.md).\n"
    )?;

    writeln!(out, "## Heuristics\n")?;
    writeln!(
        out,
        "| Priority | Heuristic | Open items | Checklist | Rollup | Notes |"
    )?;
    writeln!(out, "| ---: | --- | ---: | --- | --- | --- |")?;
    for area in report.areas() {
        writeln!(
            out,
            "| {} | {} | {} | [`{}`]({}) | [`{}`]({}) | {} |",
            area.priority(),
            area.title(),
            area.open_items(),
            area.checklist(),
            area.checklist(),
            area.summary(),
            area.summary(),
            area.detail(),
        )?;
    }
    writeln!(out)?;

    std::fs::write(path, out)?;
    tracing::info!(path = %path.display(), "wrote quality workspace summary");
    Ok(())
}
