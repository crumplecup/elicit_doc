//! Regression tests for the collect layer (inventory extraction, trenchcoat pairs, prereqs).

mod support;

use std::collections::HashSet;
use std::fs;

use elicit_doc::testing::{
    collect_trenchcoat_pairs_from_crate, extract_items, foreign_reexport_rustdoc_crate,
    foreign_where_predicate_rustdoc_crate, format_dep_probe_dependency,
    same_crate_reexport_alias_rustdoc_crate, sealed_non_reachable_rustdoc_crate,
    trenchcoat_build_raw_rustdoc_crate, write_rustdoc_crate_json,
};
use elicit_doc::{
    DepBuildConfig, ItemKind, TraitPrereqs, TraitPrereqsBuilder, collect_proof_harness,
    parse_rustdoc_json,
};

fn build_prereqs(configure: impl FnOnce(&mut TraitPrereqsBuilder)) -> miette::Result<TraitPrereqs> {
    let mut builder = TraitPrereqsBuilder::default();
    configure(&mut builder);
    builder
        .build()
        .map_err(|err| miette::miette!("valid TraitPrereqs: {err}"))
}

#[test]
fn extract_items_includes_public_foreign_reexports() -> miette::Result<()> {
    let krate = foreign_reexport_rustdoc_crate();
    let items = support::library(extract_items(&krate, "reqwest", false))?;
    assert!(
        items
            .iter()
            .any(|item| item.path_str() == "http::header::HeaderName"),
        "expected foreign reexport to be inventoried: {items:#?}"
    );
    Ok(())
}

#[test]
fn extract_items_includes_foreign_types_from_public_where_predicates() -> miette::Result<()> {
    let krate = foreign_where_predicate_rustdoc_crate();
    let items = support::library(extract_items(&krate, "reqwest", false))?;
    assert!(
        items
            .iter()
            .any(|item| item.path_str() == "http::header::name::HeaderName"),
        "expected foreign where-predicate type to be inventoried: {items:#?}"
    );
    Ok(())
}

#[test]
fn extract_items_prefers_public_same_crate_reexport_alias() -> miette::Result<()> {
    let krate = same_crate_reexport_alias_rustdoc_crate();
    let items = support::library(extract_items(&krate, "reqwest", false))?;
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
    Ok(())
}

#[test]
fn extract_items_skips_non_publicly_reachable_canonical_paths() -> miette::Result<()> {
    let krate = sealed_non_reachable_rustdoc_crate();
    let items = support::library(extract_items(&krate, "reqwest", false))?;
    assert!(
        items
            .iter()
            .all(|item| item.path_str() != "reqwest::connect::sealed::Conn"),
        "expected non-publicly-reachable canonical path to be skipped: {items:#?}"
    );
    Ok(())
}

#[test]
fn collect_trenchcoat_pairs_detects_public_build_raw_wrapper_methods() -> miette::Result<()> {
    let krate = trenchcoat_build_raw_rustdoc_crate();
    let pairs = collect_trenchcoat_pairs_from_crate(&krate);
    assert_eq!(
        pairs,
        vec![(
            "reqwest::Proxy".to_string(),
            "elicitation::ReqwestProxy".to_string(),
        )]
    );
    Ok(())
}

#[test]
fn dep_probe_manifest_records_member_dependency_features() -> miette::Result<()> {
    let config = DepBuildConfig::new(vec!["full".to_string()], true);
    let line = format_dep_probe_dependency("tower", "0.5.3", &config);
    assert!(line.contains("features = [\"full\"]"));
    assert!(line.contains("version = \"=0.5.3\""));
    Ok(())
}

#[test]
fn trait_prereqs_can_be_direct_requires_external_traits() -> miette::Result<()> {
    let ready = build_prereqs(|builder| {
        builder.serialize(true);
        builder.deserialize(true);
        builder.json_schema(true);
    })?;
    assert!(ready.can_be_direct());

    let blocked = build_prereqs(|builder| {
        builder.serialize(true);
        builder.deserialize(false);
        builder.json_schema(true);
    })?;
    assert!(!blocked.can_be_direct());
    Ok(())
}

#[test]
fn trait_prereqs_merge_combines_fields_with_or() -> miette::Result<()> {
    let mut base = build_prereqs(|builder| {
        builder.elicitation_trait(true);
    })?;
    base.merge(&build_prereqs(|builder| {
        builder.serialize(true);
        builder.elicit_spec(true);
    })?);
    assert!(*base.serialize());
    assert!(*base.elicitation_trait());
    assert!(*base.elicit_spec());
    Ok(())
}

#[test]
fn trait_prereqs_missing_our_traits_lists_only_absent_traits() -> miette::Result<()> {
    let partial = build_prereqs(|builder| {
        builder.elicitation_trait(true);
        builder.elicit_introspect(true);
    })?;
    let missing = partial.missing_our_traits();
    assert!(missing.contains(&"ElicitSpec"));
    assert!(missing.contains(&"ElicitPromptTree"));
    assert!(missing.contains(&"ToCodeLiteral"));
    assert!(!missing.contains(&"Elicitation"));
    assert!(!missing.contains(&"ElicitIntrospect"));
    Ok(())
}

#[test]
fn trait_prereqs_external_blockers_absent_annotates_missing_traits() -> miette::Result<()> {
    let partial = build_prereqs(|builder| {
        builder.serialize(true);
    })?;
    let blockers = partial.external_blockers_absent();
    assert_eq!(
        blockers,
        vec![
            "Deserialize(absent)".to_string(),
            "JsonSchema(absent)".to_string(),
        ]
    );
    Ok(())
}

#[test]
fn parse_rustdoc_json_round_trips_synthetic_crate() -> miette::Result<()> {
    let krate = same_crate_reexport_alias_rustdoc_crate();
    let dir = support::tempdir()?;
    let path = dir.path().join("reqwest.json");
    support::library(write_rustdoc_crate_json(&path, &krate))?;

    let inventory = support::library(parse_rustdoc_json(&path, "reqwest", false))?;
    assert_eq!(inventory.crate_name(), "reqwest");
    assert_eq!(inventory.crate_version(), "1.0.0");
    assert!(
        inventory
            .items()
            .iter()
            .any(|item| item.path_str() == "reqwest::Client"),
        "parse_rustdoc_json should preserve public reexport alias: {:#?}",
        inventory.items()
    );
    Ok(())
}

#[test]
fn collect_proof_harness_parses_non_empty_and_kani_contains() -> miette::Result<()> {
    let dir = support::tempdir()?;
    let path = dir.path().join("proofs.rs");
    support::io(fs::write(
        &path,
        r"
            assert_proofs_non_empty::<Widget>();
            assert_kani_contains::<Outer, Inner>();
        ",
    ))?;

    let harness = support::library(collect_proof_harness(&path))?;
    assert!(harness.non_empty_types().contains("Widget"));
    assert_eq!(
        harness.composition_pairs(),
        &[("Outer".to_string(), "Inner".to_string())]
    );
    Ok(())
}

#[test]
fn collect_proof_harness_handles_nested_generics_in_turbofish() -> miette::Result<()> {
    let dir = support::tempdir()?;
    let path = dir.path().join("proofs.rs");
    support::io(fs::write(
        &path,
        "assert_proofs_non_empty::<HashMap<String, Vec<bool>>>();\n",
    ))?;

    let harness = support::library(collect_proof_harness(&path))?;
    assert!(
        harness
            .non_empty_types()
            .contains("HashMap<String, Vec<bool>>"),
        "got {:?}",
        harness.non_empty_types()
    );
    Ok(())
}

#[test]
fn extract_items_prefix_match_accepts_crate_family() -> miette::Result<()> {
    let krate = same_crate_reexport_alias_rustdoc_crate();
    let exact = support::library(extract_items(&krate, "reqwest", false))?;
    let prefix = support::library(extract_items(&krate, "req", true))?;
    assert_eq!(
        exact.len(),
        prefix.len(),
        "prefix_match should not drop reqwest items for this fixture"
    );
    let paths: HashSet<_> = exact.iter().map(|i| i.path_str()).collect();
    assert!(paths.contains("reqwest::Client"));
    Ok(())
}

#[test]
fn extract_items_classifies_inventoried_foreign_struct_kind() -> miette::Result<()> {
    let krate = foreign_where_predicate_rustdoc_crate();
    let items = support::library(extract_items(&krate, "reqwest", false))?;
    let header_name = items
        .iter()
        .find(|item| item.path_str() == "http::header::name::HeaderName")
        .ok_or_else(|| miette::miette!("foreign struct from where predicate"))?;
    assert_eq!(*header_name.kind(), ItemKind::Struct);
    Ok(())
}
