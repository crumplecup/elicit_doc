//! Orchestrate allow-attribute quality scans and report output.

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::project::ProjectContext;
use crate::quality::{
    build_workspace_allows_summary, list_scan_targets, scan_crate_allows, write_allows_checklist,
    write_allows_csv, write_allows_quality_summary, write_allows_scan_cache,
};

/// Scan selected crates and write report + cache artifacts.
#[instrument(skip(project, only_crate))]
pub fn run_quality_allows(
    project: &ProjectContext,
    only_crate: Option<&str>,
) -> ElicitDocResult<crate::quality::WorkspaceAllowsSummary> {
    project.ensure_dirs()?;
    let targets = list_scan_targets(project, only_crate)?;
    let quality_cache = project.quality_cache_dir();
    let output_dir = project.quality_dir();
    let mut reports = Vec::with_capacity(targets.len());

    for target in &targets {
        let report = scan_crate_allows(&target.crate_root, &target.crate_name)?;
        write_allows_scan_cache(&quality_cache, &report)?;
        reports.push(report);
    }

    let summary = build_workspace_allows_summary(&reports);

    write_allows_csv(&reports, &output_dir.join("allows.csv"))?;
    write_allows_checklist(&reports, &output_dir.join("allows.checklist.md"))?;
    write_allows_quality_summary(&summary, &output_dir.join("allows-summary.md"))?;

    tracing::info!(
        crates = targets.len(),
        findings = summary.total(),
        output = %output_dir.display(),
        "quality allows scan complete"
    );
    Ok(summary)
}
