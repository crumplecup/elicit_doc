//! Orchestrate error-site quality scans and intermediate report output.

use std::path::Path;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::{
    ErrorHandlingScanSummaries, build_error_site_partition_report, build_foreign_error_attenuation_report,
    build_foreign_error_type_report, build_workspace_error_chain_summary,
    build_workspace_error_site_partition_summary, build_workspace_error_sites_summary,
    build_workspace_foreign_error_attenuation_summary, build_workspace_foreign_error_type_summary,
    build_workspace_internal_error_chain_summary, list_scan_targets, resolve_quality_cache_dir,
    scan_crate_error_chain, scan_crate_error_sites, scan_crate_internal_error_chain,
    write_error_chain_checklist, write_error_chain_csv, write_error_chain_scan_cache,
    write_error_chain_summary, write_error_sites_checklist, write_error_sites_csv,
    write_error_sites_partition_cache, write_error_sites_partition_summary,
    write_error_sites_partitioned_csv, write_error_sites_quality_summary,
    write_error_sites_scan_cache, write_foreign_error_attenuation_checklist,
    write_foreign_error_attenuation_csv, write_foreign_error_attenuation_summary,
    write_foreign_error_types_checklist, write_foreign_error_types_csv,
    write_foreign_error_types_summary, write_foreign_errors_checklist,
    write_internal_error_chain_checklist, write_internal_error_chain_scan_cache,
    write_internal_error_chain_summary, write_internal_error_compliance_csv,
    write_internal_error_type_graph_csv,
};

/// Scan selected crates and write committed + cache artifacts.
#[instrument(skip(own_root, elicitation_workspace, output_dir, cache_dir, only_crate))]
pub fn run_quality_error_sites(
    own_root: &Path,
    elicitation_workspace: &Path,
    output_dir: &Path,
    cache_dir: &Path,
    only_crate: Option<&str>,
) -> ElicitDocResult<ErrorHandlingScanSummaries> {
    let targets = list_scan_targets(own_root, elicitation_workspace, only_crate)?;
    let quality_cache = resolve_quality_cache_dir(cache_dir);
    let mut reports = Vec::with_capacity(targets.len());
    let mut partition_reports = Vec::with_capacity(targets.len());
    let mut foreign_type_reports = Vec::with_capacity(targets.len());
    let mut error_chain_reports = Vec::with_capacity(targets.len());
    let mut internal_error_chain_reports = Vec::with_capacity(targets.len());
    let mut attenuation_reports = Vec::with_capacity(targets.len());

    for target in &targets {
        let report = scan_crate_error_sites(&target.crate_root, &target.crate_name)?;
        write_error_sites_scan_cache(&quality_cache, &report)?;
        let partition_report = build_error_site_partition_report(&report);
        write_error_sites_partition_cache(&quality_cache, &partition_report)?;
        let foreign_type_report = build_foreign_error_type_report(&partition_report);
        let error_chain_report = scan_crate_error_chain(&target.crate_root, &target.crate_name)?;
        write_error_chain_scan_cache(&quality_cache, &error_chain_report)?;
        let internal_error_chain_report =
            scan_crate_internal_error_chain(&target.crate_root, &target.crate_name)?;
        write_internal_error_chain_scan_cache(&quality_cache, &internal_error_chain_report)?;
        let attenuation_report =
            build_foreign_error_attenuation_report(&foreign_type_report, &error_chain_report);
        reports.push(report);
        partition_reports.push(partition_report);
        foreign_type_reports.push(foreign_type_report);
        error_chain_reports.push(error_chain_report);
        internal_error_chain_reports.push(internal_error_chain_report);
        attenuation_reports.push(attenuation_report);
    }

    let summary = build_workspace_error_sites_summary(&reports);
    let partition_summary = build_workspace_error_site_partition_summary(&partition_reports);
    let foreign_type_summary = build_workspace_foreign_error_type_summary(&foreign_type_reports);
    let error_chain_summary = build_workspace_error_chain_summary(&error_chain_reports);
    let internal_error_chain_summary =
        build_workspace_internal_error_chain_summary(&internal_error_chain_reports);
    let attenuation_summary =
        build_workspace_foreign_error_attenuation_summary(&attenuation_reports);

    write_error_sites_csv(&reports, &output_dir.join("error-sites.csv"))?;
    write_error_sites_checklist(&reports, &output_dir.join("error-sites.checklist.md"))?;
    write_error_sites_quality_summary(&summary, &output_dir.join("error-sites-summary.md"))?;
    write_error_sites_partitioned_csv(
        &partition_reports,
        &output_dir.join("error-sites-partitioned.csv"),
    )?;
    write_foreign_errors_checklist(
        &partition_reports,
        &output_dir.join("foreign-errors.checklist.md"),
    )?;
    write_error_sites_partition_summary(
        &partition_summary,
        &output_dir.join("error-sites-partition-summary.md"),
    )?;
    write_foreign_error_types_csv(
        &foreign_type_reports,
        &output_dir.join("foreign-error-types.csv"),
    )?;
    write_foreign_error_types_checklist(
        &foreign_type_reports,
        &output_dir.join("foreign-error-types.checklist.md"),
    )?;
    write_foreign_error_types_summary(
        &foreign_type_summary,
        &output_dir.join("foreign-error-types-summary.md"),
    )?;
    write_error_chain_csv(
        &error_chain_reports,
        &output_dir.join("error-chain-preserved.csv"),
    )?;
    write_error_chain_checklist(
        &error_chain_reports,
        &output_dir.join("error-chain-preserved.checklist.md"),
    )?;
    write_error_chain_summary(
        &error_chain_summary,
        &output_dir.join("error-chain-preserved-summary.md"),
    )?;
    write_internal_error_type_graph_csv(
        &internal_error_chain_reports,
        &output_dir.join("internal-error-type-graph.csv"),
    )?;
    write_internal_error_compliance_csv(
        &internal_error_chain_reports,
        &output_dir.join("internal-error-compliance.csv"),
    )?;
    write_internal_error_chain_checklist(
        &internal_error_chain_reports,
        &output_dir.join("internal-error-chain.checklist.md"),
    )?;
    write_internal_error_chain_summary(
        &internal_error_chain_summary,
        &output_dir.join("internal-error-chain-summary.md"),
    )?;
    write_foreign_error_attenuation_csv(
        &attenuation_reports,
        &output_dir.join("foreign-error-attenuation.csv"),
    )?;
    write_foreign_error_attenuation_checklist(
        &attenuation_reports,
        &output_dir.join("foreign-error-attenuation.checklist.md"),
    )?;
    write_foreign_error_attenuation_summary(
        &attenuation_summary,
        &output_dir.join("foreign-error-attenuation-summary.md"),
    )?;

    tracing::info!(
        crates = targets.len(),
        sites = summary.total,
        internal = partition_summary.internal,
        foreign_pool = partition_summary.foreign_pool,
        chain_breaks = foreign_type_summary.chain_breaks,
        chain_preserved = error_chain_summary.preserved_propagation,
        internal_type_nodes = internal_error_chain_summary.type_nodes,
        internal_compliance = internal_error_chain_summary.compliance_findings,
        attenuation_preserved = attenuation_summary.chain_preserved,
        migration_backlog = attenuation_summary.migration_backlog,
        preservation_rate = ?attenuation_summary.preservation_rate,
        output = %output_dir.display(),
        "quality error-sites scan complete"
    );
    Ok(ErrorHandlingScanSummaries::new(
        attenuation_summary,
        internal_error_chain_summary,
    ))
}
