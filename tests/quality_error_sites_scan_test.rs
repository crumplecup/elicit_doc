mod support;

use std::path::Path;

use elicit_doc::{
    ErrorOriginClass, ErrorSiteKind, build_error_site_partition_report,
    build_foreign_error_type_report, partition_error_site_finding, scan_crate_error_sites,
    scan_error_sites_rust_source, write_error_sites_checklist, write_error_sites_csv,
    write_error_sites_partitioned_csv, write_foreign_error_types_checklist,
    write_foreign_error_types_csv, write_foreign_errors_checklist,
};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/quality/error_sites/{name}"))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
}

fn scan_fixture(name: &str) -> miette::Result<Vec<elicit_doc::ErrorSiteFinding>> {
    let src_root = Path::new("tests/fixtures/quality/error_sites");
    let file = src_root.join(name);
    support::library(scan_error_sites_rust_source(
        &fixture(name),
        &file,
        src_root,
        "fixture",
    ))
}

#[test]
fn error_site_kinds_are_detected() -> miette::Result<()> {
    let findings = scan_fixture("error_sites.rs")?;
    assert!(findings.iter().any(|f| f.kind == ErrorSiteKind::MapErr));
    assert!(
        findings
            .iter()
            .any(|f| f.kind == ErrorSiteKind::QuestionMark)
    );
    assert!(findings.iter().any(|f| f.kind == ErrorSiteKind::ReturnErr));
    assert!(findings.iter().any(|f| f.kind == ErrorSiteKind::IfLetErr));
    assert!(findings.iter().any(|f| f.kind == ErrorSiteKind::MatchErr));
    assert!(findings.iter().any(|f| f.kind == ErrorSiteKind::OkOr));
    Ok(())
}

#[test]
fn error_site_context_includes_enclosing_fn() -> miette::Result<()> {
    let findings = scan_fixture("error_sites.rs")?;
    let map_err = findings
        .iter()
        .find(|f| f.kind == ErrorSiteKind::MapErr)
        .expect("map_err finding");
    assert!(map_err.context.contains("foreign_map_err"));
    assert!(map_err.source_snippet.contains("read_to_string"));
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("error_sites.rs")?;
    let report = elicit_doc::ErrorSiteScanReport {
        crate_name: "fixture".to_string(),
        findings,
    };
    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("error-sites.csv");
    let checklist_path = temp.path().join("error-sites.checklist.md");
    support::library(write_error_sites_csv(&[report.clone()], &csv_path))?;
    support::library(write_error_sites_checklist(&[report], &checklist_path))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("ERROR-SITE-MAP-ERR"));
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(checklist.contains("intermediate"));
    assert!(checklist.contains("- [ ]"));
    Ok(())
}

#[test]
fn foreign_error_types_detect_chain_breaks() -> miette::Result<()> {
    let findings = scan_fixture("error_sites.rs")?;
    let report = elicit_doc::ErrorSiteScanReport {
        crate_name: "fixture".to_string(),
        findings,
    };
    let partition = build_error_site_partition_report(&report);
    let foreign_types = build_foreign_error_type_report(&partition);
    let io_breaks = foreign_types
        .findings
        .iter()
        .filter(|f| f.chain_break && f.foreign_error_type == "std::io::Error")
        .count();
    assert!(io_breaks >= 1);
    Ok(())
}

#[test]
fn foreign_error_type_report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("error_sites.rs")?;
    let report = elicit_doc::ErrorSiteScanReport {
        crate_name: "fixture".to_string(),
        findings,
    };
    let partition = build_error_site_partition_report(&report);
    let foreign_types = build_foreign_error_type_report(&partition);
    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("foreign-error-types.csv");
    let checklist_path = temp.path().join("foreign-error-types.checklist.md");
    support::library(write_foreign_error_types_csv(
        &[foreign_types.clone()],
        &csv_path,
    ))?;
    support::library(write_foreign_error_types_checklist(
        &[foreign_types],
        &checklist_path,
    ))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("std::io::Error"));
    assert!(csv.contains("true"));
    let checklist = std::fs::read_to_string(checklist_path).expect("read checklist");
    assert!(checklist.contains("chain breaks"));
    Ok(())
}

#[test]
fn scan_elicit_doc_foreign_errors_preserve_chain() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = support::library(scan_crate_error_sites(own, "elicit_doc"))?;
    let partition = build_error_site_partition_report(&report);
    let foreign_types = build_foreign_error_type_report(&partition);
    let chain = support::library(elicit_doc::scan_crate_error_chain(own, "elicit_doc"))?;
    let attenuation = elicit_doc::build_foreign_error_attenuation_report(&foreign_types, &chain);
    assert_eq!(attenuation.handling_counts().chain_break, 0);
    assert!(
        foreign_types
            .findings
            .iter()
            .any(|f| f.foreign_error_type == "std::io::Error")
    );
    Ok(())
}

fn sample_finding(kind: ErrorSiteKind, source: &str, site: &str) -> elicit_doc::ErrorSiteFinding {
    elicit_doc::ErrorSiteFinding {
        crate_name: "fixture".to_string(),
        kind,
        context: "sample".to_string(),
        file: Path::new("sample.rs").to_path_buf(),
        line: 1,
        source_snippet: source.to_string(),
        site_snippet: site.to_string(),
    }
}

#[test]
fn map_err_on_std_is_other() -> miette::Result<()> {
    let finding = sample_finding(
        ErrorSiteKind::MapErr,
        "std::fs::read_to_string(…)",
        "std::fs::read_to_string(…).map_err(…)",
    );
    let partitioned = partition_error_site_finding(&finding, "fixture");
    assert_eq!(partitioned.origin_class, ErrorOriginClass::Other);
    assert_eq!(partitioned.origin_detail, "std");
    Ok(())
}

#[test]
fn question_mark_after_map_err_is_internal() -> miette::Result<()> {
    let finding = sample_finding(
        ErrorSiteKind::QuestionMark,
        "std::fs::read_to_string(…).map_err(…)",
        "std::fs::read_to_string(…).map_err(…)?",
    );
    let partitioned = partition_error_site_finding(&finding, "fixture");
    assert_eq!(partitioned.origin_class, ErrorOriginClass::Internal);
    assert_eq!(partitioned.origin_detail, "ElicitDocResult");
    Ok(())
}

#[test]
fn partition_fixture_has_foreign_pool() -> miette::Result<()> {
    let findings = scan_fixture("error_sites.rs")?;
    let report = elicit_doc::ErrorSiteScanReport {
        crate_name: "fixture".to_string(),
        findings,
    };
    let partition = build_error_site_partition_report(&report);
    assert!(partition.origin_counts().other >= 1);
    assert!(partition.origin_counts().internal >= 1);
    Ok(())
}

#[test]
fn partition_report_writers_emit_expected_files() -> miette::Result<()> {
    let findings = scan_fixture("error_sites.rs")?;
    let report = elicit_doc::ErrorSiteScanReport {
        crate_name: "fixture".to_string(),
        findings,
    };
    let partition = build_error_site_partition_report(&report);
    let temp = tempfile::tempdir().expect("tempdir");
    let csv_path = temp.path().join("error-sites-partitioned.csv");
    let foreign_path = temp.path().join("foreign-errors.checklist.md");
    support::library(write_error_sites_partitioned_csv(
        &[partition.clone()],
        &csv_path,
    ))?;
    support::library(write_foreign_errors_checklist(&[partition], &foreign_path))?;
    let csv = std::fs::read_to_string(csv_path).expect("read csv");
    assert!(csv.contains("ERROR-ORIGIN-OTHER"));
    let checklist = std::fs::read_to_string(foreign_path).expect("read checklist");
    assert!(checklist.contains("Foreign error candidates"));
    Ok(())
}
