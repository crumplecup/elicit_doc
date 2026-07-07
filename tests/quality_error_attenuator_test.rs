mod support;

use std::path::Path;

use elicit_doc::{
    ForeignErrorHandlingClass, build_error_site_partition_report,
    build_foreign_error_attenuation_report, build_foreign_error_type_report,
    build_workspace_foreign_error_attenuation_summary, scan_crate_error_chain,
    scan_crate_error_sites, scan_error_chain_rust_source, scan_error_sites_rust_source,
    write_foreign_error_attenuation_checklist, write_foreign_error_attenuation_csv,
};

fn scan_chain_fixture(name: &str) -> miette::Result<elicit_doc::ErrorChainScanReport> {
    let src_root = Path::new("tests/fixtures/quality/error_chain");
    let file = src_root.join(name);
    let findings = support::library(scan_error_chain_rust_source(
        &support::read_quality_fixture("error_chain", name)?,
        &file,
        src_root,
        "fixture",
    ))?;
    Ok(elicit_doc::ErrorChainScanReport::new(
        "fixture".to_string(),
        findings,
    ))
}

fn scan_sites_fixture(name: &str) -> miette::Result<elicit_doc::ErrorSiteScanReport> {
    let src_root = Path::new("tests/fixtures/quality/error_chain");
    let file = src_root.join(name);
    let findings = support::library(scan_error_sites_rust_source(
        &support::read_quality_fixture("error_chain", name)?,
        &file,
        src_root,
        "fixture",
    ))?;
    Ok(elicit_doc::ErrorSiteScanReport::new(
        "fixture".to_string(),
        findings,
    ))
}

#[test]
fn attenuator_pairs_preserved_and_chain_break_sites() -> miette::Result<()> {
    let sites = scan_sites_fixture("preserved.rs")?;
    let partition = build_error_site_partition_report(&sites);
    let foreign = build_foreign_error_type_report(&partition);
    let chain = scan_chain_fixture("preserved.rs")?;
    let attenuation = build_foreign_error_attenuation_report(&foreign, &chain);

    assert!(attenuation.findings().iter().any(|f| {
        *f.handling_class() == ForeignErrorHandlingClass::ChainPreserved
            && f.context().contains("preserved_direct")
    }));
    assert!(attenuation.findings().iter().any(|f| {
        *f.handling_class() == ForeignErrorHandlingClass::ChainBreak
            && f.context().contains("broken_stringify")
            && f.bad_pattern().contains("map_err")
            && f.good_pattern().contains("IoSource::from")
    }));
    assert!(!attenuation.findings().iter().any(|f| {
        *f.handling_class() == ForeignErrorHandlingClass::ChainBreak
            && f.context().contains("preserved_map_err_from")
    }));
    Ok(())
}

#[test]
fn chain_break_rows_carry_baked_in_resolution() -> miette::Result<()> {
    let sites = scan_sites_fixture("preserved.rs")?;
    let partition = build_error_site_partition_report(&sites);
    let foreign = build_foreign_error_type_report(&partition);
    let chain = scan_chain_fixture("preserved.rs")?;
    let attenuation = build_foreign_error_attenuation_report(&foreign, &chain);
    let broken = attenuation
        .findings()
        .iter()
        .find(|f| f.context().contains("broken_stringify"))
        .ok_or_else(|| miette::miette!("broken site"))?;
    assert!(broken.resolution().contains("IoSource"));
    assert!(broken.resolution().contains("replace stringifying"));
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let sites = scan_sites_fixture("preserved.rs")?;
    let partition = build_error_site_partition_report(&sites);
    let foreign = build_foreign_error_type_report(&partition);
    let chain = scan_chain_fixture("preserved.rs")?;
    let attenuation = build_foreign_error_attenuation_report(&foreign, &chain);
    let temp = support::tempdir()?;
    let csv_path = temp.path().join("foreign-error-attenuation.csv");
    let checklist_path = temp.path().join("foreign-error-attenuation.checklist.md");
    support::library(write_foreign_error_attenuation_csv(
        &[attenuation.clone()],
        &csv_path,
    ))?;
    support::library(write_foreign_error_attenuation_checklist(
        &[attenuation],
        &checklist_path,
    ))?;
    let csv = support::read_to_string(csv_path)?;
    assert!(csv.contains("ERROR-HANDLING-CHAIN-BREAK"));
    assert!(csv.contains("ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR"));
    let checklist = support::read_to_string(checklist_path)?;
    assert!(checklist.contains("good:"));
    assert!(checklist.contains("bad:"));
    Ok(())
}

#[test]
fn scan_elicit_doc_attenuation_is_largely_compliant() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sites = support::library(scan_crate_error_sites(own, "elicit_doc"))?;
    let partition = build_error_site_partition_report(&sites);
    let foreign = build_foreign_error_type_report(&partition);
    let chain = support::library(scan_crate_error_chain(own, "elicit_doc"))?;
    let attenuation = build_foreign_error_attenuation_report(&foreign, &chain);
    let summary = build_workspace_foreign_error_attenuation_summary(&[attenuation]);
    assert!(*summary.chain_preserved() > 200);
    assert!(*summary.chain_breaks() == 0);
    assert_eq!(*summary.preservation_rate(), Some(1.0));
    Ok(())
}
