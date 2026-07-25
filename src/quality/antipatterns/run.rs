//! Orchestrate antipattern quality scans and report output.

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::project::ProjectContext;
use crate::quality::{
    AntipatternScanReport, apply_antipattern_exceptions, build_workspace_antipatterns_summary,
    list_scan_targets, load_antipattern_exceptions, scan_crate_antipatterns,
    write_antipatterns_checklist, write_antipatterns_csv, write_antipatterns_quality_summary,
    write_antipatterns_scan_cache,
};

/// Scan selected crates and write report + cache artifacts.
#[instrument(skip(project, only_crate))]
pub fn run_quality_antipatterns(
    project: &ProjectContext,
    only_crate: Option<&str>,
) -> ElicitDocResult<crate::quality::WorkspaceAntipatternsSummary> {
    project.ensure_dirs()?;
    let targets = list_scan_targets(project, only_crate)?;
    let quality_cache = project.quality_cache_dir();
    let patches_dir = project.antipattern_patches_dir();
    let output_dir = project.quality_dir();
    let mut reports = Vec::with_capacity(targets.len());

    for target in &targets {
        let report = scan_crate_antipatterns(&target.crate_root, &target.crate_name)?;
        write_antipatterns_scan_cache(&quality_cache, &report)?;
        let exceptions = load_antipattern_exceptions(&patches_dir, &target.crate_name);
        reports.push(apply_antipattern_exceptions(report, &exceptions));
    }

    let summary = build_workspace_antipatterns_summary(&open_reports(&reports));

    write_antipatterns_csv(&reports, &output_dir.join("antipatterns.csv"))?;
    write_antipatterns_checklist(
        &reports,
        &output_dir.join("antipatterns.checklist.md"),
    )?;
    write_antipatterns_quality_summary(&summary, &output_dir.join("antipatterns-summary.md"))?;

    tracing::info!(
        crates = targets.len(),
        findings = summary.total,
        output = %output_dir.display(),
        "quality antipatterns scan complete"
    );
    Ok(summary)
}

#[instrument(skip(reports))]
fn open_reports(
    reports: &[crate::quality::AntipatternScanReportWithExceptions],
) -> Vec<AntipatternScanReport> {
    reports
        .iter()
        .map(|report| AntipatternScanReport {
            crate_name: report.crate_name().to_string(),
            findings: report.open_findings().to_vec(),
        })
        .collect()
}
