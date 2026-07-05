//! Offline integration tests for each pipeline stage.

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
fn build_fixture_seeds_fingerprinted_artifacts() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture
        .seed_url_impl_builds()
        .expect("seed build artifacts");

    assert_stage_artifacts_exist(fixture.cache(), fixture.snapshots(), StageFixtureSet::Build)
        .expect("build artifacts");

    let url_key = CacheKey::impl_dep("url");
    assert_fingerprints_valid(fixture.workspace(), fixture.cache(), &url_key)
        .expect("url build fingerprint");
}

#[test]
fn inventory_stage_writes_fingerprinted_inventories() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture
        .prepare(StageFixtureSet::Build)
        .expect("seed builds");

    stage_inventory(fixture.ctx(), &url_only_options(), &PipelineFixture::ui())
        .expect("inventory stage");

    assert_stage_artifacts_exist(
        fixture.cache(),
        fixture.snapshots(),
        StageFixtureSet::Inventory,
    )
    .expect("inventory artifacts");

    let elicitation = CacheKey::member("elicitation");
    assert_fingerprints_valid(fixture.workspace(), fixture.cache(), &elicitation)
        .expect("elicitation fingerprints");
}

#[test]
fn inventory_stage_hits_cache_when_fingerprints_match() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture
        .prepare(StageFixtureSet::Inventory)
        .expect("prepare through inventory");

    let url_key = CacheKey::impl_dep("url");
    let inventory_path = fixture.cache().inventory_artifact(&url_key);
    let before = fs::read(&inventory_path).expect("read inventory cache");

    stage_inventory(fixture.ctx(), &url_only_options(), &PipelineFixture::ui())
        .expect("second inventory pass");

    let after = fs::read(&inventory_path).expect("read inventory cache after");
    assert_eq!(
        before, after,
        "inventory cache should be unchanged on fingerprint hit"
    );
}

#[test]
fn extract_stage_writes_prereqs_and_harness_artifacts() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture
        .prepare(StageFixtureSet::Inventory)
        .expect("prepare through inventory");

    stage_extract(fixture.ctx(), &url_only_options(), &PipelineFixture::ui())
        .expect("extract stage");

    assert_stage_artifacts_exist(
        fixture.cache(),
        fixture.snapshots(),
        StageFixtureSet::Extract,
    )
    .expect("extract artifacts");
}

#[test]
fn assess_stage_writes_impl_reports() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture
        .prepare(StageFixtureSet::Extract)
        .expect("prepare through extract");

    stage_assess(
        fixture.ctx(),
        &full_impl_fixture_options(),
        &PipelineFixture::ui(),
    )
    .expect("assess stage");

    assert_stage_artifacts_exist(
        fixture.cache(),
        fixture.snapshots(),
        StageFixtureSet::Assess,
    )
    .expect("assessed artifacts");
}

#[test]
fn report_stage_writes_csv_outputs() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture.prepare(StageFixtureSet::Assess).expect("prepare");

    stage_report(
        fixture.ctx(),
        &full_impl_fixture_options(),
        &PipelineFixture::ui(),
    )
    .expect("report stage");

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

    let url_body = fs::read_to_string(&url_csv).expect("read url.csv");
    assert!(
        url_body.contains("type_path"),
        "url.csv should include header row:\n{url_body}"
    );
    assert!(
        url_body.contains("url::Widget"),
        "url.csv should include inventoried type:\n{url_body}"
    );
}

#[test]
fn scoped_report_skips_aggregate_gap_csvs() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture
        .prepare(StageFixtureSet::Assess)
        .expect("prepare through assess with full fixture");

    stage_report(fixture.ctx(), &url_only_options(), &PipelineFixture::ui())
        .expect("scoped report");

    let gaps_impl = fixture.output_dir().join("gaps-impl.csv");
    assert!(
        !gaps_impl.is_file(),
        "scoped run should not write {gaps_impl:?}"
    );

    stage_report(
        fixture.ctx(),
        &full_impl_fixture_options(),
        &PipelineFixture::ui(),
    )
    .expect("full report");

    assert!(
        gaps_impl.is_file(),
        "full run should write aggregate gaps at {gaps_impl:?}"
    );
    let body = fs::read_to_string(&gaps_impl).expect("read gaps-impl.csv");
    assert!(
        body.contains("gap_kind"),
        "gaps-impl.csv should include header row:\n{body}"
    );
}

#[test]
fn summarize_stage_writes_executive_summary() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture.prepare(StageFixtureSet::Assess).expect("prepare");

    summarize_from_cache(fixture.ctx(), &url_only_options(), &PipelineFixture::ui())
        .expect("summarize stage");

    let summary_path = fixture.output_dir().join("summary.md");
    assert!(
        summary_path.is_file(),
        "missing summary.md at {}",
        summary_path.display()
    );
    let summary = fs::read_to_string(&summary_path).expect("read summary");
    assert!(
        summary.contains("| `url` |"),
        "summary should list url crate:\n{summary}"
    );
}

#[test]
fn fingerprint_validation_detects_stale_rustdoc_content() {
    let mut fixture = PipelineFixture::new().expect("fixture setup");
    fixture
        .prepare(StageFixtureSet::Inventory)
        .expect("prepare");

    let url_key = CacheKey::impl_dep("url");
    let build: BuildArtifact = read_json(&fixture.cache().build_artifact(&url_key)).unwrap();
    let rustdoc_path =
        elicit_doc::resolve_rustdoc_json_path(fixture.cache(), &url_key, &build.rustdoc_json);
    let inputs = fixture.build_inputs(&url_key).expect("resolve inputs");

    assert!(
        matches!(
            validate_build_cache(&inputs, &rustdoc_path, build.fingerprint.as_ref()),
            CacheStatus::Valid(_)
        ),
        "fresh build should validate"
    );

    fixture
        .write_rustdoc("url", "Changed")
        .expect("rewrite rustdoc with different type name");
    std::fs::copy(
        fixture.workspace().join("target/doc/url.json"),
        &rustdoc_path,
    )
    .expect("copy changed rustdoc into cache");

    assert!(
        matches!(
            validate_build_cache(&inputs, &rustdoc_path, build.fingerprint.as_ref()),
            CacheStatus::Stale { .. }
        ),
        "modified rustdoc JSON should invalidate fingerprint"
    );

    let inventory_path = fixture.cache().inventory_artifact(&url_key);
    let cached = read_inventory_cache(&inventory_path).unwrap();
    assert!(
        matches!(
            validate_inventory_cache(&inputs, &rustdoc_path, Some(&cached.fingerprint)),
            CacheStatus::Stale { .. }
        ),
        "stale rustdoc should invalidate inventory cache fingerprint"
    );
}
