mod support;

use std::path::Path;

use elicit_doc::{
    PanicScanReport, PanicSourceKind, QualityScannerId, apply_panic_exceptions,
    load_quality_exceptions, resolve_quality_patches_dir, scan_crate_panics,
    scan_panics_rust_source, write_panics_checklist, write_panics_csv,
};

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::PanicFinding>> {
    let src_root = Path::new("tests/fixtures/quality/panics");
    let file = src_root.join(name);
    support::library(scan_panics_rust_source(
        &support::read_quality_fixture("panics", name)?,
        &file,
        src_root,
        "fixture",
    ))
}

#[test]
fn panic_sources_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("panic_sources.rs")?;
    assert!(findings.iter().any(|f| *f.kind() == PanicSourceKind::Panic));
    assert!(
        findings
            .iter()
            .any(|f| *f.kind() == PanicSourceKind::Unreachable)
    );
    assert!(findings.iter().any(|f| *f.kind() == PanicSourceKind::Expect));
    assert!(findings.iter().any(|f| *f.kind() == PanicSourceKind::Unwrap));
    assert!(
        findings
            .iter()
            .any(|f| *f.kind() == PanicSourceKind::CompileError)
    );
    Ok(())
}

#[test]
fn panic_context_includes_enclosing_fn() -> miette::Result<()> {
    let findings = scan_fixture("panic_sources.rs")?;
    let panic = findings
        .iter()
        .find(|f| *f.kind() == PanicSourceKind::Panic)
        .ok_or_else(|| miette::miette!("panic finding"))?;
    assert!(panic.context().contains("explodes"));
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("panic_sources.rs")?;
    let report = PanicScanReport::new("fixture".to_string(), findings, Vec::new());
    let temp = support::tempdir()?;
    let csv_path = temp.path().join("panics.csv");
    let checklist_path = temp.path().join("panics.checklist.md");
    support::library(write_panics_csv(&[report.clone()], &csv_path))?;
    support::library(write_panics_checklist(&[report], &checklist_path))?;
    let csv = support::read_to_string(csv_path)?;
    assert!(csv.contains("PANIC-SOURCE-PANIC"));
    let checklist = support::read_to_string(checklist_path)?;
    assert!(checklist.contains("- [ ]"));
    Ok(())
}

#[test]
fn panic_patch_set_suppresses_fixture_findings() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let raw = support::library(scan_crate_panics(own, "elicit_doc"))?;
    assert!(
        raw.findings()
            .iter()
            .any(|finding| finding.file().to_string_lossy().contains("panic_sources.rs")),
        "raw scan should still detect fixture panics: {:?}",
        raw.findings()
    );

    let patches_dir = resolve_quality_patches_dir(own);
    let exceptions = load_quality_exceptions(&patches_dir, QualityScannerId::Panics, "elicit_doc");
    let report = apply_panic_exceptions(raw, &exceptions);
    assert!(
        !report.exceptions().is_empty(),
        "patch set should document fixture panic sites"
    );
    assert!(
        report.findings().iter().all(|finding| {
            !finding
                .file()
                .to_string_lossy()
                .contains("panic_sources.rs")
        }),
        "open findings should exclude patched fixture: {:?}",
        report.findings()
    );
    Ok(())
}

#[test]
fn scan_elicit_doc_crate_has_no_open_panic_sources() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let raw = support::library(scan_crate_panics(own, "elicit_doc"))?;
    let patches_dir = resolve_quality_patches_dir(own);
    let exceptions = load_quality_exceptions(&patches_dir, QualityScannerId::Panics, "elicit_doc");
    let report = apply_panic_exceptions(raw, &exceptions);
    assert!(
        report.findings().is_empty(),
        "elicit_doc should have no open panic sources in src/ and tests/: {:?}",
        report.findings()
    );
    Ok(())
}
