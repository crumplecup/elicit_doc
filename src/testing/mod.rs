//! Pipeline test helpers and fixture builders.
//!
//! Used by integration tests under `tests/` to exercise each pipeline stage
//! offline with a minimal workspace and synthetic rustdoc JSON.

mod assertions;
mod fixtures;

pub use assertions::{
    assert_assessed_impl_report, assert_build_artifact, assert_fingerprints_valid,
    assert_inventory_cache, assert_stage_artifacts_exist,
};
pub use fixtures::{PipelineFixture, StageFixtureSet, full_impl_fixture_options, url_only_options};

pub use crate::pipeline::{
    BuildInputs, BuildKind, BuildRecord, CacheStatus, DocFingerprint, InventoryCache,
    MANIFEST_VERSION, artifact_exists, fingerprint_rustdoc_json, load_cached_inventory,
    read_inventory_cache, read_manifest, resolve_build_inputs, resolve_dep_build_inputs,
    resolve_member_build_inputs, short_hash, validate_build_cache, validate_inventory_cache,
    write_inventory_cache, write_manifest,
};
