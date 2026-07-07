mod support;

use std::path::Path;

use elicit_doc::{
    PanicSourceKind, scan_crate_panics, scan_panics_rust_source, write_panics_checklist,
    write_panics_csv,
};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/quality/panics/{name}"))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
}

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::PanicFinding>> {
    let src_root = Path::new("tests/fixtures/quality/panics");
    let file = src_root.join(name);
    support::library(scan_panics_rust_source(
        &fixture(name),
        &file,
        src_root,
        "fixture",
    ))
}

#[test]
fn panic_sources_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("panic_sources.rs")?;
    assert!(findings.iter().any(|f| f.kind == PanicSourceKind::Panic));
    assert!(
        findings
            .iter()
            .any(|f| f.kind == PanicSourceKind::Unreachable)
    );
    assert!(findings.iter().any(|f| f.kind == PanicSourceKind::Expect));
    assert!(
        findings
            .iter()
            .any(|f| f.kind == PanicSourceKind::CompileError)
    );
    Ok(())
}

#[test]
fn panic_context_includes_enclosing_fn() -> miette::Result<()> {
    let findings = scan_fixture("panic_sources.rs")?;
    let panic = findings
        .iter()
        .find(|f| f.kind == PanicSourceKind::Panic)
        .expect("panic finding");
    assert!(panic.context.contains("explodes"));
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("panic_sources.rs")?;
    let report = elicit_doc::PanicScanReport {
        crate_name: "fixture".to_string(),
        findings,
    };
    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("panics.csv");
    let checklist_path = temp.path().join("panics.checklist.md");
    support::library(write_panics_csv(&[report.clone()], &csv_path))?;
    support::library(write_panics_checklist(&[report], &checklist_path))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("PANIC-SOURCE-PANIC"));
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(checklist.contains("- [ ]"));
    Ok(())
}

#[test]
fn scan_elicit_doc_crate_has_panic_inventory() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = support::library(scan_crate_panics(own, "elicit_doc"))?;
    assert!(report.findings.len() >= 5);
    Ok(())
}
