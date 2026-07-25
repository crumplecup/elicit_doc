//! Orchestrate tracing instrument quality scans and report output.

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::project::ProjectContext;
use crate::quality::{
    ScanOptions, assess_scan, build_workspace_summary, list_scan_targets, scan_crate_sources,
    write_scan_cache, write_tracing_instrument_checklist, write_tracing_instrument_csv,
    write_tracing_quality_summary,
};

/// Scan selected crates and write report + cache artifacts.
#[instrument(skip(project, only_crate))]
pub fn run_quality_tracing(
    project: &ProjectContext,
    only_crate: Option<&str>,
) -> ElicitDocResult<crate::quality::WorkspaceTracingSummary> {
    project.ensure_dirs()?;
    let targets = list_scan_targets(project, only_crate)?;
    let options = ScanOptions::default();
    let quality_cache = project.quality_cache_dir();
    let output_dir = project.quality_dir();
    let mut reports = Vec::with_capacity(targets.len());

    for target in &targets {
        let report = scan_crate_sources(
            &target.crate_root,
            &target.crate_name,
            &target.binary_entry_files,
            &options,
        )?;
        write_scan_cache(&quality_cache, &report)?;
        reports.push(report);
    }

    let gap_reports: Vec<_> = reports.iter().map(assess_scan).collect();
    let summary = build_workspace_summary(&reports);

    write_tracing_instrument_csv(&reports, &output_dir.join("tracing-instrument.csv"))?;
    write_tracing_instrument_checklist(
        &gap_reports,
        &output_dir.join("tracing-instrument.checklist.md"),
    )?;
    write_tracing_quality_summary(&summary, &output_dir.join("tracing-summary.md"))?;

    tracing::info!(
        crates = targets.len(),
        gaps = summary.gaps,
        output = %output_dir.display(),
        "quality tracing scan complete"
    );
    Ok(summary)
}
