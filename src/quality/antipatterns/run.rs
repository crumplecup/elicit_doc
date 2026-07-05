//! Orchestrate antipattern quality scans and report output.

use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::{
    build_workspace_antipatterns_summary, list_scan_targets, resolve_quality_cache_dir,
    scan_crate_antipatterns, write_antipatterns_checklist, write_antipatterns_csv,
    write_antipatterns_quality_summary, write_antipatterns_scan_cache,
};

/// Scan selected crates and write committed + cache artifacts.
#[instrument(skip(own_root, elicitation_workspace, output_dir, cache_dir))]
pub fn run_quality_antipatterns(
    own_root: &Path,
    elicitation_workspace: &Path,
    output_dir: &Path,
    cache_dir: &Path,
    only_crate: Option<&str>,
) -> ElicitDocResult<()> {
    let targets = list_scan_targets(own_root, elicitation_workspace, only_crate)?;
    let quality_cache = resolve_quality_cache_dir(cache_dir);
    let mut reports = Vec::with_capacity(targets.len());

    for target in &targets {
        let report = scan_crate_antipatterns(&target.crate_root, &target.crate_name)?;
        write_antipatterns_scan_cache(&quality_cache, &report)?;
        reports.push(report);
    }

    let summary = build_workspace_antipatterns_summary(&reports);

    write_antipatterns_csv(&reports, &output_dir.join("antipatterns.csv"))?;
    write_antipatterns_checklist(
        &reports,
        &output_dir.join("antipatterns.checklist.md"),
    )?;
    write_antipatterns_quality_summary(
        &summary,
        &output_dir.join("antipatterns-summary.md"),
    )?;

    tracing::info!(
        crates = targets.len(),
        findings = summary.total,
        output = %output_dir.display(),
        "quality antipatterns scan complete"
    );
    Ok(())
}
