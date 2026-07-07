//! Assertions for pipeline stage outputs.

use std::path::Path;
use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::impl_coverage::ImplCoverageReport;
use crate::pipeline::{
    BuildArtifact, CacheKey, CacheLayout, CacheStatus, artifact_exists, load_cached_inventory,
    read_inventory_cache, read_json, resolve_build_inputs, resolve_rustdoc_json_path,
    validate_build_cache, validate_inventory_cache,
};

/// Expected artifact paths after each stage for the url-only impl fixture.
#[instrument(skip(cache, snapshots, stage))]
pub fn assert_stage_artifacts_exist(
    cache: &CacheLayout,
    snapshots: &crate::pipeline::SnapshotLayout,
    stage: super::fixtures::StageFixtureSet,
) -> ElicitDocResult<()> {
    let elicitation = CacheKey::member("elicitation");
    let url = CacheKey::impl_dep("url");

    assert_build_artifact(cache, &elicitation)?;
    assert_build_artifact(cache, &url)?;

    if stage == super::fixtures::StageFixtureSet::Build {
        return Ok(());
    }

    assert_inventory_cache(cache, &elicitation)?;
    assert_inventory_cache(cache, &url)?;
    assert!(
        snapshots.inventory_digest_md(&elicitation.stem()).is_file(),
        "missing inventory digest for {}",
        elicitation.stem()
    );
    assert!(snapshots.index_md().is_file(), "missing snapshot index.md");
    assert!(
        snapshots.fingerprints_json().is_file(),
        "missing fingerprints.json snapshot"
    );

    if stage == super::fixtures::StageFixtureSet::Inventory {
        return Ok(());
    }

    assert!(
        artifact_exists(&cache.complete_artifact(&elicitation)),
        "missing complete extract for elicitation"
    );
    for key in [&elicitation, &url] {
        assert!(
            artifact_exists(&cache.prereqs_artifact(key)),
            "missing prereqs extract for {}",
            key.stem()
        );
    }
    assert!(
        artifact_exists(&cache.proof_harness_artifact()),
        "missing proof harness extract"
    );
    assert!(
        artifact_exists(&cache.trenchcoats_artifact()),
        "missing trenchcoats extract"
    );
    assert!(
        artifact_exists(&cache.wrapper_coverage_artifact()),
        "missing wrapper coverage extract"
    );
    assert!(
        artifact_exists(&cache.feature_probes_artifact("url")),
        "missing url feature probes extract"
    );
    assert!(
        snapshots.trenchcoat_overlay_md("url").is_file(),
        "missing trenchcoat overlay digest for url"
    );

    if stage == super::fixtures::StageFixtureSet::Extract {
        return Ok(());
    }

    assert_assessed_impl_report(cache, "url")?;
    assert_assessed_impl_report(cache, "elicitation")?;
    Ok(())
}

#[instrument(skip(cache, key))]
pub fn assert_build_artifact(cache: &CacheLayout, key: &CacheKey) -> ElicitDocResult<()> {
    let path = cache.build_artifact(key);
    assert!(path.is_file(), "missing build artifact {}", path.display());
    let build: BuildArtifact = read_json(&path)?;
    assert_eq!(build.cache_key, key.stem());
    assert!(
        build.fingerprint.is_some(),
        "build artifact should carry a doc fingerprint"
    );
    let rustdoc_path = resolve_rustdoc_json_path(cache, key, &build.rustdoc_json);
    assert!(
        rustdoc_path.is_file(),
        "rustdoc JSON missing at {}",
        rustdoc_path.display()
    );
    Ok(())
}

#[instrument(skip(cache, key))]
pub fn assert_inventory_cache(cache: &CacheLayout, key: &CacheKey) -> ElicitDocResult<()> {
    let path = cache.inventory_artifact(key);
    assert!(path.is_file(), "missing inventory cache {}", path.display());
    let cached = read_inventory_cache(&path)?;
    assert!(
        !cached.inventory.items.is_empty(),
        "inventory for {} should contain items",
        key.stem()
    );

    let build: BuildArtifact = read_json(&cache.build_artifact(key))?;
    assert_eq!(
        cached.fingerprint,
        build.fingerprint.unwrap(),
        "inventory fingerprint should match build fingerprint for {}",
        key.stem()
    );
    Ok(())
}

#[instrument(skip(cache, crate_name))]
pub fn assert_assessed_impl_report(cache: &CacheLayout, crate_name: &str) -> ElicitDocResult<()> {
    let path = cache.impl_report_artifact(crate_name);
    assert!(path.is_file(), "missing impl report {}", path.display());
    let report: ImplCoverageReport = read_json(&path)?;
    assert_eq!(report.source_crate, crate_name);
    assert!(
        !report.entries.is_empty(),
        "impl report for {crate_name} should have entries"
    );
    Ok(())
}

/// Validate build and inventory fingerprints against on-disk rustdoc JSON.
#[instrument(skip(workspace, cache, key))]
pub fn assert_fingerprints_valid(
    workspace: &Path,
    cache: &CacheLayout,
    key: &CacheKey,
) -> ElicitDocResult<()> {
    let build: BuildArtifact = read_json(&cache.build_artifact(key))?;
    let rustdoc_path = resolve_rustdoc_json_path(cache, key, &build.rustdoc_json);
    let inputs = resolve_build_inputs(
        workspace,
        &build.cache_key,
        &build.crate_name,
        &build.build_kind,
        build.reference_member.as_deref(),
        &build.features,
        build.uses_default_features,
    )?;

    match validate_build_cache(&inputs, &rustdoc_path, build.fingerprint.as_ref()) {
        CacheStatus::Valid(_) => {}
        other => panic!("build fingerprint should be valid, got {other:?}"),
    }

    let inventory_path = cache.inventory_artifact(key);
    if inventory_path.is_file() {
        let cached = read_inventory_cache(&inventory_path)?;
        match validate_inventory_cache(&inputs, &rustdoc_path, Some(&cached.fingerprint)) {
            CacheStatus::Valid(_) => {}
            other => panic!("inventory fingerprint should be valid, got {other:?}"),
        }
        let _ = load_cached_inventory(&inventory_path)?;
    }
    Ok(())
}
