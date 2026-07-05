mod support;

use std::path::Path;

use elicit_doc::{
    AntipatternRuleId, scan_antipatterns_rust_source, scan_crate_antipatterns,
    write_antipatterns_checklist, write_antipatterns_csv,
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
    let report = elicit_doc::AntipatternScanReport {
        crate_name: "fixture".to_string(),
        findings,
    };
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
fn scan_elicit_doc_crate_has_no_box_dyn_error() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = support::library(scan_crate_antipatterns(own, "elicit_doc"))?;
    assert!(report.findings.is_empty());
    Ok(())
}
