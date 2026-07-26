mod shadow_helpers;

use std::collections::{BTreeSet, HashMap};

use elicit_doc::{
    ImplStatus, Inventory, Item, ItemKind, ShadowStatus, TypeMethodCoverage, build_shadow_report,
};

use shadow_helpers::{complete_for, empty_maps, inventory, item, prereqs_all_present, row_by_path};

fn build_with_defaults(target: Inventory, shadow: Inventory) -> elicit_doc::ShadowReport {
    let empty_methods: HashMap<String, BTreeSet<String>> = HashMap::new();
    let empty_traits: HashMap<String, BTreeSet<String>> = HashMap::new();
    let maps = empty_maps(&empty_methods, &empty_methods, &empty_traits, &empty_traits);
    build_shadow_report(
        &target,
        &shadow,
        &elicit_doc::ElicitCompleteSet::default(),
        &HashMap::new(),
        &maps,
    )
}

#[test]
fn covers_full_public_surface_not_just_types() {
    let target = inventory(
        "upstream",
        vec![
            item("upstream", ItemKind::Struct, "Widget"),
            item("upstream", ItemKind::Function, "build_widget"),
        ],
    );
    let shadow = inventory(
        "elicit_upstream",
        vec![item("elicit_upstream", ItemKind::Struct, "Widget")],
    );

    let report = build_with_defaults(target, shadow);

    let function_row =
        row_by_path(&report, "upstream::build_widget").expect("expected function row");
    assert_eq!(function_row.item_kind, ItemKind::Function);
    assert_eq!(function_row.status, ShadowStatus::Missing);
    assert_eq!(report.missing_count, 1);
}

#[test]
fn ignores_modules_in_shadow_coverage() {
    let target = inventory(
        "upstream",
        vec![
            Item {
                path: vec!["upstream".to_string()],
                kind: ItemKind::Module,
                name: "upstream".to_string(),
                is_generic: false,
                lifetime_params: Vec::new(),
                type_params: Vec::new(),
                alias_target: None,
                is_unstable: false,
            },
            Item {
                path: vec!["upstream".to_string(), "nested".to_string()],
                kind: ItemKind::Module,
                name: "nested".to_string(),
                is_generic: false,
                lifetime_params: Vec::new(),
                type_params: Vec::new(),
                alias_target: None,
                is_unstable: false,
            },
            item("upstream", ItemKind::Struct, "Widget"),
        ],
    );
    let shadow = inventory(
        "elicit_upstream",
        vec![item("elicit_upstream", ItemKind::Struct, "Widget")],
    );

    let report = build_with_defaults(target, shadow);

    assert_eq!(report.covered_count, 1);
    assert_eq!(report.missing_count, 0);
    assert_eq!(report.coverage_pct, 100.0);
    assert!(
        report
            .rows
            .iter()
            .all(|row| row.item_kind != ItemKind::Module)
    );
}

#[test]
fn exact_bare_name_match_covers_across_module_paths() {
    let target = inventory(
        "upstream",
        vec![item("upstream", ItemKind::Struct, "Widget")],
    );
    let shadow = inventory(
        "elicit_upstream",
        vec![item("elicit_upstream", ItemKind::Struct, "Widget")],
    );

    let report = build_with_defaults(target, shadow);
    let row = row_by_path(&report, "upstream::Widget").expect("widget row");

    assert_eq!(row.status, ShadowStatus::Covered);
    assert_eq!(row.shadow_item, "elicit_upstream::Widget");
    assert_eq!(report.covered_count, 1);
    assert_eq!(report.drifted_count, 0);
}

#[test]
fn prefix_rename_is_missing_and_extra_not_drift() {
    let target = inventory("egui", vec![item("egui", ItemKind::Struct, "Vec2")]);
    let shadow = inventory(
        "elicit_egui",
        vec![item("elicit_egui", ItemKind::Struct, "EguiVec2")],
    );

    let report = build_with_defaults(target, shadow);

    let vec2 = row_by_path(&report, "egui::Vec2").expect("vec2 row");
    assert_eq!(vec2.status, ShadowStatus::Missing);

    let extra = row_by_path(&report, "elicit_egui::EguiVec2").expect("extra row");
    assert_eq!(extra.status, ShadowStatus::Extra);
    assert_eq!(extra.notes, "in shadow, not in target");

    assert_eq!(report.missing_count, 1);
    assert_eq!(report.extra_count, 1);
    assert_eq!(report.drifted_count, 0);
    assert_eq!(report.coverage_pct, 0.0);
}

#[test]
fn drift_match_detects_similar_renames() {
    let target = inventory(
        "upstream",
        vec![item("upstream", ItemKind::Struct, "Color")],
    );
    let shadow = inventory(
        "elicit_upstream",
        vec![item("elicit_upstream", ItemKind::Struct, "Colour")],
    );

    let report = build_with_defaults(target, shadow);
    let row = row_by_path(&report, "upstream::Color").expect("color row");

    assert_eq!(row.status, ShadowStatus::Drifted);
    assert_eq!(row.shadow_item, "elicit_upstream::Colour");
    assert_eq!(row.notes, "probable rename");
    assert!(!row.drift_confidence.is_empty());
    assert_eq!(report.drifted_count, 1);
    assert_eq!(report.coverage_pct, 100.0);
}

#[test]
fn method_coverage_diffs_matched_types() {
    let target = inventory(
        "upstream",
        vec![item("upstream", ItemKind::Struct, "Widget")],
    );
    let shadow = inventory(
        "elicit_upstream",
        vec![item("elicit_upstream", ItemKind::Struct, "Widget")],
    );

    let mut target_methods = HashMap::new();
    target_methods.insert(
        "upstream::Widget".to_string(),
        BTreeSet::from(["draw".to_string(), "resize".to_string()]),
    );
    let mut shadow_methods = HashMap::new();
    shadow_methods.insert(
        "elicit_upstream::Widget".to_string(),
        BTreeSet::from(["draw".to_string(), "extra_fn".to_string()]),
    );
    let empty_traits: HashMap<String, BTreeSet<String>> = HashMap::new();
    let maps = empty_maps(
        &target_methods,
        &shadow_methods,
        &empty_traits,
        &empty_traits,
    );

    let report = build_shadow_report(
        &target,
        &shadow,
        &elicit_doc::ElicitCompleteSet::default(),
        &HashMap::new(),
        &maps,
    );

    assert_eq!(report.method_coverage.len(), 1);
    let mc = &report.method_coverage[0];
    assert_eq!(mc.upstream_type, "upstream::Widget");
    assert_eq!(mc.shadow_type, "elicit_upstream::Widget");
    assert_eq!(mc.covered, vec!["draw"]);
    assert_eq!(mc.missing, vec!["resize"]);
    assert_eq!(mc.extra, vec!["extra_fn"]);
}

#[test]
fn missing_type_methods_lists_upstream_methods_for_unshadowed_types() {
    let target = inventory(
        "upstream",
        vec![item("upstream", ItemKind::Struct, "Ghost")],
    );
    let shadow = inventory("elicit_upstream", vec![]);

    let mut target_methods = HashMap::new();
    target_methods.insert(
        "upstream::Ghost".to_string(),
        BTreeSet::from(["haunt".to_string(), "vanish".to_string()]),
    );
    let empty: HashMap<String, BTreeSet<String>> = HashMap::new();
    let maps = empty_maps(&target_methods, &empty, &empty, &empty);

    let report = build_shadow_report(
        &target,
        &shadow,
        &elicit_doc::ElicitCompleteSet::default(),
        &HashMap::new(),
        &maps,
    );

    assert_eq!(report.missing_type_methods.len(), 1);
    let mc = &report.missing_type_methods[0];
    assert_eq!(mc.upstream_type, "upstream::Ghost");
    assert!(mc.shadow_type.is_empty());
    assert_eq!(mc.missing, vec!["haunt", "vanish"]);
    assert!(mc.covered.is_empty());
}

#[test]
fn trait_coverage_joins_public_target_path_with_internal_shadow_path() {
    let target = inventory(
        "demo",
        vec![
            item("demo", ItemKind::Struct, "HelloType"),
            item("demo", ItemKind::Trait, "Greeter"),
        ],
    );
    let shadow = inventory(
        "elicit_demo",
        vec![item("elicit_demo", ItemKind::Struct, "HelloType")],
    );

    let mut target_trait_impls = HashMap::new();
    target_trait_impls.insert(
        "demo::Greeter".to_string(),
        BTreeSet::from(["HelloType".to_string()]),
    );
    let mut shadow_trait_impls = HashMap::new();
    shadow_trait_impls.insert("demo::internal::Greeter".to_string(), BTreeSet::new());
    let empty_methods: HashMap<String, BTreeSet<String>> = HashMap::new();
    let maps = empty_maps(
        &empty_methods,
        &empty_methods,
        &target_trait_impls,
        &shadow_trait_impls,
    );

    let report = build_shadow_report(
        &target,
        &shadow,
        &elicit_doc::ElicitCompleteSet::default(),
        &HashMap::new(),
        &maps,
    );

    assert_eq!(report.trait_coverage.len(), 1);
    let tc = &report.trait_coverage[0];
    assert_eq!(tc.trait_path, "demo::Greeter");
    assert_eq!(tc.missing_on_shadow, vec!["HelloType"]);
    assert!(tc.covered_on_shadow.is_empty());
}

#[test]
fn verification_gap_count_for_incomplete_shadow_types() {
    let target = inventory(
        "upstream",
        vec![
            item("upstream", ItemKind::Struct, "Done"),
            item("upstream", ItemKind::Struct, "Todo"),
        ],
    );
    let shadow = inventory(
        "elicit_upstream",
        vec![
            item("elicit_upstream", ItemKind::Struct, "Done"),
            item("elicit_upstream", ItemKind::Struct, "Todo"),
        ],
    );

    let complete = complete_for(&["elicit_upstream::Done"]);
    let empty: HashMap<String, BTreeSet<String>> = HashMap::new();
    let maps = empty_maps(&empty, &empty, &empty, &empty);
    let report = build_shadow_report(&target, &shadow, &complete, &HashMap::new(), &maps);

    assert_eq!(report.verification_gap_count, 1);
    let done = row_by_path(&report, "upstream::Done").expect("done row");
    assert_eq!(done.shadow_elicit_impl, ImplStatus::Complete.to_string());
    let todo = row_by_path(&report, "upstream::Todo").expect("todo row");
    assert_eq!(todo.shadow_elicit_impl, ImplStatus::Missing.to_string());
}

#[test]
fn shadow_row_prereq_fields_populated_for_covered_types() {
    let target = inventory(
        "upstream",
        vec![item("upstream", ItemKind::Struct, "Widget")],
    );
    let shadow = inventory(
        "elicit_upstream",
        vec![item("elicit_upstream", ItemKind::Struct, "Widget")],
    );

    let prereqs = HashMap::from([prereqs_all_present("elicit_upstream::Widget")]);
    let empty: HashMap<String, BTreeSet<String>> = HashMap::new();
    let maps = empty_maps(&empty, &empty, &empty, &empty);

    let report = build_shadow_report(
        &target,
        &shadow,
        &elicit_doc::ElicitCompleteSet::default(),
        &prereqs,
        &maps,
    );

    let row = row_by_path(&report, "upstream::Widget").expect("widget row");
    assert_eq!(row.shadow_can_be_direct, "true");
    assert!(row.shadow_missing_external_traits.is_empty());
    assert!(row.shadow_missing_our_traits.is_empty());
}

#[test]
fn summary_line_includes_counts_and_pct() {
    let target = inventory(
        "upstream",
        vec![
            item("upstream", ItemKind::Struct, "A"),
            item("upstream", ItemKind::Struct, "B"),
        ],
    );
    let shadow = inventory(
        "elicit_upstream",
        vec![item("elicit_upstream", ItemKind::Struct, "A")],
    );

    let report = build_with_defaults(target, shadow);
    let summary = report.summary();

    assert!(summary.contains("upstream vs elicit_upstream"));
    assert!(summary.contains("50.0% covered"));
    assert!(summary.contains("1 covered"));
    assert!(summary.contains("1 missing"));
}

#[test]
fn type_method_coverage_upstream_count() {
    let mc = TypeMethodCoverage {
        upstream_type: "a::B".to_string(),
        shadow_type: "c::B".to_string(),
        covered: vec!["m1".to_string()],
        missing: vec!["m2".to_string(), "m3".to_string()],
        extra: vec!["x".to_string()],
    };
    assert_eq!(mc.upstream_count(), 3);
}
