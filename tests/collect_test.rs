//! Regression tests for the collect layer (inventory extraction, trenchcoat pairs, prereqs).

use std::collections::HashSet;
use std::fs;

use elicit_doc::testing::{
    collect_trenchcoat_pairs_from_crate, extract_items, foreign_reexport_rustdoc_crate,
    foreign_where_predicate_rustdoc_crate, format_dep_probe_dependency,
    same_crate_reexport_alias_rustdoc_crate, sealed_non_reachable_rustdoc_crate,
    trenchcoat_build_raw_rustdoc_crate, write_rustdoc_crate_json,
};
use elicit_doc::{
    DepBuildConfig, ItemKind, TraitPrereqs, collect_proof_harness, parse_rustdoc_json,
};

#[test]
fn extract_items_includes_public_foreign_reexports() {
    let krate = foreign_reexport_rustdoc_crate();
    let items = extract_items(&krate, "reqwest", false);
    assert!(
        items
            .iter()
            .any(|item| item.path_str() == "http::header::HeaderName"),
        "expected foreign reexport to be inventoried: {items:#?}"
    );
}

#[test]
fn extract_items_includes_foreign_types_from_public_where_predicates() {
    let krate = foreign_where_predicate_rustdoc_crate();
    let items = extract_items(&krate, "reqwest", false);
    assert!(
        items
            .iter()
            .any(|item| item.path_str() == "http::header::name::HeaderName"),
        "expected foreign where-predicate type to be inventoried: {items:#?}"
    );
}

#[test]
fn extract_items_prefers_public_same_crate_reexport_alias() {
    let krate = same_crate_reexport_alias_rustdoc_crate();
    let items = extract_items(&krate, "reqwest", false);
    assert!(
        items
            .iter()
            .any(|item| item.path_str() == "reqwest::Client"),
        "expected public alias to be inventoried: {items:#?}"
    );
    assert!(
        items
            .iter()
            .all(|item| item.path_str() != "reqwest::async_impl::client::Client"),
        "expected internal canonical path to be suppressed: {items:#?}"
    );
}

#[test]
fn extract_items_skips_non_publicly_reachable_canonical_paths() {
    let krate = sealed_non_reachable_rustdoc_crate();
    let items = extract_items(&krate, "reqwest", false);
    assert!(
        items
            .iter()
            .all(|item| item.path_str() != "reqwest::connect::sealed::Conn"),
        "expected non-publicly-reachable canonical path to be skipped: {items:#?}"
    );
}

#[test]
fn collect_trenchcoat_pairs_detects_public_build_raw_wrapper_methods() {
    let krate = trenchcoat_build_raw_rustdoc_crate();
    let pairs = collect_trenchcoat_pairs_from_crate(&krate);
    assert_eq!(
        pairs,
        vec![(
            "reqwest::Proxy".to_string(),
            "elicitation::ReqwestProxy".to_string(),
        )]
    );
}

#[test]
fn dep_probe_manifest_records_member_dependency_features() {
    let config = DepBuildConfig {
        activated_features: vec!["full".to_string()],
        uses_default_features: true,
    };
    let line = format_dep_probe_dependency("tower", "0.5.3", &config);
    assert!(line.contains("features = [\"full\"]"));
    assert!(line.contains("version = \"=0.5.3\""));
}

#[test]
fn trait_prereqs_can_be_direct_requires_external_traits() {
    let ready = TraitPrereqs {
        serialize: true,
        deserialize: true,
        json_schema: true,
        ..TraitPrereqs::default()
    };
    assert!(ready.can_be_direct());

    let blocked = TraitPrereqs {
        serialize: true,
        deserialize: false,
        json_schema: true,
        ..TraitPrereqs::default()
    };
    assert!(!blocked.can_be_direct());
}

#[test]
fn trait_prereqs_merge_combines_fields_with_or() {
    let mut base = TraitPrereqs {
        serialize: false,
        elicitation_trait: true,
        ..TraitPrereqs::default()
    };
    base.merge(&TraitPrereqs {
        serialize: true,
        elicitation_trait: false,
        elicit_spec: true,
        ..TraitPrereqs::default()
    });
    assert!(base.serialize);
    assert!(base.elicitation_trait);
    assert!(base.elicit_spec);
}

#[test]
fn trait_prereqs_missing_our_traits_lists_only_absent_traits() {
    let partial = TraitPrereqs {
        elicitation_trait: true,
        elicit_introspect: true,
        ..TraitPrereqs::default()
    };
    let missing = partial.missing_our_traits();
    assert!(missing.contains(&"ElicitSpec"));
    assert!(missing.contains(&"ElicitPromptTree"));
    assert!(missing.contains(&"ToCodeLiteral"));
    assert!(!missing.contains(&"Elicitation"));
    assert!(!missing.contains(&"ElicitIntrospect"));
}

#[test]
fn trait_prereqs_external_blockers_absent_annotates_missing_traits() {
    let partial = TraitPrereqs {
        serialize: true,
        ..TraitPrereqs::default()
    };
    let blockers = partial.external_blockers_absent();
    assert_eq!(
        blockers,
        vec![
            "Deserialize(absent)".to_string(),
            "JsonSchema(absent)".to_string(),
        ]
    );
}

#[test]
fn parse_rustdoc_json_round_trips_synthetic_crate() {
    let krate = same_crate_reexport_alias_rustdoc_crate();
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("reqwest.json");
    write_rustdoc_crate_json(&path, &krate).expect("write json");

    let inventory = parse_rustdoc_json(&path, "reqwest", false).expect("parse");
    assert_eq!(inventory.crate_name, "reqwest");
    assert_eq!(inventory.crate_version, "1.0.0");
    assert!(
        inventory
            .items
            .iter()
            .any(|item| item.path_str() == "reqwest::Client"),
        "parse_rustdoc_json should preserve public reexport alias: {:#?}",
        inventory.items
    );
}

#[test]
fn collect_proof_harness_parses_non_empty_and_kani_contains() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("proofs.rs");
    fs::write(
        &path,
        r"
            assert_proofs_non_empty::<Widget>();
            assert_kani_contains::<Outer, Inner>();
        ",
    )
    .expect("write harness");

    let harness = collect_proof_harness(&path).expect("scan harness");
    assert!(harness.non_empty_types.contains("Widget"));
    assert_eq!(
        harness.composition_pairs,
        vec![("Outer".to_string(), "Inner".to_string())]
    );
}

#[test]
fn collect_proof_harness_handles_nested_generics_in_turbofish() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("proofs.rs");
    fs::write(
        &path,
        "assert_proofs_non_empty::<HashMap<String, Vec<bool>>>();\n",
    )
    .expect("write harness");

    let harness = collect_proof_harness(&path).expect("scan harness");
    assert!(
        harness
            .non_empty_types
            .contains("HashMap<String, Vec<bool>>"),
        "got {:?}",
        harness.non_empty_types
    );
}

#[test]
fn extract_items_prefix_match_accepts_crate_family() {
    let krate = same_crate_reexport_alias_rustdoc_crate();
    let exact = extract_items(&krate, "reqwest", false);
    let prefix = extract_items(&krate, "req", true);
    assert_eq!(
        exact.len(),
        prefix.len(),
        "prefix_match should not drop reqwest items for this fixture"
    );
    let paths: HashSet<_> = exact.iter().map(|i| i.path_str()).collect();
    assert!(paths.contains("reqwest::Client"));
}

#[test]
fn extract_items_classifies_inventoried_foreign_struct_kind() {
    let krate = foreign_where_predicate_rustdoc_crate();
    let items = extract_items(&krate, "reqwest", false);
    let header_name = items
        .iter()
        .find(|item| item.path_str() == "http::header::name::HeaderName")
        .expect("foreign struct from where predicate");
    assert_eq!(header_name.kind, ItemKind::Struct);
}
