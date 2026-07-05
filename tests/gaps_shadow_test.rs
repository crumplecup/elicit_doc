//! Regression tests for shadow gap classification (`gaps::shadow`).

use elicit_doc::{
    ImplStatus, ItemKind, ShadowCoverageKind, ShadowGapKind, ShadowReport, ShadowRow, ShadowStatus,
    assess_shadow_row, build_shadow_gaps,
};

#[test]
fn emits_shadow_verification_gap_for_matched_but_incomplete_shadow_type() {
    let report = ShadowReport {
        target_crate: "reqwest".to_string(),
        target_version: "1.0.0".to_string(),
        shadow_crate: "elicit_reqwest".to_string(),
        shadow_version: "1.0.0".to_string(),
        rows: vec![ShadowRow {
            item_path: "reqwest::Client".to_string(),
            item_kind: ItemKind::Struct,
            status: ShadowStatus::Covered,
            shadow_item: "elicit_reqwest::Client".to_string(),
            drift_confidence: String::new(),
            shadow_elicit_impl: ImplStatus::Missing.to_string(),
            shadow_can_be_direct: "true".to_string(),
            shadow_missing_external_traits: String::new(),
            shadow_missing_our_traits: String::new(),
            notes: String::new(),
        }],
        covered_count: 1,
        missing_count: 0,
        extra_count: 0,
        drifted_count: 0,
        coverage_pct: 100.0,
        verification_gap_count: 1,
        method_coverage: Vec::new(),
        missing_type_methods: Vec::new(),
        trait_coverage: Vec::new(),
    };

    let gaps_result = build_shadow_gaps(&[("reqwest", "elicit_reqwest", &report)]);
    assert!(
        gaps_result.is_ok(),
        "shadow gaps should build: {gaps_result:?}"
    );
    let gaps = gaps_result.unwrap_or_default();
    let verification = gaps
        .iter()
        .find(|g| g.gap_kind == ShadowGapKind::ShadowVerificationGap)
        .cloned();
    assert!(verification.is_some(), "expected verification gap");
    let verification = verification.unwrap_or_else(|| unreachable!());

    assert_eq!(verification.item_path, "reqwest::Client");
    assert_eq!(verification.matched_shadow_item, "elicit_reqwest::Client");
}

#[test]
fn classifies_shadow_extras_between_stale_and_infrastructure() {
    let stale = ShadowRow {
        item_path: "elicit_reqwest::workflow::FetchResult".to_string(),
        item_kind: ItemKind::Struct,
        status: ShadowStatus::Extra,
        shadow_item: String::new(),
        drift_confidence: String::new(),
        shadow_elicit_impl: String::new(),
        shadow_can_be_direct: String::new(),
        shadow_missing_external_traits: String::new(),
        shadow_missing_our_traits: String::new(),
        notes: String::new(),
    };
    let infra = ShadowRow {
        item_path: "elicit_reqwest::client::GetParams".to_string(),
        item_kind: ItemKind::Struct,
        status: ShadowStatus::Extra,
        shadow_item: String::new(),
        drift_confidence: String::new(),
        shadow_elicit_impl: String::new(),
        shadow_can_be_direct: String::new(),
        shadow_missing_external_traits: String::new(),
        shadow_missing_our_traits: String::new(),
        notes: String::new(),
    };

    let stale_assessment = assess_shadow_row(&stale);
    let infra_assessment = assess_shadow_row(&infra);
    assert_eq!(
        stale_assessment.coverage_kind,
        ShadowCoverageKind::PossiblyStale
    );
    assert_eq!(
        infra_assessment.coverage_kind,
        ShadowCoverageKind::InfrastructureExtra
    );
}
