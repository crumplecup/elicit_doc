//! Shared helpers for shadow report regression tests.

use std::collections::{BTreeSet, HashMap, HashSet};

use elicit_doc::{
    ElicitCompleteSet, Inventory, Item, ItemKind, ShadowBuildMaps, ShadowReport, ShadowRow,
    TraitPrereqs,
};

pub fn item(crate_name: &str, kind: ItemKind, name: &str) -> Item {
    Item {
        path: vec![crate_name.to_string(), name.to_string()],
        kind,
        name: name.to_string(),
        is_generic: false,
        lifetime_params: Vec::new(),
        type_params: Vec::new(),
        alias_target: None,
        is_unstable: false,
    }
}

pub fn inventory(crate_name: &str, items: Vec<Item>) -> Inventory {
    Inventory {
        crate_name: crate_name.to_string(),
        crate_version: "1.0.0".to_string(),
        items,
    }
}

pub fn empty_maps<'a>(
    target_methods: &'a HashMap<String, BTreeSet<String>>,
    shadow_methods: &'a HashMap<String, BTreeSet<String>>,
    target_trait_impls: &'a HashMap<String, BTreeSet<String>>,
    shadow_trait_impls: &'a HashMap<String, BTreeSet<String>>,
) -> ShadowBuildMaps<'a> {
    ShadowBuildMaps {
        target_methods,
        shadow_methods,
        target_trait_impls,
        shadow_trait_impls,
    }
}

pub fn complete_for(paths: &[&str]) -> ElicitCompleteSet {
    ElicitCompleteSet {
        concrete: paths.iter().map(|p| (*p).to_string()).collect(),
        factory: HashSet::new(),
    }
}

pub fn prereqs_all_present(path: &str) -> (String, TraitPrereqs) {
    (
        path.to_string(),
        TraitPrereqs {
            serialize: true,
            deserialize: true,
            json_schema: true,
            elicitation_trait: true,
            elicit_introspect: true,
            elicit_spec: true,
            elicit_prompt_tree: true,
            to_code_literal: true,
        },
    )
}

pub fn row_by_path<'a>(report: &'a ShadowReport, path: &str) -> Option<&'a ShadowRow> {
    report.rows.iter().find(|row| row.item_path == path)
}
