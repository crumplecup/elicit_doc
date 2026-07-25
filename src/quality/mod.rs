mod all;
mod allows;
mod antipatterns;
mod assess;
mod code_quality;
mod derives;
mod error_attenuator;
mod error_chain;
mod error_sites;
mod internal_error_chain;
mod instrument_apply;
mod inventory;
mod modularity;
mod panics;
mod report;
mod run;
mod scan;
mod targets;

pub use all::run_quality_all;
pub use allows::{
    AllowFinding, AllowRuleId, AllowScanReport, WorkspaceAllowsSummary,
    build_workspace_allows_summary, run_quality_allows, scan_allows_rust_source,
    scan_crate_allows, write_allows_checklist, write_allows_csv, write_allows_quality_summary,
    write_allows_scan_cache,
};
pub use antipatterns::{
    AntipatternExceptionEntry, AntipatternExceptionSet, AntipatternFinding, AntipatternRuleId,
    AntipatternScanReport, AntipatternScanReportWithExceptions, WorkspaceAntipatternsSummary, apply_antipattern_exceptions, build_workspace_antipatterns_summary,
    load_antipattern_exceptions, resolve_antipattern_patches_dir, run_quality_antipatterns,
    scan_crate_antipatterns, scan_antipatterns_rust_source, write_antipatterns_checklist, write_antipatterns_csv, write_antipatterns_quality_summary,
    write_antipatterns_scan_cache,
};
pub use assess::{GapReport, WorkspaceTracingSummary, assess_scan, build_workspace_summary};
pub use code_quality::{
    CodeQualityReportInputs, ErrorHandlingScanSummaries, build_code_quality_report,
    write_code_quality_report, write_quality_workspace_summary,
};
pub use derives::{
    DeriveFinding, DeriveRuleId, DeriveScanReport, WorkspaceDerivesSummary,
    build_workspace_derives_summary, run_quality_derives, scan_crate_derives,
    scan_rust_source as scan_derives_rust_source, write_derives_checklist, write_derives_csv,
    write_derives_quality_summary, write_derives_scan_cache,
};
pub use error_attenuator::{
    ErrorHandlingResolutionId, ForeignErrorAttenuationFinding, ForeignErrorAttenuationReport,
    ForeignErrorHandlingClass, WorkspaceForeignErrorAttenuationSummary,
    build_foreign_error_attenuation_report, build_workspace_foreign_error_attenuation_summary,
    write_foreign_error_attenuation_checklist, write_foreign_error_attenuation_csv,
    write_foreign_error_attenuation_summary,
};
pub use error_chain::{
    ErrorChainFinding, ErrorChainProbeId, ErrorChainScanReport, WorkspaceErrorChainSummary,
    build_workspace_error_chain_summary, scan_crate_error_chain, scan_error_chain_rust_source,
    write_error_chain_checklist, write_error_chain_csv, write_error_chain_scan_cache,
    write_error_chain_summary,
};
pub use internal_error_chain::{
    InternalErrorChainScanReport, InternalErrorComplianceId, InternalErrorComplianceReport,
    InternalErrorNodeClass, InternalErrorTypeGraphReport, InternalErrorTypeProbeId,
    WorkspaceInternalErrorChainSummary, build_workspace_internal_error_chain_summary,
    scan_compliance_rust_source, scan_crate_internal_error_chain, scan_internal_error_type_rust_source,
    write_internal_error_chain_checklist, write_internal_error_chain_scan_cache,
    write_internal_error_chain_summary, write_internal_error_compliance_csv,
    write_internal_error_type_graph_csv,
};
pub use error_sites::{
    ErrorOriginClass, ErrorSiteFinding, ErrorSiteKind, ErrorSitePartitionReport,
    ErrorSiteScanReport, ForeignErrorTypeFinding, ForeignErrorTypeReport, ForeignTypeConfidence,
    PartitionedErrorSiteFinding, WorkspaceErrorSitePartitionSummary, WorkspaceErrorSitesSummary,
    WorkspaceForeignErrorTypeSummary, build_error_site_partition_report,
    build_foreign_error_type_report, build_workspace_error_site_partition_summary,
    build_workspace_error_sites_summary, build_workspace_foreign_error_type_summary,
    partition_error_site_finding, partition_error_site_findings, run_quality_error_sites,
    scan_crate_error_sites, scan_error_sites_rust_source, write_error_sites_checklist,
    write_error_sites_csv, write_error_sites_partition_cache, write_error_sites_partition_summary,
    write_error_sites_partitioned_csv, write_error_sites_quality_summary,
    write_error_sites_scan_cache, write_foreign_error_types_checklist,
    write_foreign_error_types_csv, write_foreign_error_types_summary,
    write_foreign_errors_checklist,
};
pub use instrument_apply::{
    InstrumentApplySummary, default_tracing_checklist_path, parse_tracing_instrument_checklist,
    parse_tracing_instrument_checklist_text, run_quality_tracing_apply,
};
pub use inventory::{
    FunctionKind, FunctionRecord, FunctionRecordBuilder, ScanOptions, ScanReport, VisibilityLabel,
};
pub use modularity::{
    ModularityFinding, ModularityKind, ModularityScanReport, ModularityThresholds,
    WorkspaceModularitySummary, build_workspace_modularity_summary, run_quality_modularity,
    scan_crate_modularity, scan_modularity_rust_source, write_modularity_checklist,
    write_modularity_csv, write_modularity_quality_summary, write_modularity_scan_cache,
};
pub use panics::{
    PanicFinding, PanicScanReport, PanicSourceKind, WorkspacePanicsSummary,
    build_workspace_panics_summary, run_quality_panics, scan_crate_panics, scan_panics_rust_source,
    write_panics_checklist, write_panics_csv, write_panics_quality_summary,
    write_panics_scan_cache,
};
pub use report::{
    write_tracing_instrument_checklist, write_tracing_instrument_csv, write_tracing_quality_summary,
};
pub use run::run_quality_tracing;
pub use scan::{scan_crate_sources, scan_rust_source};
pub use targets::{
    ScanTarget, list_scan_targets, resolve_elicitation_workspace, resolve_quality_cache_dir,
    resolve_quality_output_dir, write_scan_cache,
};
