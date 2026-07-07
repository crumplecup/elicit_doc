mod support;

use std::path::Path;

use elicit_doc::{
    ErrorChainProbeId, ErrorChainScanReport, scan_crate_error_chain, scan_error_chain_rust_source,
    write_error_chain_checklist, write_error_chain_csv,
};

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::ErrorChainFinding>> {
    let src_root = Path::new("tests/fixtures/quality/error_chain");
    let file = src_root.join(name);
    support::library(scan_error_chain_rust_source(
        &support::read_quality_fixture("error_chain", name)?,
        &file,
        src_root,
        "fixture",
    ))
}

#[test]
fn wrapper_source_field_is_detected() -> miette::Result<()> {
    let findings = scan_fixture("preserved.rs")?;
    assert!(findings.iter().any(|f| {
        *f.rule_id() == ErrorChainProbeId::WrapperSourceField001
            && f.snippet().contains("IoSource")
    }));
    Ok(())
}

#[test]
fn from_bridge_is_detected() -> miette::Result<()> {
    let findings = scan_fixture("preserved.rs")?;
    assert!(
        findings
            .iter()
            .any(|f| *f.rule_id() == ErrorChainProbeId::FromBridge001)
    );
    Ok(())
}

#[test]
fn preserved_question_mark_on_foreign_call() -> miette::Result<()> {
    let findings = scan_fixture("preserved.rs")?;
    assert!(findings.iter().any(|f| {
        *f.rule_id() == ErrorChainProbeId::PreservedQuestionMark001
            && f.context().contains("preserved_direct")
    }));
    Ok(())
}

#[test]
fn preserved_map_err_propagation_is_detected() -> miette::Result<()> {
    let findings = scan_fixture("preserved.rs")?;
    assert!(findings.iter().any(|f| {
        *f.rule_id() == ErrorChainProbeId::PreservedMapErr001
            && f.context().contains("preserved_map_err_from")
    }));
    assert!(findings.iter().any(|f| {
        *f.rule_id() == ErrorChainProbeId::PreservedMapErr001
            && f.context().contains("preserved_map_err_closure")
    }));
    Ok(())
}

#[test]
fn stringifying_map_err_is_not_preserved() -> miette::Result<()> {
    let findings = scan_fixture("preserved.rs")?;
    assert!(
        !findings
            .iter()
            .any(|f| f.context().contains("broken_stringify"))
    );
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("preserved.rs")?;
    let report = ErrorChainScanReport::new("fixture".to_string(), findings);
    let temp = support::tempdir()?;
    let csv_path = temp.path().join("error-chain-preserved.csv");
    let checklist_path = temp.path().join("error-chain-preserved.checklist.md");
    support::library(write_error_chain_csv(&[report.clone()], &csv_path))?;
    support::library(write_error_chain_checklist(&[report], &checklist_path))?;
    let csv = support::read_to_string(csv_path)?;
    assert!(csv.contains("ERROR-CHAIN-PRESERVED-QUESTION-MARK-001"));
    let checklist = support::read_to_string(checklist_path)?;
    assert!(checklist.contains("Error chain preserved"));
    Ok(())
}

#[test]
fn scan_elicit_doc_has_preserved_foreign_chains() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = support::library(scan_crate_error_chain(own, "elicit_doc"))?;
    assert!(report.preserved_propagation_count() > 200);
    Ok(())
}
