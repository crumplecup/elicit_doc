//! Segmented pipeline with inspectable intermediate artifacts.

mod artifacts;
mod config;
mod fingerprint;
mod layout;
mod manifest;
mod snapshot;
mod stages;
mod ui;

pub use artifacts::{
    BuildArtifact, artifact_exists, read_json, read_manifest, write_json, write_manifest,
};
pub use config::{
    CoverageProfile, INTERFACE_SHADOW_CRATES, TRACKED_TARGETS, TrackedTarget,
    WorkspacePipelineConfig, compare_tracked_target_roster, is_interface_shadow_crate,
    list_elicit_workspace_members, tracked_target_for_shadow, tracked_target_for_upstream,
    tracked_upstream_crates,
};
pub use fingerprint::{
    BuildInputs, CacheStatus, DocFingerprint, InventoryCache, fingerprint_rustdoc_json,
    load_cached_inventory, persist_rustdoc_to_cache, read_inventory_cache, resolve_build_inputs,
    resolve_dep_build_inputs, resolve_member_build_inputs, resolve_rustdoc_json_path,
    resolve_sysroot_build_inputs, short_hash,
    validate_build_cache, validate_inventory_cache, write_inventory_cache,
};
pub use layout::{CacheKey, CacheLayout};
pub use manifest::{BuildKind, BuildRecord, MANIFEST_VERSION, RunManifest};
pub use snapshot::{SnapshotLayout, write_fingerprint_snapshot};
pub use stages::{
    PipelineContext, ReportKind, StageOptions, crate_selected, full_run, run_all,
    shadow_pair_selected, should_write_impl_gaps, should_write_shadow_gaps, stage_assess,
    stage_build, stage_extract, stage_inventory, stage_report, stage_summarize,
    summarize_from_cache,
};
pub use ui::PipelineUi;
