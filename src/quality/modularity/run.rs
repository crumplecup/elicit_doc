//! Orchestrate modularity quality scans and report output.

use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::{
    ModularityThresholds, build_workspace_modularity_summary, list_scan_targets,
    resolve_quality_cache_dir, scan_crate_modularity, write_modularity_checklist,
    write_modularity_csv, write_modularity_quality_summary, write_modularity_scan_cache,
};

/// Scan selected crates and write committed + cache artifacts.
#[instrument(skip(own_root, elicitation_workspace, output_dir, cache_dir, only_crate, thresholds))]
pub fn run_quality_modularity(
    own_root: &Path,
    elicitation_workspace: &Path,
    output_dir: &Path,
    cache_dir: &Path,
    only_crate: Option<&str>,
    thresholds: ModularityThresholds,
) -> ElicitDocResult<crate::quality::WorkspaceModularitySummary> {
    let targets = list_scan_targets(own_root, elicitation_workspace, only_crate)?;
    let quality_cache = resolve_quality_cache_dir(cache_dir);
    let mut reports = Vec::with_capacity(targets.len());

    for target in &targets {
        let report = scan_crate_modularity(&target.crate_root, &target.crate_name, thresholds)?;
        write_modularity_scan_cache(&quality_cache, &report)?;
        reports.push(report);
    }

    let summary = build_workspace_modularity_summary(&reports);

    write_modularity_csv(&reports, &output_dir.join("modularity.csv"))?;
    write_modularity_checklist(&reports, &output_dir.join("modularity.checklist.md"))?;
    write_modularity_quality_summary(&summary, &output_dir.join("modularity-summary.md"))?;

    tracing::info!(
        crates = targets.len(),
        inventory = summary.inventory_total,
        checklist = summary.checklist_total,
        output = %output_dir.display(),
        "quality modularity scan complete"
    );
    Ok(summary)
}
