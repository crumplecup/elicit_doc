mod support;

use std::path::Path;

use elicit_doc::{
    ErrorOriginClass, ErrorSiteKind, InternalErrorComplianceId, InternalErrorComplianceReport,
    InternalErrorNodeClass, InternalErrorTypeGraphReport, InternalErrorTypeProbeId,
    scan_compliance_rust_source, scan_crate_internal_error_chain, scan_internal_error_type_rust_source,
    write_internal_error_chain_checklist, write_internal_error_compliance_csv,
    write_internal_error_type_graph_csv,
};

#[test]
fn internal_leaf_is_detected_in_type_graph() -> miette::Result<()> {
    let error_root = Path::new("tests/fixtures/quality/internal_error_chain");
    let file = error_root.join("type_graph.rs");
    let nodes = support::library(scan_internal_error_type_rust_source(
        &support::read_quality_fixture("internal_error_chain", "type_graph.rs")?,
        &file,
        error_root,
        "fixture",
    ))?;
    assert!(nodes.iter().any(|node| {
        *node.probe_id() == InternalErrorTypeProbeId::InternalLeaf001
            && *node.node_class() == InternalErrorNodeClass::InternalLeaf
            && node.type_path().contains("Invariant")
    }));
    Ok(())
}

#[test]
fn foreign_bridge_is_detected_in_type_graph() -> miette::Result<()> {
    let error_root = Path::new("tests/fixtures/quality/internal_error_chain");
    let file = error_root.join("type_graph.rs");
    let nodes = support::library(scan_internal_error_type_rust_source(
        &support::read_quality_fixture("internal_error_chain", "type_graph.rs")?,
        &file,
        error_root,
        "fixture",
    ))?;
    assert!(nodes.iter().any(|node| {
        *node.node_class() == InternalErrorNodeClass::ForeignBridge
            && node.type_path().ends_with("InnerSource")
    }));
    Ok(())
}

#[test]
fn nested_source_impl_is_detected() -> miette::Result<()> {
    let error_root = Path::new("tests/fixtures/quality/internal_error_chain");
    let file = error_root.join("type_graph.rs");
    let nodes = support::library(scan_internal_error_type_rust_source(
        &support::read_quality_fixture("internal_error_chain", "type_graph.rs")?,
        &file,
        error_root,
        "fixture",
    ))?;
    assert!(nodes.iter().any(|node| {
        *node.probe_id() == InternalErrorTypeProbeId::InternalNested001
            && node.type_path() == "DomainError"
    }));
    Ok(())
}

#[test]
fn stringify_map_err_is_compliance_violation() -> miette::Result<()> {
    let src_root = Path::new("tests/fixtures/quality/internal_error_chain");
    let file = src_root.join("compliance.rs");
    let findings = support::library(scan_compliance_rust_source(
        &support::read_quality_fixture("internal_error_chain", "compliance.rs")?,
        &file,
        src_root,
        "fixture",
    ))?;
    assert!(findings.iter().any(|f| {
        *f.rule_id() == InternalErrorComplianceId::StringifyForeign001
            && f.context().contains("stringify_foreign")
    }));
    Ok(())
}

#[test]
fn discard_typed_error_is_compliance_violation() -> miette::Result<()> {
    let src_root = Path::new("tests/fixtures/quality/internal_error_chain");
    let file = src_root.join("compliance.rs");
    let findings = support::library(scan_compliance_rust_source(
        &support::read_quality_fixture("internal_error_chain", "compliance.rs")?,
        &file,
        src_root,
        "fixture",
    ))?;
    assert!(findings.iter().any(|f| {
        *f.rule_id() == InternalErrorComplianceId::DiscardTyped001
            && f.context().contains("discard_typed")
    }));
    assert!(findings.iter().any(|f| {
        *f.rule_id() == InternalErrorComplianceId::DiscardTyped001
            && f.context().contains("if_let_discard")
    }));
    Ok(())
}

#[test]
fn preserved_foreign_propagation_is_not_compliance_violation() -> miette::Result<()> {
    let src_root = Path::new("tests/fixtures/quality/internal_error_chain");
    let file = src_root.join("compliance.rs");
    let findings = support::library(scan_compliance_rust_source(
        &support::read_quality_fixture("internal_error_chain", "compliance.rs")?,
        &file,
        src_root,
        "fixture",
    ))?;
    assert!(!findings.iter().any(|f| f.context().contains("preserved")));
    Ok(())
}

#[test]
fn ok_or_else_question_mark_is_internal_origin() -> miette::Result<()> {
    let finding = elicit_doc::ErrorSiteFinding::new(
        "fixture".to_string(),
        ErrorSiteKind::QuestionMark,
        "demo".to_string(),
        Path::new("demo.rs").to_path_buf(),
        1,
        "items.iter().find(…).ok_or_else(…)".to_string(),
        "items.iter().find(…).ok_or_else(…)?".to_string(),
    );
    let partitioned = elicit_doc::partition_error_site_finding(&finding, "fixture");
    assert_eq!(*partitioned.origin_class(), ErrorOriginClass::Internal);
    Ok(())
}

#[test]
fn crate_path_question_mark_is_internal_origin() -> miette::Result<()> {
    let finding = elicit_doc::ErrorSiteFinding::new(
        "elicit_doc".to_string(),
        ErrorSiteKind::QuestionMark,
        "demo".to_string(),
        Path::new("demo.rs").to_path_buf(),
        1,
        "crate::collect::parse_rustdoc_json(…)".to_string(),
        "crate::collect::parse_rustdoc_json(…)?".to_string(),
    );
    let partitioned = elicit_doc::partition_error_site_finding(&finding, "elicit_doc");
    assert_eq!(*partitioned.origin_class(), ErrorOriginClass::Internal);
    Ok(())
}

#[test]
fn scan_elicit_doc_has_internal_error_type_graph() -> miette::Result<()> {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = support::library(scan_crate_internal_error_chain(own, "elicit_doc"))?;
    assert!(report.type_graph().nodes().len() >= 20);
    assert!(*report.type_graph().class_counts().internal_leaf() >= 6);
    assert!(*report.type_graph().class_counts().foreign_bridge() >= 6);
    Ok(())
}

#[test]
fn report_writers_emit_expected_files() -> miette::Result<()> {
    let src_root = Path::new("tests/fixtures/quality/internal_error_chain");
    let type_nodes = support::library(scan_internal_error_type_rust_source(
        &support::read_quality_fixture("internal_error_chain", "type_graph.rs")?,
        &src_root.join("type_graph.rs"),
        src_root,
        "fixture",
    ))?;
    let compliance = support::library(scan_compliance_rust_source(
        &support::read_quality_fixture("internal_error_chain", "compliance.rs")?,
        &src_root.join("compliance.rs"),
        src_root,
        "fixture",
    ))?;
    let report = elicit_doc::InternalErrorChainScanReport::new(
        "fixture".to_string(),
        InternalErrorTypeGraphReport::new("fixture".to_string(), type_nodes),
        InternalErrorComplianceReport::new("fixture".to_string(), compliance),
    );
    let temp = support::tempdir()?;
    let graph_path = temp.path().join("internal-error-type-graph.csv");
    let compliance_path = temp.path().join("internal-error-compliance.csv");
    let checklist_path = temp.path().join("internal-error-chain.checklist.md");
    support::library(write_internal_error_type_graph_csv(&[report.clone()], &graph_path))?;
    support::library(write_internal_error_compliance_csv(&[report.clone()], &compliance_path))?;
    support::library(write_internal_error_chain_checklist(&[report], &checklist_path))?;
    let graph = support::read_to_string(graph_path)?;
    assert!(graph.contains("ERROR-CHAIN-INTERNAL-LEAF"));
    let compliance = support::read_to_string(compliance_path)?;
    assert!(compliance.contains("ERROR-CHAIN-COMPLIANCE"));
    let checklist = support::read_to_string(checklist_path)?;
    assert!(checklist.contains("Internal error chain checklist"));
    Ok(())
}
