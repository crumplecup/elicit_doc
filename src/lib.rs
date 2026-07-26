//! `elicit_doc` — coverage and drift analysis for the elicitation ecosystem.
//!
//! Produces CSV reports tracking:
//!
//! - **Impl coverage**: which std / third-party types have `ElicitComplete` impls
//!   in `elicitation`, and which are covered by the proof harness tests.
//! - **Internal coverage**: elicitation's own wrapper/contract types.
//! - **Shadow coverage**: how much of an upstream crate's API surface is covered
//!   by the corresponding `elicit_*` shadow crate.
//!
//! Run from a target workspace; artifacts land in `~/.elicit_doc/{project}/`
//! (coverage, quality, cache, snapshots). Use `elicit_doc view` to read reports.

mod collect;
mod digest;
mod error;
mod framework_std;
mod gaps;
mod impl_coverage;
mod inventory;
mod logging;
mod pipeline;
mod project;
mod quality;
mod report;
mod shadow;
mod skip_list;
mod summary;
mod trenchcoat;

pub mod cli;

pub mod testing;

pub use project::{
    ProjectContext, ProjectOptions, actionable_report_paths, clean_all_stores,
    clean_project_store, list_actionable_reports, list_store_files, resolve_project,
    resolve_project_root, resolve_store_home, view_store_file,
};

pub use collect::{
    DepBuildConfig, ElicitCompleteSet, TraitPrereqs, TypeFeatureProbe, collect_dep_build_config,
    collect_dep_inventory, collect_dep_inventory_with_json_path, collect_dep_serde_features,
    collect_inventory, collect_inventory_with_json_path, collect_member_dep_build_config,
    collect_member_dep_inventory, collect_member_dep_inventory_with_json_path,
    collect_proof_harness, collect_trait_impl_map, collect_trait_impl_paths,
    collect_trait_prereqs, collect_trait_prereqs_for_inventory, collect_trenchcoat_pairs,
    collect_type_methods, parse_rustdoc_json, type_has_trait_impl,
};
pub use framework_std::{
    FrameworkGapEntry, FrameworkTraitEntry, FrameworkTraitReport, FrameworkTraitStatus,
    build_framework_gaps, build_framework_trait_report, framework_std_type_in_scope,
    merge_std_inventories, write_framework_checklist_md, write_framework_coverage_csv,
    write_framework_gaps_csv, write_framework_summary_md,
};
pub use digest::{
    ShadowCoreSupportDigest, ShadowCoreSupportStatus, ShadowCoreSupportSummary,
    ShadowMirrorCompare, ShadowTargetRosterDigest, TrackedTargetRosterDigest,
};
pub use error::{
    ArtifactError, ArtifactJsonSource, CargoMetadataError, CargoMetadataSource, CsvSource,
    ElicitDocError, ElicitDocErrorKind, ElicitDocResult, FmtSource, IoSource, JsonSource,
    RustdocParseSource, SerdeSource, SynSource,
};
pub use gaps::{
    ImplGapEntry, ImplGapKind, ImplRowKind, ShadowCoverageKind, ShadowGapEntry, ShadowGapKind,
    assess_impl_entry, assess_shadow_row, build_impl_gaps, build_shadow_gaps,
};
pub use impl_coverage::{
    ImplCoverageEntry, ImplCoverageReport, ImplStatus, ProofHarness, TestStatus,
    build_impl_coverage_report,
};
pub use inventory::{Inventory, Item, ItemKind};
pub use pipeline::{
    BuildArtifact, CacheKey, CacheLayout, CoverageProfile, INTERFACE_SHADOW_CRATES,
    PipelineContext, PipelineUi, ReportKind, RunManifest, StageOptions, TRACKED_TARGETS,
    TrackedTarget, compare_tracked_target_roster, is_interface_shadow_crate, list_elicit_workspace_members,
    load_cached_inventory, read_json, resolve_rustdoc_json_path, run_all, stage_assess,
    stage_build, stage_extract, stage_inventory, stage_report, stage_summarize,
    summarize_from_cache, tracked_target_for_shadow, tracked_target_for_upstream,
    tracked_upstream_crates, write_json,
};
pub use quality::{
    AntipatternExceptionEntry, AntipatternExceptionSet, AntipatternFinding, AntipatternRuleId,
    AntipatternScanReport, AllowFinding, AllowRuleId,
    AllowScanReport, DeriveFinding, DeriveRuleId,
    DeriveScanReport, ErrorChainFinding, ErrorChainProbeId, ErrorChainScanReport,
    ErrorHandlingResolutionId, ErrorOriginClass, ErrorSiteFinding, ErrorSiteKind,
    ErrorSitePartitionReport, ErrorSiteScanReport, ForeignErrorAttenuationFinding,
    ForeignErrorAttenuationReport, ForeignErrorHandlingClass, ForeignErrorTypeFinding,
    ForeignErrorTypeReport, ForeignTypeConfidence, FunctionKind, FunctionRecord,
    FunctionRecordBuilder, GapReport, InternalErrorChainScanReport, InternalErrorComplianceId,
    InternalErrorComplianceReport, InternalErrorNodeClass, InternalErrorTypeGraphReport,
    InternalErrorTypeProbeId, ModularityFinding, ModularityKind, ModularityScanReport,
    ModularityThresholds, PanicFinding, PanicScanReport, PanicSourceKind,
    PartitionedErrorSiteFinding, ScanOptions, ScanReport, ScanTarget, VisibilityLabel,
    WorkspaceAntipatternsSummary, WorkspaceAllowsSummary, WorkspaceDerivesSummary, WorkspaceErrorChainSummary,
    WorkspaceErrorSitePartitionSummary, WorkspaceErrorSitesSummary,
    WorkspaceForeignErrorAttenuationSummary, WorkspaceForeignErrorTypeSummary,
    WorkspaceModularitySummary, WorkspacePanicsSummary, WorkspaceTracingSummary, assess_scan,
    build_error_site_partition_report, build_foreign_error_attenuation_report,
    build_foreign_error_type_report, build_workspace_antipatterns_summary,
    build_workspace_derives_summary, build_workspace_error_chain_summary,
    build_workspace_error_site_partition_summary, build_workspace_error_sites_summary,
    build_workspace_foreign_error_attenuation_summary, build_workspace_foreign_error_type_summary,
    build_workspace_internal_error_chain_summary, build_workspace_modularity_summary,
    build_workspace_panics_summary, build_workspace_summary,
    apply_antipattern_exceptions, build_code_quality_report, build_workspace_allows_summary, CodeQualityReportInputs,
    ErrorHandlingScanSummaries, write_code_quality_report, write_quality_workspace_summary,
    list_scan_targets,
    partition_error_site_finding, partition_error_site_findings, run_quality_all, run_quality_allows,
    run_quality_antipatterns, run_quality_derives, run_quality_error_sites, run_quality_modularity,
    run_quality_panics, run_quality_tracing, run_quality_tracing_apply,
    parse_tracing_instrument_checklist, parse_tracing_instrument_checklist_text,
    InstrumentApplySummary,
    scan_antipatterns_rust_source, scan_allows_rust_source, scan_crate_antipatterns, scan_crate_allows,
    scan_crate_derives,
    scan_crate_error_chain, scan_crate_error_sites, scan_crate_internal_error_chain,
    scan_crate_modularity, scan_crate_panics, scan_crate_sources, scan_compliance_rust_source,
    scan_derives_rust_source, scan_error_chain_rust_source, scan_error_sites_rust_source,
    scan_internal_error_type_rust_source, scan_modularity_rust_source, scan_panics_rust_source, scan_rust_source,
    write_allows_checklist, write_allows_csv, write_allows_quality_summary, write_allows_scan_cache,
    write_antipatterns_checklist,
    write_antipatterns_csv, write_antipatterns_quality_summary, write_antipatterns_scan_cache,
    write_derives_checklist, write_derives_csv, write_derives_quality_summary,
    write_derives_scan_cache, write_error_chain_checklist, write_error_chain_csv,
    write_error_chain_summary, write_error_sites_checklist, write_error_sites_csv,
    write_error_sites_partition_cache, write_error_sites_partition_summary,
    write_error_sites_partitioned_csv, write_error_sites_quality_summary,
    write_error_sites_scan_cache, write_foreign_error_attenuation_checklist,
    write_foreign_error_attenuation_csv, write_foreign_error_attenuation_summary,
    write_foreign_error_types_checklist, write_foreign_error_types_csv,
    write_foreign_error_types_summary, write_foreign_errors_checklist,
    write_internal_error_chain_checklist, write_internal_error_compliance_csv,
    write_internal_error_type_graph_csv, write_modularity_checklist, write_modularity_csv,
    write_modularity_quality_summary, write_panics_checklist,
    write_panics_csv, write_panics_quality_summary, write_panics_scan_cache, write_scan_cache,
    write_tracing_instrument_checklist, write_tracing_instrument_csv,
    write_tracing_quality_summary,
};
pub use report::{
    wrapper_aware_covered_count, write_impl_checklist_md, write_impl_coverage_csv,
    write_impl_gaps_csv, write_shadow_checklist_md, write_shadow_csv, write_shadow_gaps_csv,
    write_trenchcoats_csv,
};
pub use shadow::{
    DriftPair, ShadowBuildMaps, ShadowReport, ShadowRow, ShadowStatus, TraitImplCoverage,
    TypeMethodCoverage, build_shadow_report,
};
pub use skip_list::{MethodSkipEntry, MethodSkipMap, SkipMap, load_method_skip_map, load_skip_map};
pub use summary::{ShadowSkippedPair, SummaryInputs, write_summary_md};
pub use trenchcoat::{
    TrenchcoatEntry, WrapperCoverage, WrapperCoverageMap, build_trenchcoat_report,
    build_wrapper_coverage_map,
};
