/// Regression test: collect_trait_impl_map must use public reexport paths (e.g.
/// "chrono::Datelike") not internal canonical paths (e.g. "chrono::traits::Datelike").
/// These tests require the cached chrono rustdoc JSON from `just stage-build`.
mod support;

use elicit_doc::{
    ShadowBuildMaps, ShadowReport, build_shadow_report, collect_trait_impl_map,
    collect_type_methods, load_cached_inventory,
};

const CHRONO_TARGET_RUSTDOC: &str = "verif/cache/rustdocs/shadow-dep-elicit_chrono-chrono.json";
const CHRONO_SHADOW_RUSTDOC: &str = "verif/cache/rustdocs/member-elicit_chrono.json";
const CHRONO_TARGET_INV: &str =
    "verif/cache/inventories/shadow-dep-elicit_chrono-chrono.inventory.json";
const CHRONO_SHADOW_INV: &str = "verif/cache/inventories/member-elicit_chrono.inventory.json";
const CHRONO_COMPLETE: &str = "verif/cache/extracts/member-elicit_chrono.complete.json";
const CHRONO_PREREQS: &str = "verif/cache/extracts/member-elicit_chrono.prereqs.json";

fn cache_file(rel: &str) -> std::path::PathBuf {
    // Tests run from the repo root (where Cargo.toml lives).
    std::path::PathBuf::from(rel)
}

#[test]
#[ignore = "requires verif/cache artifacts from just stage-build"]
fn chrono_trait_impl_map_uses_public_paths() -> miette::Result<()> {
    let path = cache_file(CHRONO_TARGET_RUSTDOC);
    let map = support::library(collect_trait_impl_map(&path))?;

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

    let datelike_types = map
        .get("chrono::Datelike")
        .ok_or_else(|| miette::miette!("chrono::Datelike entry"))?;
    for expected in ["NaiveDate", "NaiveDateTime", "DateTime"] {
        assert!(
            datelike_types.contains(expected),
            "expected {expected} in chrono::Datelike implementors; got {datelike_types:?}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires verif/cache artifacts from just stage-build"]
fn chrono_shadow_report_has_trait_coverage() -> miette::Result<()> {
    let target_rustdoc = cache_file(CHRONO_TARGET_RUSTDOC);
    let shadow_rustdoc = cache_file(CHRONO_SHADOW_RUSTDOC);
    let target_inv_path = cache_file(CHRONO_TARGET_INV);
    let shadow_inv_path = cache_file(CHRONO_SHADOW_INV);
    let complete_path = cache_file(CHRONO_COMPLETE);
    let prereqs_path = cache_file(CHRONO_PREREQS);

    let target_inv = support::library(load_cached_inventory(&target_inv_path))?;
    let shadow_inv = support::library(load_cached_inventory(&shadow_inv_path))?;
    let shadow_complete = support::library(elicit_doc::read_json(&complete_path))?;
    let shadow_prereqs = support::library(elicit_doc::read_json(&prereqs_path))?;

    let target_methods = support::library(collect_type_methods(&target_rustdoc))?;
    let shadow_methods = support::library(collect_type_methods(&shadow_rustdoc))?;
    let target_trait_impls = support::library(collect_trait_impl_map(&target_rustdoc))?;
    let shadow_trait_impls = support::library(collect_trait_impl_map(&shadow_rustdoc))?;

    let report: ShadowReport = build_shadow_report(
        &target_inv,
        &shadow_inv,
        &shadow_complete,
        &shadow_prereqs,
        &ShadowBuildMaps::new(
            &target_methods,
            &shadow_methods,
            &target_trait_impls,
            &shadow_trait_impls,
        ),
    );

    assert!(
        !report.trait_coverage().is_empty(),
        "trait_coverage must be non-empty for chrono"
    );

    let datelike = report
        .trait_coverage()
        .iter()
        .find(|tc| tc.trait_path() == "chrono::Datelike")
        .ok_or_else(|| {
            miette::miette!(
                "expected chrono::Datelike in trait_coverage; got: {:?}",
                report
                    .trait_coverage()
                    .iter()
                    .map(|tc| tc.trait_path().as_str())
                    .collect::<Vec<_>>()
            )
        })?;
    assert!(
        !datelike.missing_on_shadow().is_empty() || !datelike.covered_on_shadow().is_empty(),
        "Datelike entry should have at least one type listed"
    );
    Ok(())
}
