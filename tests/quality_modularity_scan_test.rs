mod support;

use std::path::Path;

use elicit_doc::{
    ModularityKind, ModularityScanReport, ModularityThresholds, scan_crate_modularity,
    scan_modularity_rust_source, write_modularity_checklist, write_modularity_csv,
};

fn test_thresholds() -> ModularityThresholds {
    ModularityThresholds {
        file_inventory_min_lines: 10,
        function_inventory_min_lines: 5,
        file_checklist_min_lines: 20,
        function_checklist_min_lines: 15,
    }
}

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::ModularityFinding>> {
    let src_root = Path::new("tests/fixtures/quality/modularity_crate/src");
    let file = src_root.join(name);
    let source = std::fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("read fixture {name}: {error}"));
    support::library(scan_modularity_rust_source(
        &source,
        &file,
        src_root,
        "fixture",
        test_thresholds(),
    ))
}

#[test]
fn large_functions_are_detected_and_ranked() -> miette::Result<()> {
    let findings = scan_fixture("handlers.rs")?;
    let functions: Vec<_> = findings
        .iter()
        .filter(|finding| finding.kind == ModularityKind::Function)
        .collect();
    assert!(functions.iter().any(|finding| finding.context.contains("large_handler")));
    assert!(functions.iter().any(|finding| finding.context.contains("medium_handler")));
    assert!(!functions.iter().any(|finding| finding.context.contains("small_helper")));

    let report = ModularityScanReport {
        crate_name: "fixture".to_string(),
        thresholds: test_thresholds(),
        findings,
    };
    let checklist: Vec<_> = report.checklist_findings();
    assert!(
        checklist
            .iter()
            .any(|finding| finding.context.contains("large_handler"))
    );
    Ok(())
}

#[test]
fn cfg_test_functions_are_excluded() -> miette::Result<()> {
    let findings = scan_fixture("handlers.rs")?;
    assert!(
        !findings
            .iter()
            .any(|finding| finding.context.contains("ignored_large"))
    );
    Ok(())
}

#[test]
fn checklist_excludes_small_fry_but_csv_keeps_inventory() -> miette::Result<()> {
    let crate_root = Path::new("tests/fixtures/quality/modularity_crate");
    let report = support::library(scan_crate_modularity(
        crate_root,
        "fixture",
        test_thresholds(),
    ))?;
    assert!(report.findings.iter().any(|finding| {
        finding.kind == ModularityKind::Function && finding.context.contains("medium_handler")
    }));
    assert!(
        report
            .checklist_findings()
            .iter()
            .any(|finding| finding.context.contains("large_handler"))
    );
    assert!(
        !report
            .checklist_findings()
            .iter()
            .any(|finding| finding.context.contains("medium_handler"))
    );

    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("modularity.csv");
    let checklist_path = temp.path().join("modularity.checklist.md");
    support::library(write_modularity_csv(&[report.clone()], &csv_path))?;
    support::library(write_modularity_checklist(&[report], &checklist_path))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("medium_handler"));
    assert!(csv.contains("false"));
    assert!(csv.contains("true"));
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(!checklist.contains("medium_handler"));
    assert!(checklist.contains("large_handler"));
    Ok(())
}

#[test]
fn large_files_are_inventoried() -> miette::Result<()> {
    let crate_root = Path::new("tests/fixtures/quality/modularity_crate");
    let report = support::library(scan_crate_modularity(
        crate_root,
        "fixture",
        test_thresholds(),
    ))?;
    assert!(
        report
            .findings
            .iter()
            .any(|finding| {
                finding.kind == ModularityKind::File
                    && finding.file.ends_with("padded_module.rs")
            })
    );
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let crate_root = Path::new("tests/fixtures/quality/modularity_crate");
    let report = support::library(scan_crate_modularity(
        crate_root,
        "fixture",
        test_thresholds(),
    ))?;
    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("modularity.csv");
    let checklist_path = temp.path().join("modularity.checklist.md");
    support::library(write_modularity_csv(&[report.clone()], &csv_path))?;
    support::library(write_modularity_checklist(&[report], &checklist_path))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("MODULARITY-FUNCTION"));
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(checklist.contains("- [ ]"));
    Ok(())
}
