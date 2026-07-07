mod support;

use std::path::Path;

use elicit_doc::{
    DeriveRuleId, DeriveScanReport, QualityScannerId, apply_derives_exceptions,
    load_derive_exceptions, resolve_quality_patches_dir, scan_crate_derives,
    scan_derives_rust_source, write_derives_checklist, write_derives_csv,
};

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::DeriveFinding>> {
    let src_root = Path::new("tests/fixtures/quality/derives");
    let file = src_root.join(name);
    support::library(scan_derives_rust_source(
        &support::read_quality_fixture("derives", name)?,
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
        .filter(|finding| *finding.rule_id() == DeriveRuleId::Getter001)
        .collect();
    assert_eq!(getters.len(), 2);
    assert!(
        getters
            .iter()
            .any(|finding| finding.method_name().as_deref() == Some("name"))
    );
    Ok(())
}

#[test]
fn manual_setters_are_flagged() -> miette::Result<()> {
    let findings = scan_fixture("manual_setter.rs")?;
    assert_eq!(findings.len(), 1);
    assert_eq!(*findings[0].rule_id(), DeriveRuleId::Setter001);
    Ok(())
}

#[test]
fn simple_new_is_flagged() -> miette::Result<()> {
    let findings = scan_fixture("simple_new.rs")?;
    assert_eq!(findings.len(), 1);
    assert_eq!(*findings[0].rule_id(), DeriveRuleId::New001);
    Ok(())
}

#[test]
fn manual_builder_is_flagged() -> miette::Result<()> {
    let findings = scan_fixture("manual_builder.rs")?;
    assert!(
        findings
            .iter()
            .any(|finding| *finding.rule_id() == DeriveRuleId::Builder001)
    );
    Ok(())
}

#[test]
fn pub_fields_are_flagged() -> miette::Result<()> {
    let findings = scan_fixture("pub_fields.rs")?;
    let pub_fields: Vec<_> = findings
        .iter()
        .filter(|finding| *finding.rule_id() == DeriveRuleId::PubField001)
        .collect();
    assert_eq!(pub_fields.len(), 2);
    assert!(
        pub_fields
            .iter()
            .any(|finding| finding.struct_name() == "OpenDto")
    );
    assert!(
        pub_fields
            .iter()
            .any(|finding| finding.struct_name() == "TupleOpen")
    );
    assert!(
        pub_fields
            .iter()
            .all(|finding| finding.evidence().contains("non-private fields"))
    );
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("trivial_getter.rs")?;
    let report = DeriveScanReport::new("fixture".to_string(), findings, Vec::new());
    let temp = support::tempdir()?;
    let csv_path = temp.path().join("derives.csv");
    let checklist_path = temp.path().join("derives.checklist.md");
    support::library(write_derives_csv(&[report.clone()], &csv_path))?;
    support::library(write_derives_checklist(&[report], &checklist_path))?;
    let csv = support::read_to_string(csv_path)?;
    assert!(csv.contains("DERIVE-GETTER-001"));
    let checklist = support::read_to_string(checklist_path)?;
    assert!(checklist.contains("- [ ]"));
    Ok(())
}

#[test]
fn derive_patch_set_suppresses_documented_custom_init() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let raw = support::library(scan_crate_derives(own, "elicit_doc"))?;
    assert!(
        raw.findings().iter().any(|finding| {
            finding.qualified_name().contains("ElicitDocError::new")
                && *finding.rule_id() == DeriveRuleId::New001
        }),
        "raw scan should still detect ElicitDocError::new: {:?}",
        raw.findings()
    );

    let patches_dir = resolve_quality_patches_dir(own);
    let exceptions = load_derive_exceptions(&patches_dir, "elicit_doc");
    let report = apply_derives_exceptions(raw, &exceptions);
    assert!(
        !report.exceptions().is_empty(),
        "patch set should document custom init sites"
    );
    assert!(
        report.findings().is_empty(),
        "elicit_doc should have no open derive findings after patches: {:?}",
        report.findings()
    );
    Ok(())
}
