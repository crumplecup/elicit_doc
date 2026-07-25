/// Regression test: collect_trait_impl_map must use public reexport paths (e.g.
/// "chrono::Datelike") not internal canonical paths (e.g. "chrono::traits::Datelike").
/// These tests require the cached chrono rustdoc JSON from `just stage-build`.
use elicit_doc::{
    ShadowBuildMaps, ShadowReport, build_shadow_report, collect_trait_impl_map,
    collect_type_methods, load_cached_inventory,
};

const CHRONO_TARGET_RUSTDOC: &str =
    "cache/rustdocs/shadow-dep-elicit_chrono-chrono.json";
const CHRONO_SHADOW_RUSTDOC: &str = "cache/rustdocs/member-elicit_chrono.json";
const CHRONO_TARGET_INV: &str =
    "cache/inventories/shadow-dep-elicit_chrono-chrono.inventory.json";
const CHRONO_SHADOW_INV: &str = "cache/inventories/member-elicit_chrono.inventory.json";
const CHRONO_COMPLETE: &str = "cache/extracts/member-elicit_chrono.complete.json";
const CHRONO_PREREQS: &str = "cache/extracts/member-elicit_chrono.prereqs.json";

fn cache_file(rel: &str) -> std::path::PathBuf {
    let home = std::env::var("ELICIT_DOC_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|home| std::path::PathBuf::from(home).join(".elicit_doc"))
                .expect("HOME")
        });
    home.join("elicit_doc").join(rel)
}

#[test]
#[ignore = "requires pipeline cache artifacts from just stage-build (see ~/.elicit_doc/)"]
fn chrono_trait_impl_map_uses_public_paths() {
    let path = cache_file(CHRONO_TARGET_RUSTDOC);
    let map = collect_trait_impl_map(&path).expect("collect_trait_impl_map");

    // Must use the public re-export path, not the internal module path.
    assert!(
        map.contains_key("chrono::Datelike"),
        "expected chrono::Datelike; got keys: {:?}",
        map.keys()
            .filter(|k| k.starts_with("chrono"))
            .collect::<Vec<_>>()
    );
    assert!(
        !map.contains_key("chrono::traits::Datelike"),
        "should not contain internal path chrono::traits::Datelike"
    );

    let datelike_types = map.get("chrono::Datelike").unwrap();
    for expected in ["NaiveDate", "NaiveDateTime", "DateTime"] {
        assert!(
            datelike_types.contains(expected),
            "expected {expected} in chrono::Datelike implementors; got {datelike_types:?}"
        );
    }
}

#[test]
#[ignore = "requires pipeline cache artifacts from just stage-build (see ~/.elicit_doc/)"]
fn chrono_shadow_report_has_trait_coverage() {
    let target_rustdoc = cache_file(CHRONO_TARGET_RUSTDOC);
    let shadow_rustdoc = cache_file(CHRONO_SHADOW_RUSTDOC);
    let target_inv_path = cache_file(CHRONO_TARGET_INV);
    let shadow_inv_path = cache_file(CHRONO_SHADOW_INV);
    let complete_path = cache_file(CHRONO_COMPLETE);
    let prereqs_path = cache_file(CHRONO_PREREQS);

    let target_inv = load_cached_inventory(&target_inv_path).expect("target inventory");
    let shadow_inv = load_cached_inventory(&shadow_inv_path).expect("shadow inventory");
    let shadow_complete = elicit_doc::read_json(&complete_path).expect("complete");
    let shadow_prereqs = elicit_doc::read_json(&prereqs_path).expect("prereqs");

    let target_methods = collect_type_methods(&target_rustdoc).unwrap_or_default();
    let shadow_methods = collect_type_methods(&shadow_rustdoc).unwrap_or_default();
    let target_trait_impls = collect_trait_impl_map(&target_rustdoc).unwrap_or_default();
    let shadow_trait_impls = collect_trait_impl_map(&shadow_rustdoc).unwrap_or_default();

    let report: ShadowReport = build_shadow_report(
        &target_inv,
        &shadow_inv,
        &shadow_complete,
        &shadow_prereqs,
        &ShadowBuildMaps {
            target_methods: &target_methods,
            shadow_methods: &shadow_methods,
            target_trait_impls: &target_trait_impls,
            shadow_trait_impls: &shadow_trait_impls,
        },
    );

    assert!(
        !report.trait_coverage.is_empty(),
        "trait_coverage must be non-empty for chrono"
    );

    let datelike = report
        .trait_coverage
        .iter()
        .find(|tc| tc.trait_path == "chrono::Datelike");
    assert!(
        datelike.is_some(),
        "expected chrono::Datelike in trait_coverage; got: {:?}",
        report
            .trait_coverage
            .iter()
            .map(|tc| &tc.trait_path)
            .collect::<Vec<_>>()
    );

    let datelike = datelike.unwrap();
    assert!(
        !datelike.missing_on_shadow.is_empty() || !datelike.covered_on_shadow.is_empty(),
        "Datelike entry should have at least one type listed"
    );
}
