//! Regression tests for impl gap classification (`gaps::impl`).

mod report_helpers;

use std::collections::HashMap;

use elicit_doc::{
    ImplGapKind, ImplRowKind, ImplStatus, assess_impl_entry, build_impl_gaps,
    WrapperCoverage,
};

use report_helpers::{
    build_trait_prereqs, build_type_feature_probe, impl_entry, impl_entry_with_params,
    impl_report_for_crate,
};

fn all_our_traits(builder: &mut elicit_doc::TraitPrereqsBuilder) {
    builder.elicitation_trait(true);
    builder.elicit_introspect(true);
    builder.elicit_spec(true);
    builder.elicit_prompt_tree(true);
    builder.to_code_literal(true);
}

fn impl_report_for(prereqs: elicit_doc::TraitPrereqs) -> miette::Result<elicit_doc::ImplCoverageReport> {
    Ok(impl_report_for_crate(
        "reqwest",
        "1.0.0",
        vec![impl_entry("reqwest::Client", ImplStatus::Missing, prereqs)?],
    ))
}

#[test]
fn skips_orphan_blocked_everything_but_types() -> miette::Result<()> {
    let report = impl_report_for(build_trait_prereqs(all_our_traits)?)?;

    let gaps = build_impl_gaps(&[("reqwest", &report)], &HashMap::new(), &HashMap::new());
    assert!(gaps.is_empty());
    Ok(())
}

#[test]
fn flags_missing_our_traits_even_when_direct_impl_is_blocked() -> miette::Result<()> {
    let report = impl_report_for(build_trait_prereqs(|builder| {
        builder.elicitation_trait(true);
        builder.elicit_introspect(false);
        builder.elicit_spec(true);
        builder.elicit_prompt_tree(false);
        builder.to_code_literal(true);
    })?)?;

    let gaps = build_impl_gaps(&[("reqwest", &report)], &HashMap::new(), &HashMap::new());
    assert_eq!(gaps.len(), 1);
    assert_eq!(*gaps[0].gap_kind(), ImplGapKind::MissingOurTraits);
    assert_eq!(
        gaps[0].missing_our_traits(),
        "ElicitIntrospect;ElicitPromptTree"
    );
    assert!(*gaps[0].blocked_by_orphan_rule());
    assert!(!*gaps[0].can_be_direct());
    Ok(())
}

#[test]
fn lifetime_bound_types_only_flag_implementable_trait_gaps() -> miette::Result<()> {
    let report = impl_report_for_crate(
        "georaster",
        "1.0.0",
        vec![impl_entry_with_params(
            "georaster::geotiff::Pixels",
            ImplStatus::Missing,
            build_trait_prereqs(|builder| {
                builder.serialize(true);
                builder.deserialize(true);
                builder.json_schema(true);
                builder.elicit_prompt_tree(true);
                builder.to_code_literal(true);
            })?,
            &["'a"],
            &["R"],
        )?],
    );

    let gaps = build_impl_gaps(&[("georaster", &report)], &HashMap::new(), &HashMap::new());
    assert_eq!(gaps.len(), 1);
    assert_eq!(*gaps[0].gap_kind(), ImplGapKind::MissingOurTraits);
    assert_eq!(gaps[0].missing_our_traits(), "ElicitSpec");
    assert!(!*gaps[0].can_be_direct());
    assert!(!*gaps[0].blocked_by_orphan_rule());
    assert!(!*gaps[0].elicit_complete_gap());
    Ok(())
}

#[test]
fn flags_ready_for_elicit_complete_when_direct_impl_is_legal() -> miette::Result<()> {
    let report = impl_report_for(build_trait_prereqs(|builder| {
        builder.serialize(true);
        builder.deserialize(true);
        builder.json_schema(true);
        all_our_traits(builder);
    })?)?;

    let gaps = build_impl_gaps(&[("reqwest", &report)], &HashMap::new(), &HashMap::new());
    assert_eq!(gaps.len(), 1);
    assert_eq!(*gaps[0].gap_kind(), ImplGapKind::ReadyForElicitComplete);
    assert!(*gaps[0].can_be_direct());
    assert!(*gaps[0].elicit_complete_gap());
    Ok(())
}

#[test]
fn flags_feature_gated_external_only_when_probe_unlocks_direct_impl() -> miette::Result<()> {
    let report = impl_report_for(build_trait_prereqs(|builder| {
        builder.elicitation_trait(true);
        builder.elicit_introspect(false);
        builder.elicit_spec(true);
        builder.elicit_prompt_tree(false);
        builder.to_code_literal(true);
    })?)?;

    let probed_prereqs = build_trait_prereqs(|builder| {
        builder.serialize(true);
        builder.deserialize(true);
        builder.json_schema(true);
        builder.elicitation_trait(true);
        builder.elicit_introspect(false);
        builder.elicit_spec(true);
        builder.elicit_prompt_tree(false);
        builder.to_code_literal(true);
    })?;
    let mut probe_for_crate = HashMap::new();
    probe_for_crate.insert(
        "reqwest::Client".to_string(),
        build_type_feature_probe(|builder| {
            builder.feature_crate("reqwest".to_string());
            builder.candidate_unlock_features(vec!["json".to_string()]);
            builder.probed_prereqs(probed_prereqs);
        })?,
    );
    let mut type_probes = HashMap::new();
    type_probes.insert("reqwest".to_string(), probe_for_crate);

    let gaps = build_impl_gaps(&[("reqwest", &report)], &type_probes, &HashMap::new());
    assert_eq!(gaps.len(), 1);
    assert_eq!(*gaps[0].gap_kind(), ImplGapKind::MissingOurTraits);
    assert!(*gaps[0].feature_gated_external());
    assert!(!*gaps[0].blocked_by_orphan_rule());
    assert_eq!(gaps[0].feature_owner_crate(), "reqwest");
    assert_eq!(gaps[0].candidate_unlock_features(), "json");
    Ok(())
}

#[test]
fn marks_everything_but_rows_as_externally_blocked_not_gap() -> miette::Result<()> {
    let report = impl_report_for(build_trait_prereqs(all_our_traits)?)?;

    let assessment = assess_impl_entry("reqwest", &report.entries()[0], None, None);
    assert_eq!(*assessment.row_kind(), ImplRowKind::ExternallyBlocked);
    assert!(assessment.primary_gap_kind().is_none());
    assert!(*assessment.blocked_by_orphan_rule());
    assert!(assessment.action().contains("everything-but complete"));
    Ok(())
}

#[test]
fn feature_gated_foreign_types_point_to_owner_crate() -> miette::Result<()> {
    let report = impl_report_for_crate(
        "reqwest",
        "1.0.0",
        vec![impl_entry(
            "http::header::value::HeaderValue",
            ImplStatus::Missing,
            build_trait_prereqs(all_our_traits)?,
        )?],
    );
    let probed_prereqs = build_trait_prereqs(|builder| {
        builder.serialize(true);
        builder.deserialize(true);
        builder.json_schema(true);
        all_our_traits(builder);
    })?;
    let mut probe_for_crate = HashMap::new();
    probe_for_crate.insert(
        "http::header::value::HeaderValue".to_string(),
        build_type_feature_probe(|builder| {
            builder.feature_crate("reqwest".to_string());
            builder.candidate_unlock_features(vec!["json".to_string()]);
            builder.probed_prereqs(probed_prereqs);
        })?,
    );
    let mut type_probes = HashMap::new();
    type_probes.insert("reqwest".to_string(), probe_for_crate);

    let assessment = assess_impl_entry(
        "reqwest",
        &report.entries()[0],
        type_probes
            .get("reqwest")
            .and_then(|probes| probes.get("http::header::value::HeaderValue")),
        None,
    );

    assert_eq!(*assessment.row_kind(), ImplRowKind::FeatureGatedExternal);
    assert_eq!(assessment.feature_owner_crate(), "reqwest");
    assert!(assessment.action().contains("`reqwest` features"));
    Ok(())
}

#[test]
fn wrapper_elicit_complete_counts_as_effective_coverage() -> miette::Result<()> {
    let report = impl_report_for(elicit_doc::TraitPrereqs::default())?;
    let wrapper_prereqs = build_trait_prereqs(|builder| {
        builder.serialize(true);
        builder.deserialize(true);
        builder.json_schema(true);
        all_our_traits(builder);
    })?;
    let mut wrappers = HashMap::new();
    wrappers.insert(
        "reqwest::Client".to_string(),
        vec![WrapperCoverage::new(
            "elicitation::ReqwestClientCoat".to_string(),
            true,
            wrapper_prereqs,
        )],
    );

    let gaps = build_impl_gaps(&[("reqwest", &report)], &HashMap::new(), &wrappers);
    assert!(gaps.is_empty());

    let assessment = assess_impl_entry(
        "reqwest",
        &report.entries()[0],
        None,
        wrappers.get("reqwest::Client").map(Vec::as_slice),
    );
    assert_eq!(*assessment.row_kind(), ImplRowKind::Covered);
    assert!(*assessment.covered_indirectly());
    assert_eq!(assessment.coverage_provider(), "wrapper");
    assert_eq!(
        assessment.wrapper_paths(),
        "elicitation::ReqwestClientCoat"
    );
    Ok(())
}
