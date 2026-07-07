//! Shared helpers for shadow report regression tests.

use std::collections::{BTreeSet, HashMap, HashSet};

use elicit_doc::{
    ElicitCompleteSet, Inventory, Item, ItemBuilder, ItemKind, ShadowBuildMaps, ShadowReport,
    ShadowRow, TraitPrereqs, TraitPrereqsBuilder,
};

pub fn item(crate_name: &str, kind: ItemKind, name: &str) -> miette::Result<Item> {
    let mut builder = ItemBuilder::default();
    builder
        .path(vec![crate_name.to_string(), name.to_string()])
        .kind(kind)
        .name(name.to_string())
        .is_generic(false)
        .lifetime_params(Vec::new())
        .type_params(Vec::new());
    builder
        .build()
        .map_err(|err| miette::miette!("valid test item: {err}"))
}

pub fn inventory(crate_name: &str, items: Vec<Item>) -> Inventory {
    Inventory::new(
        crate_name.to_string(),
        "1.0.0".to_string(),
        items,
    )
}

pub fn empty_maps<'a>(
    target_methods: &'a HashMap<String, BTreeSet<String>>,
    shadow_methods: &'a HashMap<String, BTreeSet<String>>,
    target_trait_impls: &'a HashMap<String, BTreeSet<String>>,
    shadow_trait_impls: &'a HashMap<String, BTreeSet<String>>,
) -> ShadowBuildMaps<'a> {
    ShadowBuildMaps::new(
        target_methods,
        shadow_methods,
        target_trait_impls,
        shadow_trait_impls,
    )
}

pub fn complete_for(paths: &[&str]) -> ElicitCompleteSet {
    ElicitCompleteSet::new(
        paths.iter().map(|p| (*p).to_string()).collect(),
        HashSet::new(),
    )
}

pub fn prereqs_all_present(path: &str) -> miette::Result<(String, TraitPrereqs)> {
    let mut builder = TraitPrereqsBuilder::default();
    builder.serialize(true);
    builder.deserialize(true);
    builder.json_schema(true);
    builder.elicitation_trait(true);
    builder.elicit_introspect(true);
    builder.elicit_spec(true);
    builder.elicit_prompt_tree(true);
    builder.to_code_literal(true);
    builder
        .build()
        .map(|prereqs| (path.to_string(), prereqs))
        .map_err(|err| miette::miette!("valid TraitPrereqs: {err}"))
}

pub fn row_by_path<'a>(report: &'a ShadowReport, path: &str) -> Option<&'a ShadowRow> {
    report.rows().iter().find(|row| row.item_path() == path)
}

pub fn require_row<'a>(report: &'a ShadowReport, path: &str) -> miette::Result<&'a ShadowRow> {
    row_by_path(report, path).ok_or_else(|| miette::miette!("missing shadow row: {path}"))
}
