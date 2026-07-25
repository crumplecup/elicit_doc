//! Orchestrate tracing instrument quality scans and report output.

use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::{
    ScanOptions, assess_scan, build_workspace_summary, list_scan_targets,
    resolve_quality_cache_dir, scan_crate_sources, write_scan_cache,
    write_tracing_instrument_checklist, write_tracing_instrument_csv,
    write_tracing_quality_summary,
};

/// Scan selected crates and write committed + cache artifacts.
#[instrument(skip(own_root, elicitation_workspace, output_dir, cache_dir, only_crate))]
pub fn run_quality_tracing(
    own_root: &Path,
    elicitation_workspace: &Path,
    output_dir: &Path,
    cache_dir: &Path,
    only_crate: Option<&str>,
) -> ElicitDocResult<crate::quality::WorkspaceTracingSummary> {
    let targets = list_scan_targets(own_root, elicitation_workspace, only_crate)?;
    let options = ScanOptions::default();
    let quality_cache = resolve_quality_cache_dir(cache_dir);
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
