//! Regression tests for pipeline stage option filtering (offline, no fixture I/O).

use elicit_doc::testing::{
    crate_selected, full_run, shadow_pair_selected, should_write_impl_gaps,
    should_write_shadow_gaps,
};
use elicit_doc::{ReportKind, StageOptions};

fn options_with_crate(name: &str) -> StageOptions {
    StageOptions {
        force: false,
        only_crate: Some(name.to_string()),
        kind: None,
        include_nightly: false,
    }
}

#[test]
fn crate_selected_matches_exact_name_or_all() {
    let all = StageOptions::default();
    assert!(crate_selected(&all, "url"));
    assert!(crate_selected(&all, "elicitation"));

    let url_only = options_with_crate("url");
    assert!(crate_selected(&url_only, "url"));
    assert!(!crate_selected(&url_only, "elicitation"));
}

#[test]
fn shadow_pair_selected_matches_target_or_shadow_crate() {
    let chrono_only = options_with_crate("chrono");
    assert!(shadow_pair_selected(
        &chrono_only,
        "chrono",
        "elicit_chrono"
    ));
    assert!(!shadow_pair_selected(
        &chrono_only,
        "reqwest",
        "elicit_reqwest"
    ));

    let shadow_only = options_with_crate("elicit_chrono");
    assert!(shadow_pair_selected(
        &shadow_only,
        "chrono",
        "elicit_chrono"
    ));
}

#[test]
fn full_run_requires_unscoped_only_crate() {
    assert!(full_run(&StageOptions::default()));
    assert!(!full_run(&options_with_crate("url")));
}

#[test]
fn gap_csv_writes_only_on_full_run() {
    let scoped = options_with_crate("url");
    assert!(!should_write_impl_gaps(&scoped));
    assert!(!should_write_shadow_gaps(&scoped));

    let full = StageOptions {
        only_crate: None,
        kind: Some(ReportKind::Impls),
        ..Default::default()
    };
    assert!(should_write_impl_gaps(&full));
    assert!(
        should_write_shadow_gaps(&full),
        "gap write flags depend on full_run, not ReportKind"
    );

    let full_both = StageOptions::default();
    assert!(should_write_impl_gaps(&full_both));
    assert!(should_write_shadow_gaps(&full_both));
}
