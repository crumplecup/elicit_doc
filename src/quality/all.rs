//! Run all quality scanners and write the unified code quality report.

use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::{
    build_code_quality_report, write_code_quality_report, CodeQualityReportInputs,
    run_quality_allows, run_quality_antipatterns, run_quality_derives, run_quality_error_sites,
    run_quality_panics, run_quality_tracing,
};

/// Scan selected crates with every quality heuristic and write `quality-report.md`.
#[instrument(skip(own_root, elicitation_workspace, output_dir, cache_dir, only_crate))]
pub fn run_quality_all(
    own_root: &Path,
    elicitation_workspace: &Path,
    output_dir: &Path,
    cache_dir: &Path,
    only_crate: Option<&str>,
) -> ElicitDocResult<()> {
    let error_handling = run_quality_error_sites(
        own_root,
        elicitation_workspace,
        output_dir,
        cache_dir,
        only_crate,
    )?;
    let antipatterns = run_quality_antipatterns(
        own_root,
        elicitation_workspace,
        output_dir,
        cache_dir,
        only_crate,
    )?;
    let panics = run_quality_panics(
        own_root,
        elicitation_workspace,
        output_dir,
        cache_dir,
        only_crate,
    )?;
    let derives = run_quality_derives(
        own_root,
        elicitation_workspace,
        output_dir,
        cache_dir,
        only_crate,
    )?;
    let allows = run_quality_allows(
        own_root,
        elicitation_workspace,
        output_dir,
        cache_dir,
        only_crate,
    )?;
    let instrument = run_quality_tracing(
        own_root,
        elicitation_workspace,
        output_dir,
        cache_dir,
        only_crate,
    )?;

    let report = build_code_quality_report(&CodeQualityReportInputs::new(
        error_handling,
        antipatterns,
        panics,
        derives,
        allows,
        instrument,
    ));
    write_code_quality_report(&report, &output_dir.join("quality-report.md"))?;

    tracing::info!(
        open_items = report.total_open_items(),
        output = %output_dir.display(),
        "quality all scan complete"
    );
    Ok(())
}
