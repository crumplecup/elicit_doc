//! Regression tests for shadow gap classification (`gaps::shadow`).

mod support;

use elicit_doc::{
    ImplStatus, ItemKind, ShadowCoverageKind, ShadowGapKind, ShadowReport, ShadowRow, ShadowStatus,
    assess_shadow_row, build_shadow_gaps,
};

fn shadow_row(
    item_path: &str,
    item_kind: ItemKind,
    status: ShadowStatus,
    shadow_item: &str,
    shadow_elicit_impl: &str,
    shadow_can_be_direct: &str,
    notes: &str,
) -> ShadowRow {
    ShadowRow::new(
        item_path.to_string(),
        item_kind,
        status,
        shadow_item.to_string(),
        String::new(),
        shadow_elicit_impl.to_string(),
        shadow_can_be_direct.to_string(),
        String::new(),
        String::new(),
        notes.to_string(),
    )
}

#[test]
fn emits_shadow_verification_gap_for_matched_but_incomplete_shadow_type() -> miette::Result<()> {
    let report = ShadowReport::new(
        "reqwest".to_string(),
        "1.0.0".to_string(),
        "elicit_reqwest".to_string(),
        "1.0.0".to_string(),
        vec![shadow_row(
            "reqwest::Client",
            ItemKind::Struct,
            ShadowStatus::Covered,
            "elicit_reqwest::Client",
            &ImplStatus::Missing.to_string(),
            "true",
            "",
        )],
        1,
        0,
        0,
        0,
        100.0,
        1,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );

    let gaps = support::library(build_shadow_gaps(&[("reqwest", "elicit_reqwest", &report)]))?;
    let verification = gaps
        .iter()
        .find(|g| *g.gap_kind() == ShadowGapKind::ShadowVerificationGap)
        .ok_or_else(|| miette::miette!("expected verification gap"))?;

    assert_eq!(verification.item_path(), "reqwest::Client");
    assert_eq!(
        verification.matched_shadow_item(),
        "elicit_reqwest::Client"
    );
    Ok(())
}

#[test]
fn classifies_shadow_extras_between_stale_and_infrastructure() -> miette::Result<()> {
    let stale = shadow_row(
        "elicit_reqwest::workflow::FetchResult",
        ItemKind::Struct,
        ShadowStatus::Extra,
        "",
        "",
        "",
        "",
    );
    let infra = shadow_row(
        "elicit_reqwest::client::GetParams",
        ItemKind::Struct,
        ShadowStatus::Extra,
        "",
        "",
        "",
        "",
    );

    let stale_assessment = assess_shadow_row(&stale);
    let infra_assessment = assess_shadow_row(&infra);
    assert_eq!(
        *stale_assessment.coverage_kind(),
        ShadowCoverageKind::PossiblyStale
    );
    assert_eq!(
        *infra_assessment.coverage_kind(),
        ShadowCoverageKind::InfrastructureExtra
    );
    Ok(())
}
