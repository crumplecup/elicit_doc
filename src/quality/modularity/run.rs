//! Orchestrate modularity quality scans and report output.

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::project::ProjectContext;
use crate::quality::{
    ModularityThresholds, build_workspace_modularity_summary, list_scan_targets,
    scan_crate_modularity, write_modularity_checklist, write_modularity_csv,
    write_modularity_quality_summary, write_modularity_scan_cache,
};

/// Scan selected crates and write report + cache artifacts.
#[instrument(skip(project, only_crate, thresholds))]
pub fn run_quality_modularity(
    project: &ProjectContext,
    only_crate: Option<&str>,
    thresholds: ModularityThresholds,
) -> ElicitDocResult<crate::quality::WorkspaceModularitySummary> {
    project.ensure_dirs()?;
    let targets = list_scan_targets(project, only_crate)?;
    let quality_cache = project.quality_cache_dir();
    let output_dir = project.quality_dir();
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
