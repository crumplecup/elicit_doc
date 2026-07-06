mod support;

use std::path::Path;

use elicit_doc::{
    DeriveRuleId, scan_crate_derives, scan_derives_rust_source, write_derives_checklist,
    write_derives_csv,
};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/quality/derives/{name}"))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
}

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::DeriveFinding>> {
    let src_root = Path::new("tests/fixtures/quality/derives");
    let file = src_root.join(name);
    support::library(scan_derives_rust_source(
        &fixture(name),
        &file,
        src_root,
        "fixture",
    ))
}

#[test]
fn trivial_getters_are_flagged() -> miette::Result<()> {
    let findings = scan_fixture("trivial_getter.rs")?;
    let getters: Vec<_> = findings
        .iter()
        .filter(|finding| finding.rule_id == DeriveRuleId::Getter001)
        .collect();
    assert_eq!(getters.len(), 2);
    assert!(
        getters
            .iter()
            .any(|finding| finding.method_name.as_deref() == Some("name"))
    );
    Ok(())
}

#[test]
fn manual_setters_are_flagged() -> miette::Result<()> {
    let findings = scan_fixture("manual_setter.rs")?;
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule_id, DeriveRuleId::Setter001);
    Ok(())
}

#[test]
fn simple_new_is_flagged() -> miette::Result<()> {
    let findings = scan_fixture("simple_new.rs")?;
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule_id, DeriveRuleId::New001);
    Ok(())
}

#[test]
fn manual_builder_is_flagged() -> miette::Result<()> {
    let findings = scan_fixture("manual_builder.rs")?;
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule_id == DeriveRuleId::Builder001)
    );
    Ok(())
}

#[test]
fn pub_fields_are_flagged() -> miette::Result<()> {
    let findings = scan_fixture("pub_fields.rs")?;
    let pub_fields: Vec<_> = findings
        .iter()
        .filter(|finding| finding.rule_id == DeriveRuleId::PubField001)
        .collect();
    assert_eq!(pub_fields.len(), 2);
    assert!(
        pub_fields
            .iter()
            .any(|finding| finding.struct_name == "OpenDto")
    );
    assert!(
        pub_fields
            .iter()
            .any(|finding| finding.struct_name == "TupleOpen")
    );
    assert!(
        pub_fields
            .iter()
            .all(|finding| finding.evidence.contains("non-private fields"))
    );
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("trivial_getter.rs")?;
    let report = elicit_doc::DeriveScanReport {
        crate_name: "fixture".to_string(),
        findings,
    };
    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("derives.csv");
    let checklist_path = temp.path().join("derives.checklist.md");
    support::library(write_derives_csv(&[report.clone()], &csv_path))?;
    support::library(write_derives_checklist(&[report], &checklist_path))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("DERIVE-GETTER-001"));
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(checklist.contains("- [ ]"));
    Ok(())
}

#[test]
fn scan_elicit_doc_crate_has_derives_inventory() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = support::library(scan_crate_derives(own, "elicit_doc"))?;
    assert!(report.findings.len() >= 5);
    Ok(())
}
