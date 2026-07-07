//! Offline integration tests for each pipeline stage.

mod support;

use std::fs;

use elicit_doc::{
    BuildArtifact, CacheKey, read_json, stage_assess, stage_extract, stage_inventory, stage_report,
    summarize_from_cache,
    testing::{
        CacheStatus, PipelineFixture, StageFixtureSet, assert_fingerprints_valid,
        assert_stage_artifacts_exist, full_impl_fixture_options, read_inventory_cache,
        url_only_options, validate_build_cache, validate_inventory_cache,
    },
};

#[test]
fn build_fixture_seeds_fingerprinted_artifacts() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.seed_url_impl_builds())?;

    support::library(assert_stage_artifacts_exist(
        fixture.cache(),
        fixture.snapshots(),
        StageFixtureSet::Build,
    ))?;

    let url_key = CacheKey::impl_dep("url");
    support::library(assert_fingerprints_valid(
        fixture.workspace(),
        fixture.cache(),
        &url_key,
    ))?;
    Ok(())
}

#[test]
fn inventory_stage_writes_fingerprinted_inventories() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.prepare(StageFixtureSet::Build))?;

    support::library(stage_inventory(
        fixture.ctx(),
        &url_only_options(),
        &PipelineFixture::ui(),
    ))?;

    support::library(assert_stage_artifacts_exist(
        fixture.cache(),
        fixture.snapshots(),
        StageFixtureSet::Inventory,
    ))?;

    let elicitation = CacheKey::member("elicitation");
    support::library(assert_fingerprints_valid(
        fixture.workspace(),
        fixture.cache(),
        &elicitation,
    ))?;
    Ok(())
}

#[test]
fn inventory_stage_hits_cache_when_fingerprints_match() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.prepare(StageFixtureSet::Inventory))?;

    let url_key = CacheKey::impl_dep("url");
    let inventory_path = fixture.cache().inventory_artifact(&url_key);
    let before = support::io(fs::read(&inventory_path))?;

    support::library(stage_inventory(
        fixture.ctx(),
        &url_only_options(),
        &PipelineFixture::ui(),
    ))?;

    let after = support::io(fs::read(&inventory_path))?;
    assert_eq!(
        before, after,
        "inventory cache should be unchanged on fingerprint hit"
    );
    Ok(())
}

#[test]
fn extract_stage_writes_prereqs_and_harness_artifacts() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.prepare(StageFixtureSet::Inventory))?;

    support::library(stage_extract(
        fixture.ctx(),
        &url_only_options(),
        &PipelineFixture::ui(),
    ))?;

    support::library(assert_stage_artifacts_exist(
        fixture.cache(),
        fixture.snapshots(),
        StageFixtureSet::Extract,
    ))?;
    Ok(())
}

#[test]
fn assess_stage_writes_impl_reports() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.prepare(StageFixtureSet::Extract))?;

    support::library(stage_assess(
        fixture.ctx(),
        &full_impl_fixture_options(),
        &PipelineFixture::ui(),
    ))?;

    support::library(assert_stage_artifacts_exist(
        fixture.cache(),
        fixture.snapshots(),
        StageFixtureSet::Assess,
    ))?;
    Ok(())
}

#[test]
fn report_stage_writes_csv_outputs() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.prepare(StageFixtureSet::Assess))?;

    support::library(stage_report(
        fixture.ctx(),
        &full_impl_fixture_options(),
        &PipelineFixture::ui(),
    ))?;

    let url_csv = fixture.output_dir().join("url.csv");
    let internal_csv = fixture.output_dir().join("internal.csv");
    assert!(
        url_csv.is_file(),
        "missing url.csv at {}",
        url_csv.display()
    );
    assert!(
        internal_csv.is_file(),
        "missing internal.csv at {}",
        internal_csv.display()
    );

    let url_body = support::read_to_string(&url_csv)?;
    assert!(
        url_body.contains("type_path"),
        "url.csv should include header row:\n{url_body}"
    );
    assert!(
        url_body.contains("url::Widget"),
        "url.csv should include inventoried type:\n{url_body}"
    );
    Ok(())
}

#[test]
fn scoped_report_skips_aggregate_gap_csvs() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.prepare(StageFixtureSet::Assess))?;

    support::library(stage_report(
        fixture.ctx(),
        &url_only_options(),
        &PipelineFixture::ui(),
    ))?;

    let gaps_impl = fixture.output_dir().join("gaps-impl.csv");
    assert!(
        !gaps_impl.is_file(),
        "scoped run should not write {gaps_impl:?}"
    );

    support::library(stage_report(
        fixture.ctx(),
        &full_impl_fixture_options(),
        &PipelineFixture::ui(),
    ))?;

    assert!(
        gaps_impl.is_file(),
        "full run should write aggregate gaps at {gaps_impl:?}"
    );
    let body = support::read_to_string(&gaps_impl)?;
    assert!(
        body.contains("gap_kind"),
        "gaps-impl.csv should include header row:\n{body}"
    );
    Ok(())
}

#[test]
fn summarize_stage_writes_executive_summary() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.prepare(StageFixtureSet::Assess))?;

    support::library(summarize_from_cache(
        fixture.ctx(),
        &url_only_options(),
        &PipelineFixture::ui(),
    ))?;

    let summary_path = fixture.output_dir().join("summary.md");
    assert!(
        summary_path.is_file(),
        "missing summary.md at {}",
        summary_path.display()
    );
    let summary = support::read_to_string(&summary_path)?;
    assert!(
        summary.contains("| `url` |"),
        "summary should list url crate:\n{summary}"
    );
    Ok(())
}

#[test]
fn fingerprint_validation_detects_stale_rustdoc_content() -> miette::Result<()> {
    let mut fixture = support::library(PipelineFixture::new())?;
    support::library(fixture.prepare(StageFixtureSet::Inventory))?;

    let url_key = CacheKey::impl_dep("url");
    let build: BuildArtifact =
        support::library(read_json(&fixture.cache().build_artifact(&url_key)))?;
    let rustdoc_path =
        elicit_doc::resolve_rustdoc_json_path(fixture.cache(), &url_key, build.rustdoc_json());
    let inputs = support::library(fixture.build_inputs(&url_key))?;

    assert!(
        matches!(
            validate_build_cache(&inputs, &rustdoc_path, build.fingerprint().as_ref()),
            CacheStatus::Valid(_)
        ),
        "fresh build should validate"
    );

    support::library(fixture.write_rustdoc("url", "Changed"))?;
    support::io(std::fs::copy(
        fixture.workspace().join("target/doc/url.json"),
        &rustdoc_path,
    ))?;

    assert!(
        matches!(
            validate_build_cache(&inputs, &rustdoc_path, build.fingerprint().as_ref()),
            CacheStatus::Stale { .. }
        ),
        "modified rustdoc JSON should invalidate fingerprint"
    );

    let inventory_path = fixture.cache().inventory_artifact(&url_key);
    let cached = support::library(read_inventory_cache(&inventory_path))?;
    assert!(
        matches!(
            validate_inventory_cache(&inputs, &rustdoc_path, Some(cached.fingerprint())),
            CacheStatus::Stale { .. }
        ),
        "stale rustdoc should invalidate inventory cache fingerprint"
    );
    Ok(())
}
