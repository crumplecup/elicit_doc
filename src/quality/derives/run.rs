//! Orchestrate derive-pattern quality scans and report output.

use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::{
    build_workspace_derives_summary, list_scan_targets, resolve_quality_cache_dir,
    scan_crate_derives, write_derives_checklist, write_derives_csv, write_derives_quality_summary,
    write_derives_scan_cache,
};

/// Scan selected crates and write committed + cache artifacts.
#[instrument(skip(own_root, elicitation_workspace, output_dir, cache_dir, only_crate))]
pub fn run_quality_derives(
    own_root: &Path,
    elicitation_workspace: &Path,
    output_dir: &Path,
    cache_dir: &Path,
    only_crate: Option<&str>,
) -> ElicitDocResult<crate::quality::WorkspaceDerivesSummary> {
    let targets = list_scan_targets(own_root, elicitation_workspace, only_crate)?;
    let quality_cache = resolve_quality_cache_dir(cache_dir);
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
