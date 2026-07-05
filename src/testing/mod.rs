//! Pipeline test helpers and fixture builders.
//!
//! Used by integration tests under `tests/` to exercise each pipeline stage
//! offline with a minimal workspace and synthetic rustdoc JSON.

mod assertions;
mod collect_fixtures;
mod fixtures;

pub use assertions::{
    assert_assessed_impl_report, assert_build_artifact, assert_fingerprints_valid,
    assert_inventory_cache, assert_stage_artifacts_exist,
};
pub use collect_fixtures::{
    foreign_reexport_rustdoc_crate, foreign_where_predicate_rustdoc_crate,
    same_crate_reexport_alias_rustdoc_crate, sealed_non_reachable_rustdoc_crate,
    trenchcoat_build_raw_rustdoc_crate, write_rustdoc_crate_json,
};
pub use fixtures::{PipelineFixture, StageFixtureSet, full_impl_fixture_options, url_only_options};

pub use crate::collect::{
    collect_trenchcoat_pairs_from_crate, extract_items, format_dep_probe_dependency,
};
pub use crate::pipeline::{
    crate_selected, full_run, shadow_pair_selected, should_write_impl_gaps,
    should_write_shadow_gaps,
};

pub use crate::pipeline::{
    BuildInputs, BuildKind, BuildRecord, CacheStatus, DocFingerprint, InventoryCache,
    MANIFEST_VERSION, artifact_exists, fingerprint_rustdoc_json, load_cached_inventory,
    read_inventory_cache, read_manifest, resolve_build_inputs, resolve_dep_build_inputs,
    resolve_member_build_inputs, short_hash, validate_build_cache, validate_inventory_cache,
    write_inventory_cache, write_manifest,
};
