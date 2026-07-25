//! Orchestrate panic-source quality scans and report output.

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::project::ProjectContext;
use crate::quality::{
    build_workspace_panics_summary, list_scan_targets, scan_crate_panics, write_panics_checklist,
    write_panics_csv, write_panics_quality_summary, write_panics_scan_cache,
};

/// Scan selected crates and write report + cache artifacts.
#[instrument(skip(project, only_crate))]
pub fn run_quality_panics(
    project: &ProjectContext,
    only_crate: Option<&str>,
) -> ElicitDocResult<crate::quality::WorkspacePanicsSummary> {
    project.ensure_dirs()?;
    let targets = list_scan_targets(project, only_crate)?;
    let quality_cache = project.quality_cache_dir();
    let output_dir = project.quality_dir();
    let mut reports = Vec::with_capacity(targets.len());

    for target in &targets {
        let report = scan_crate_panics(&target.crate_root, &target.crate_name)?;
        write_panics_scan_cache(&quality_cache, &report)?;
        reports.push(report);
    }

    let summary = build_workspace_panics_summary(&reports);

    write_panics_csv(&reports, &output_dir.join("panics.csv"))?;
    write_panics_checklist(&reports, &output_dir.join("panics.checklist.md"))?;
    write_panics_quality_summary(&summary, &output_dir.join("panics-summary.md"))?;

    tracing::info!(
        crates = targets.len(),
        findings = summary.total,
        output = %output_dir.display(),
        "quality panics scan complete"
    );
    Ok(summary)
}
