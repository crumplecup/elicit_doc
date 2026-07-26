//! Framework std trait coverage tests.

use std::collections::HashSet;

use elicit_doc::{
    FrameworkTraitStatus, Inventory, ItemKind, SkipMap, build_framework_gaps,
    build_framework_trait_report, merge_std_inventories,
};

fn sample_item(path: &str, name: &str) -> elicit_doc::Item {
    elicit_doc::Item {
        path: path.split("::").map(str::to_string).collect(),
        kind: ItemKind::Struct,
        name: name.to_string(),
        is_generic: false,
        lifetime_params: Vec::new(),
        type_params: Vec::new(),
        alias_target: None,
        is_unstable: false,
    }
}

fn sample_unstable_item(path: &str, name: &str) -> elicit_doc::Item {
    elicit_doc::Item {
        is_unstable: true,
        ..sample_item(path, name)
    }
}

#[test]
fn merge_std_inventories_dedupes_concrete_types() {
    let std_inv = Inventory {
        crate_name: "std".to_string(),
        crate_version: "1.0".to_string(),
        items: vec![sample_item("std::collections::HashMap", "HashMap")],
    };
    let core_inv = Inventory {
        crate_name: "core".to_string(),
        crate_version: "1.0".to_string(),
        items: vec![
            sample_item("core::fmt::Debug", "Debug"),
            sample_item("std::collections::HashMap", "HashMap"),
        ],
    };
    let merged = merge_std_inventories(&[std_inv, core_inv]);
    assert_eq!(merged.items.len(), 2);
}

#[test]
fn build_framework_trait_report_classifies_complete_missing_and_skipped() {
    let source = Inventory {
        crate_name: "std".to_string(),
        crate_version: "1.0".to_string(),
        items: vec![
            sample_item("std::primitive::i32", "i32"),
            sample_item("std::string::String", "String"),
            sample_item("core::fmt::Debug", "Debug"),
        ],
    };
    let impls: HashSet<String> = ["i32", "std::string::String"]
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut skip = SkipMap::new();
    skip.insert("core::fmt::Debug".to_string(), "trait object".to_string());

    let report = build_framework_trait_report(
        &source,
        "Code",
        "homecoming_core",
        &impls,
        &skip,
        false,
    );
    assert_eq!(report.complete_count, 2);
    assert_eq!(report.missing_count, 0);
    assert_eq!(report.skipped_count, 1);

    let gaps = build_framework_gaps(&report);
    assert!(gaps.is_empty());

    let missing_source = Inventory {
        crate_name: "std".to_string(),
        crate_version: "1.0".to_string(),
        items: vec![sample_item("std::vec::Vec", "Vec")],
    };
    let missing_report = build_framework_trait_report(
        &missing_source,
        "Code",
        "homecoming_core",
        &impls,
        &SkipMap::new(),
        false,
    );
    assert_eq!(
        missing_report.entries[0].trait_status,
        FrameworkTraitStatus::Missing
    );
    assert_eq!(build_framework_gaps(&missing_report).len(), 1);
}

#[test]
fn stable_only_scope_excludes_nightly_std_types() {
    let source = Inventory {
        crate_name: "std".to_string(),
        crate_version: "1.0".to_string(),
        items: vec![
            sample_item("std::string::String", "String"),
            sample_unstable_item("std::f16", "f16"),
        ],
    };
    let stable_report = build_framework_trait_report(
        &source,
        "Code",
        "homecoming_core",
        &HashSet::new(),
        &SkipMap::new(),
        false,
    );
    assert_eq!(stable_report.entries.len(), 1);
    assert_eq!(stable_report.entries[0].type_path, "std::string::String");

    let nightly_report = build_framework_trait_report(
        &source,
        "Code",
        "homecoming_core",
        &HashSet::new(),
        &SkipMap::new(),
        true,
    );
    assert_eq!(nightly_report.entries.len(), 2);
}
