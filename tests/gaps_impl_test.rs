//! Regression tests for impl gap classification (`gaps::impl`).

use std::collections::HashMap;

use elicit_doc::{
    ImplCoverageEntry, ImplCoverageReport, ImplGapKind, ImplRowKind, ImplStatus, ItemKind,
    TestStatus, TraitPrereqs, TypeFeatureProbe, WrapperCoverage, assess_impl_entry,
    build_impl_gaps,
};

fn impl_report_for(prereqs: TraitPrereqs) -> ImplCoverageReport {
    ImplCoverageReport {
        source_crate: "reqwest".to_string(),
        source_version: "1.0.0".to_string(),
        entries: vec![ImplCoverageEntry {
            type_path: "reqwest::Client".to_string(),
            type_kind: ItemKind::Struct,
            is_generic: false,
            lifetime_params: Vec::new(),
            type_params: Vec::new(),
            elicit_impl: ImplStatus::Missing,
            proof_test: TestStatus::Missing,
            composition_test: TestStatus::Missing,
            prereqs,
            notes: String::new(),
        }],
        complete_count: 0,
        missing_impl_count: 1,
        missing_test_count: 1,
        flagged_concrete_count: 0,
    }
}

#[test]
fn skips_orphan_blocked_everything_but_types() {
    let report = impl_report_for(TraitPrereqs {
        serialize: false,
        deserialize: false,
        json_schema: false,
        elicitation_trait: true,
        elicit_introspect: true,
        elicit_spec: true,
        elicit_prompt_tree: true,
        to_code_literal: true,
    });

    let gaps = build_impl_gaps(&[("reqwest", &report)], &HashMap::new(), &HashMap::new());
    assert!(gaps.is_empty());
}

#[test]
fn flags_missing_our_traits_even_when_direct_impl_is_blocked() {
    let report = impl_report_for(TraitPrereqs {
        serialize: false,
        deserialize: false,
        json_schema: false,
        elicitation_trait: true,
        elicit_introspect: false,
        elicit_spec: true,
        elicit_prompt_tree: false,
        to_code_literal: true,
    });

    let gaps = build_impl_gaps(&[("reqwest", &report)], &HashMap::new(), &HashMap::new());
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].gap_kind, ImplGapKind::MissingOurTraits);
    assert_eq!(
        gaps[0].missing_our_traits,
        "ElicitIntrospect;ElicitPromptTree"
    );
    assert!(gaps[0].blocked_by_orphan_rule);
    assert!(!gaps[0].can_be_direct);
}

#[test]
fn lifetime_bound_types_only_flag_implementable_trait_gaps() {
    let report = ImplCoverageReport {
        source_crate: "georaster".to_string(),
        source_version: "1.0.0".to_string(),
        entries: vec![ImplCoverageEntry {
            type_path: "georaster::geotiff::Pixels".to_string(),
            type_kind: ItemKind::Struct,
            is_generic: true,
            lifetime_params: vec!["'a".to_string()],
            type_params: vec!["R".to_string()],
            elicit_impl: ImplStatus::Missing,
            proof_test: TestStatus::Missing,
            composition_test: TestStatus::Missing,
            prereqs: TraitPrereqs {
                serialize: true,
                deserialize: true,
                json_schema: true,
                elicitation_trait: false,
                elicit_introspect: false,
                elicit_spec: false,
                elicit_prompt_tree: true,
                to_code_literal: true,
            },
            notes: String::new(),
        }],
        complete_count: 0,
        missing_impl_count: 1,
        missing_test_count: 1,
        flagged_concrete_count: 0,
    };

    let gaps = build_impl_gaps(&[("georaster", &report)], &HashMap::new(), &HashMap::new());
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].gap_kind, ImplGapKind::MissingOurTraits);
    assert_eq!(gaps[0].missing_our_traits, "ElicitSpec");
    assert!(!gaps[0].can_be_direct);
    assert!(!gaps[0].blocked_by_orphan_rule);
    assert!(!gaps[0].elicit_complete_gap);
}

#[test]
fn flags_ready_for_elicit_complete_when_direct_impl_is_legal() {
    let report = impl_report_for(TraitPrereqs {
        serialize: true,
        deserialize: true,
        json_schema: true,
        elicitation_trait: true,
        elicit_introspect: true,
        elicit_spec: true,
        elicit_prompt_tree: true,
        to_code_literal: true,
    });

    let gaps = build_impl_gaps(&[("reqwest", &report)], &HashMap::new(), &HashMap::new());
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].gap_kind, ImplGapKind::ReadyForElicitComplete);
    assert!(gaps[0].can_be_direct);
    assert!(gaps[0].elicit_complete_gap);
}

#[test]
fn flags_feature_gated_external_only_when_probe_unlocks_direct_impl() {
    let report = impl_report_for(TraitPrereqs {
        serialize: false,
        deserialize: false,
        json_schema: false,
        elicitation_trait: true,
        elicit_introspect: false,
        elicit_spec: true,
        elicit_prompt_tree: false,
        to_code_literal: true,
    });

    let mut probe_for_crate = HashMap::new();
    probe_for_crate.insert(
        "reqwest::Client".to_string(),
        TypeFeatureProbe {
            feature_crate: "reqwest".to_string(),
            candidate_unlock_features: vec!["json".to_string()],
            probed_prereqs: Some(TraitPrereqs {
                serialize: true,
                deserialize: true,
                json_schema: true,
                elicitation_trait: true,
                elicit_introspect: false,
                elicit_spec: true,
                elicit_prompt_tree: false,
                to_code_literal: true,
            }),
        },
    );
    let mut type_probes = HashMap::new();
    type_probes.insert("reqwest".to_string(), probe_for_crate);

    let gaps = build_impl_gaps(&[("reqwest", &report)], &type_probes, &HashMap::new());
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].gap_kind, ImplGapKind::MissingOurTraits);
    assert!(gaps[0].feature_gated_external);
    assert!(!gaps[0].blocked_by_orphan_rule);
    assert_eq!(gaps[0].feature_owner_crate, "reqwest");
    assert_eq!(gaps[0].candidate_unlock_features, "json");
}

#[test]
fn marks_everything_but_rows_as_externally_blocked_not_gap() {
    let report = impl_report_for(TraitPrereqs {
        serialize: false,
        deserialize: false,
        json_schema: false,
        elicitation_trait: true,
        elicit_introspect: true,
        elicit_spec: true,
        elicit_prompt_tree: true,
        to_code_literal: true,
    });

    let assessment = assess_impl_entry("reqwest", &report.entries[0], None, None);
    assert_eq!(assessment.row_kind, ImplRowKind::ExternallyBlocked);
    assert!(assessment.primary_gap_kind.is_none());
    assert!(assessment.blocked_by_orphan_rule);
    assert!(assessment.action.contains("everything-but complete"));
}

#[test]
fn feature_gated_foreign_types_point_to_owner_crate() {
    let report = ImplCoverageReport {
        source_crate: "reqwest".to_string(),
        source_version: "1.0.0".to_string(),
        entries: vec![ImplCoverageEntry {
            type_path: "http::header::value::HeaderValue".to_string(),
            type_kind: ItemKind::Struct,
            is_generic: false,
            lifetime_params: Vec::new(),
            type_params: Vec::new(),
            elicit_impl: ImplStatus::Missing,
            proof_test: TestStatus::Missing,
            composition_test: TestStatus::Missing,
            prereqs: TraitPrereqs {
                serialize: false,
                deserialize: false,
                json_schema: false,
                elicitation_trait: true,
                elicit_introspect: true,
                elicit_spec: true,
                elicit_prompt_tree: true,
                to_code_literal: true,
            },
            notes: String::new(),
        }],
        complete_count: 0,
        missing_impl_count: 1,
        missing_test_count: 1,
        flagged_concrete_count: 0,
    };
    let mut probe_for_crate = HashMap::new();
    probe_for_crate.insert(
        "http::header::value::HeaderValue".to_string(),
        TypeFeatureProbe {
            feature_crate: "reqwest".to_string(),
            candidate_unlock_features: vec!["json".to_string()],
            probed_prereqs: Some(TraitPrereqs {
                serialize: true,
                deserialize: true,
                json_schema: true,
                elicitation_trait: true,
                elicit_introspect: true,
                elicit_spec: true,
                elicit_prompt_tree: true,
                to_code_literal: true,
            }),
        },
    );
    let mut type_probes = HashMap::new();
    type_probes.insert("reqwest".to_string(), probe_for_crate);

    let assessment = assess_impl_entry(
        "reqwest",
        &report.entries[0],
        type_probes
            .get("reqwest")
            .and_then(|probes| probes.get("http::header::value::HeaderValue")),
        None,
    );

    assert_eq!(assessment.row_kind, ImplRowKind::FeatureGatedExternal);
    assert_eq!(assessment.feature_owner_crate, "reqwest");
    assert!(assessment.action.contains("`reqwest` features"));
}

#[test]
fn wrapper_elicit_complete_counts_as_effective_coverage() {
    let report = impl_report_for(TraitPrereqs {
        serialize: false,
        deserialize: false,
        json_schema: false,
        elicitation_trait: false,
        elicit_introspect: false,
        elicit_spec: false,
        elicit_prompt_tree: false,
        to_code_literal: false,
    });
    let mut wrappers = HashMap::new();
    wrappers.insert(
        "reqwest::Client".to_string(),
        vec![WrapperCoverage {
            wrapper_path: "elicitation::ReqwestClientCoat".to_string(),
            wrapper_elicit_complete: true,
            wrapper_prereqs: TraitPrereqs {
                serialize: true,
                deserialize: true,
                json_schema: true,
                elicitation_trait: true,
                elicit_introspect: true,
                elicit_spec: true,
                elicit_prompt_tree: true,
                to_code_literal: true,
            },
        }],
    );

    let gaps = build_impl_gaps(&[("reqwest", &report)], &HashMap::new(), &wrappers);
    assert!(gaps.is_empty());

    let assessment = assess_impl_entry(
        "reqwest",
        &report.entries[0],
        None,
        wrappers.get("reqwest::Client").map(Vec::as_slice),
    );
    assert_eq!(assessment.row_kind, ImplRowKind::Covered);
    assert!(assessment.covered_indirectly);
    assert_eq!(assessment.coverage_provider, "wrapper");
    assert_eq!(assessment.wrapper_paths, "elicitation::ReqwestClientCoat");
}
