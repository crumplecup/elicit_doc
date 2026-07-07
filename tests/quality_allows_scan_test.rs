mod support;

use std::path::Path;

use elicit_doc::{
    AllowRuleId, AllowScanReport, scan_allows_rust_source, scan_crate_allows,
    write_allows_checklist, write_allows_csv,
};

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::AllowFinding>> {
    let src_root = Path::new("tests/fixtures/quality/allows");
    let file = src_root.join(name);
    support::library(scan_allows_rust_source(
        &support::read_quality_fixture("allows", name)?,
        &file,
        src_root,
        "fixture",
    ))
}

#[test]
fn allow_attributes_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("allow_attrs.rs")?;
    assert_eq!(
        findings
            .iter()
            .filter(|finding| *finding.rule_id() == AllowRuleId::Attr001)
            .count(),
        4
    );
    Ok(())
}

#[test]
fn allow_context_includes_enclosing_fn() -> miette::Result<()> {
    let findings = scan_fixture("allow_attrs.rs")?;
    let many_args = findings
        .iter()
        .find(|finding| finding.context().contains("many_args"))
        .ok_or_else(|| miette::miette!("many_args finding"))?;
    assert!(many_args.snippet().contains("clippy::too_many_arguments"));
    Ok(())
}

#[test]
fn inner_module_allows_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("allow_attrs.rs")?;
    assert!(
        findings
            .iter()
            .any(|finding| finding.context().contains("inner::unused_binding"))
    );
    Ok(())
}

#[test]
fn crate_level_allow_is_detected() -> miette::Result<()> {
    let findings = scan_fixture("allow_attrs.rs")?;
    assert!(
        findings
            .iter()
            .any(|finding| finding.snippet().contains("allow(dead_code)"))
    );
    Ok(())
}

#[test]
fn clean_code_without_allow_is_ignored() -> miette::Result<()> {
    let findings = scan_fixture("allow_attrs.rs")?;
    assert!(
        !findings
            .iter()
            .any(|finding| finding.context().contains("clean_fn"))
    );
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("allow_attrs.rs")?;
    let report = AllowScanReport::new("fixture".to_string(), findings);
    let temp = support::tempdir()?;
    let csv_path = temp.path().join("allows.csv");
    let checklist_path = temp.path().join("allows.checklist.md");
    support::library(write_allows_csv(&[report.clone()], &csv_path))?;
    support::library(write_allows_checklist(&[report], &checklist_path))?;
    let csv = support::read_to_string(csv_path)?;
    assert!(csv.contains("ALLOW-ATTR-001"));
    let checklist = support::read_to_string(checklist_path)?;
    assert!(checklist.contains("- [ ]"));
    Ok(())
}

#[test]
fn scan_elicit_doc_crate_has_no_allow_attributes() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = support::library(scan_crate_allows(own, "elicit_doc"))?;
    assert!(
        report.findings().is_empty(),
        "elicit_doc should have no #[allow(...)] in src/ and tests/: {:?}",
        report.findings()
    );
    Ok(())
}
