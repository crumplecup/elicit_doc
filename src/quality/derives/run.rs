//! Orchestrate derive-pattern quality scans and report output.

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::project::ProjectContext;
use crate::quality::{
    build_workspace_derives_summary, list_scan_targets, scan_crate_derives, write_derives_checklist,
    write_derives_csv, write_derives_quality_summary, write_derives_scan_cache,
};

/// Scan selected crates and write report + cache artifacts.
#[instrument(skip(project, only_crate))]
pub fn run_quality_derives(
    project: &ProjectContext,
    only_crate: Option<&str>,
) -> ElicitDocResult<crate::quality::WorkspaceDerivesSummary> {
    project.ensure_dirs()?;
    let targets = list_scan_targets(project, only_crate)?;
    let quality_cache = project.quality_cache_dir();
    let output_dir = project.quality_dir();
    let mut reports = Vec::with_capacity(targets.len());

    for target in &targets {
        let report = scan_crate_derives(&target.crate_root, &target.crate_name)?;
        write_derives_scan_cache(&quality_cache, &report)?;
        reports.push(report);
    }

    let summary = build_workspace_derives_summary(&reports);

    write_derives_csv(&reports, &output_dir.join("derives.csv"))?;
    write_derives_checklist(&reports, &output_dir.join("derives.checklist.md"))?;
    write_derives_quality_summary(&summary, &output_dir.join("derives-summary.md"))?;

    tracing::info!(
        crates = targets.len(),
        findings = summary.total,
        output = %output_dir.display(),
        "quality derives scan complete"
    );
    Ok(summary)
}
