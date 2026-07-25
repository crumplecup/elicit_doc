mod support;

use std::path::Path;

use elicit_doc::{
    apply_antipattern_exceptions, AntipatternExceptionEntry, AntipatternExceptionSet,
    AntipatternRuleId, AntipatternScanReport, scan_antipatterns_rust_source,
    scan_crate_antipatterns, write_antipatterns_checklist, write_antipatterns_csv,
};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/quality/antipatterns/{name}"))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
}

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::AntipatternFinding>> {
    let src_root = Path::new("tests/fixtures/quality/antipatterns");
    let file = src_root.join(name);
    support::library(scan_antipatterns_rust_source(
        &fixture(name),
        &file,
        src_root,
        "fixture",
    ))
}

#[test]
fn box_dyn_error_sites_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("box_dyn_error.rs")?;
    assert_eq!(
        findings
            .iter()
            .filter(|f| f.rule_id == AntipatternRuleId::BoxDynError001)
            .count(),
        4
    );
    Ok(())
}

#[test]
fn box_dyn_error_context_includes_enclosing_fn() -> miette::Result<()> {
    let findings = scan_fixture("box_dyn_error.rs")?;
    let accepts = findings
        .iter()
        .find(|f| f.context.contains("accepts"))
        .expect("accepts finding");
    assert_eq!(accepts.rule_id, AntipatternRuleId::BoxDynError001);
    assert!(accepts.snippet.contains("Box<dyn Error>"));
    Ok(())
}

#[test]
fn non_box_dyn_error_types_are_ignored() -> miette::Result<()> {
    let findings = scan_fixture("box_dyn_error.rs")?;
    assert!(
        !findings
            .iter()
            .any(|f| f.snippet.contains("Display") || f.snippet.contains("&'static"))
    );
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("box_dyn_error.rs")?;
    let report = apply_antipattern_exceptions(
        AntipatternScanReport {
            crate_name: "fixture".to_string(),
            findings,
        },
        &AntipatternExceptionSet::default(),
    );
    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("antipatterns.csv");
    let checklist_path = temp.path().join("antipatterns.checklist.md");
    support::library(write_antipatterns_csv(&[report.clone()], &csv_path))?;
    support::library(write_antipatterns_checklist(&[report], &checklist_path))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("ANTIPATTERN-BOX-DYN-ERROR-001"));
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(checklist.contains("- [ ]"));
    Ok(())
}

#[test]
fn unused_underscore_arguments_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("unused_underscore_args.rs")?;
    let unused = findings
        .iter()
        .filter(|f| f.rule_id == AntipatternRuleId::UnusedUnderscoreArg001)
        .collect::<Vec<_>>();
    assert_eq!(unused.len(), 6);
    assert!(
        unused
            .iter()
            .any(|f| f.context.contains("Bot") && f.context.contains("handle"))
    );
    assert!(
        unused
            .iter()
            .any(|f| f.context.contains("free_fn") && f.snippet == "_x")
    );
    assert!(
        unused
            .iter()
            .any(|f| f.context.contains("tuple") && f.snippet == "_c")
    );
    assert!(
        !unused
            .iter()
            .any(|f| f.context.contains("test_fn") || f.snippet == "y" || f.snippet == "b")
    );
    Ok(())
}

#[test]
fn trait_declarations_do_not_flag_placeholder_params() -> miette::Result<()> {
    let findings = scan_fixture("unused_underscore_args.rs")?;
    assert!(
        !findings.iter().any(|f| {
            f.rule_id == AntipatternRuleId::UnusedUnderscoreArg001
                && f.context.contains("Declared")
                && f.context.contains("placeholder")
        })
    );
    Ok(())
}

#[test]
fn documented_exceptions_are_removed_from_open_checklist() -> miette::Result<()> {
    let findings = scan_fixture("unused_underscore_args.rs")?;
    let unused = findings
        .iter()
        .find(|f| f.rule_id == AntipatternRuleId::UnusedUnderscoreArg001)
        .expect("unused finding");
    let exceptions = AntipatternExceptionSet::from_entries(vec![
        AntipatternExceptionEntry::new(
            "unused_underscore_args.rs".to_string(),
            Some(unused.line),
            Some("unused_underscore_arg".to_string()),
            Some(unused.context.clone()),
            "fixture exception".to_string(),
        ),
    ]);
    let report = apply_antipattern_exceptions(
        AntipatternScanReport {
            crate_name: "fixture".to_string(),
            findings,
        },
        &exceptions,
    );
    assert_eq!(report.open_findings().len(), 5);
    assert_eq!(report.documented_findings().len(), 1);
    let temp = tempfile::tempdir().expect("tempdir");
    let checklist_path = temp.path().join("antipatterns.checklist.md");
    support::library(write_antipatterns_checklist(&[report], &checklist_path))?;
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(checklist.contains("Documented exceptions"));
    assert!(checklist.contains("fixture exception"));
    Ok(())
}

#[test]
fn static_struct_fields_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("static_struct_fields.rs")?;
    let static_refs = findings
        .iter()
        .filter(|f| f.rule_id == AntipatternRuleId::StructStaticRef001)
        .collect::<Vec<_>>();
    assert_eq!(static_refs.len(), 8);
    assert!(
        static_refs
            .iter()
            .any(|f| f.context.contains("BorrowsStatic") && f.context.ends_with("::name"))
    );
    assert!(
        static_refs
            .iter()
            .any(|f| f.context.contains("BorrowsStatic") && f.context.ends_with("::tags"))
    );
    assert!(
        static_refs
            .iter()
            .any(|f| f.context.contains("TupleStatic") && f.context.ends_with("::_0"))
    );
    assert!(
        static_refs
            .iter()
            .any(|f| f.context.contains("Message::Inline") && f.context.ends_with("::_0"))
    );
    assert!(
        static_refs
            .iter()
            .any(|f| f.context.contains("Message::Named") && f.context.ends_with("::code"))
    );
    assert!(
        static_refs
            .iter()
            .any(|f| f.context.contains("Message::Pair") && f.context.ends_with("::_0"))
    );
    assert!(
        static_refs
            .iter()
            .any(|f| f.context.contains("nested::Payload::Text") && f.context.ends_with("::_0"))
    );
    assert!(
        static_refs
            .iter()
            .any(|f| {
                f.context.contains("nested::Payload::Rich") && f.context.ends_with("::title")
            })
    );
    assert!(
        !static_refs
            .iter()
            .any(|f| f.context.contains("Pair") && f.context.ends_with("::_1"))
    );
    assert!(
        !static_refs
            .iter()
            .any(|f| f.context.contains("OwnsData") || f.context.contains("Named::detail"))
    );
    Ok(())
}

#[test]
fn enum_variant_tuple_and_struct_payloads_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("static_struct_fields.rs")?;
    let variant_findings: Vec<_> = findings
        .iter()
        .filter(|f| {
            f.rule_id == AntipatternRuleId::StructStaticRef001
                && (f.context.contains("Message::")
                    || f.context.contains("Payload::"))
        })
        .collect();
    assert_eq!(variant_findings.len(), 5);
    assert!(
        variant_findings
            .iter()
            .any(|f| f.context.ends_with("Message::Inline::_0"))
    );
    assert!(
        variant_findings
            .iter()
            .any(|f| f.context.ends_with("Message::Named::code"))
    );
    assert!(
        variant_findings
            .iter()
            .any(|f| f.context.ends_with("nested::Payload::Text::_0"))
    );
    Ok(())
}

#[test]
fn fn_signatures_with_static_refs_are_not_struct_fields() -> miette::Result<()> {
    let findings = scan_fixture("static_struct_fields.rs")?;
    assert!(
        !findings.iter().any(|f| {
            f.rule_id == AntipatternRuleId::StructStaticRef001
                && (f.context.contains("accepts") || f.context.contains("returns"))
        })
    );
    Ok(())
}

#[test]
fn scan_elicit_doc_crate_has_no_box_dyn_error() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = support::library(scan_crate_antipatterns(own, "elicit_doc"))?;
    assert!(
        !report
            .findings
            .iter()
            .any(|finding| finding.rule_id == AntipatternRuleId::BoxDynError001)
    );
    Ok(())
}
