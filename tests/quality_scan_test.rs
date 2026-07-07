mod support;

use std::collections::HashSet;
use std::path::Path;

use elicit_doc::{
    ScanOptions, assess_scan, scan_crate_sources, scan_rust_source,
    write_tracing_instrument_checklist, write_tracing_instrument_csv,
};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/quality/{name}"))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
}

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::FunctionRecord>> {
    let src_root = Path::new("tests/fixtures/quality");
    let file = src_root.join(name);
    let binary_entries = HashSet::new();
    support::library(scan_rust_source(
        &fixture(name),
        &file,
        src_root,
        "fixture",
        &binary_entries,
        &ScanOptions::default(),
    ))
}

#[test]
fn simple_fn_is_gap() -> miette::Result<()> {
    let records = scan_fixture("simple_fn.rs")?;
    assert_eq!(records.len(), 1);
    assert!(!records[0].instrumented);
    assert_eq!(records[0].qualified_name, "simple_fn::missing");
    Ok(())
}

#[test]
fn instrumented_fns_are_covered() -> miette::Result<()> {
    let records = scan_fixture("instrumented.rs")?;
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record.instrumented));
    Ok(())
}

#[test]
fn mixed_visibilities_count_gaps() -> miette::Result<()> {
    let records = scan_fixture("mixed_visibilities.rs")?;
    let gaps: Vec<_> = records
        .iter()
        .filter(|record| !record.instrumented)
        .collect();
    assert_eq!(gaps.len(), 3);
    Ok(())
}

#[test]
fn impl_methods_detect_inherent_and_trait() -> miette::Result<()> {
    let records = scan_fixture("impl_methods.rs")?;
    let names: Vec<_> = records
        .iter()
        .map(|record| record.qualified_name.as_str())
        .collect();
    assert!(names.contains(&"impl_methods::Widget::inherent_missing"));
    assert!(names.contains(&"impl_methods::Widget::inherent_ok"));
    assert!(names.contains(&"impl_methods::Greeter::greet"));
    assert!(names.contains(&"impl_methods::Greeter::traced_greet"));
    Ok(())
}

#[test]
fn cfg_test_module_is_excluded() -> miette::Result<()> {
    let records = scan_fixture("cfg_test_mod.rs")?;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].qualified_name, "cfg_test_mod::kept");
    Ok(())
}

#[test]
fn main_in_binary_entry_is_excluded() -> miette::Result<()> {
    let src_root = Path::new("tests/fixtures/quality");
    let file = src_root.join("main_fn.rs");
    let mut binary_entries = HashSet::new();
    binary_entries.insert(file.clone());
    let records = support::library(scan_rust_source(
        &fixture("main_fn.rs"),
        &file,
        src_root,
        "fixture",
        &binary_entries,
        &ScanOptions::default(),
    ))?;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].qualified_name, "main_fn::other");
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let records = scan_fixture("mixed_visibilities.rs")?;
    let report = elicit_doc::ScanReport {
        crate_name: "fixture".to_string(),
        records,
    };
    let gap_report = assess_scan(&report);
    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("tracing-instrument.csv");
    let checklist_path = temp.path().join("tracing-instrument.checklist.md");
    support::library(write_tracing_instrument_csv(&[report.clone()], &csv_path))?;
    support::library(write_tracing_instrument_checklist(
        &[gap_report],
        &checklist_path,
    ))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("mixed_visibilities::private_fn"));
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(checklist.contains("- [ ] `mixed_visibilities::private_fn`"));
    Ok(())
}

#[test]
fn scan_elicit_doc_crate_has_inventory() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut binary_entries = HashSet::new();
    binary_entries.insert(own.join("src/main.rs"));
    let report = support::library(scan_crate_sources(
        own,
        "elicit_doc",
        &binary_entries,
        &ScanOptions::default(),
    ))?;
    assert!(report.records.len() > 100);
    let gap_report = assess_scan(&report);
    assert!(gap_report.gaps.is_empty());
    assert_eq!(gap_report.instrumented, gap_report.total);
    Ok(())
}
