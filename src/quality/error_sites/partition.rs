//! Heuristic partition of error sites into internal vs foreign origins.

use tracing::instrument;

use crate::quality::error_sites::{
    ErrorOriginClass, ErrorSiteFinding, ErrorSiteKind, ErrorSitePartitionReport,
    ErrorSiteScanReport, PartitionedErrorSiteFinding,
};

/// Classify every finding in a scan report.
#[instrument(skip(findings), fields(crate_name, count = findings.len()))]
pub fn partition_error_site_findings(
    findings: &[ErrorSiteFinding],
    crate_name: &str,
) -> Vec<PartitionedErrorSiteFinding> {
    findings
        .iter()
        .map(|finding| partition_error_site_finding(finding, crate_name))
        .collect()
}

/// Classify one error site row from Phase 1 inventory.
#[instrument(skip(finding), fields(crate_name, kind = %finding.kind, line = finding.line))]
pub fn partition_error_site_finding(
    finding: &ErrorSiteFinding,
    crate_name: &str,
) -> PartitionedErrorSiteFinding {
    let (origin_class, origin_detail, rationale) = classify_origin(finding, crate_name);
    PartitionedErrorSiteFinding {
        crate_name: finding.crate_name.clone(),
        kind: finding.kind,
        context: finding.context.clone(),
        file: finding.file.clone(),
        line: finding.line,
        source_snippet: finding.source_snippet.clone(),
        site_snippet: finding.site_snippet.clone(),
        origin_class,
        origin_detail,
        rationale,
    }
}

#[instrument(skip(finding), fields(crate_name))]
fn classify_origin(
    finding: &ErrorSiteFinding,
    crate_name: &str,
) -> (ErrorOriginClass, String, String) {
    let source = finding.source_snippet.as_str();
    let site = finding.site_snippet.as_str();

    if mentions_crate_error(source, site) {
        return (
            ErrorOriginClass::Internal,
            "ElicitDocError".to_string(),
            "explicit crate error constructor".to_string(),
        );
    }

    if is_internal_propagation(source, site, crate_name) {
        return (
            ErrorOriginClass::Internal,
            crate_name.to_string(),
            "same-crate error propagation or Option-to-domain-error conversion".to_string(),
        );
    }

    if is_opaque_snippet(source) {
        return (
            ErrorOriginClass::Edge,
            "opaque".to_string(),
            "source expression not resolved by syn scan".to_string(),
        );
    }

    match finding.kind {
        ErrorSiteKind::ReturnErr => {
            if source.contains("ElicitDocError") {
                (
                    ErrorOriginClass::Internal,
                    "ElicitDocError".to_string(),
                    "return Err with crate error constructor".to_string(),
                )
            } else {
                (
                    ErrorOriginClass::Edge,
                    "unknown-return".to_string(),
                    "return Err payload not resolved from snippet".to_string(),
                )
            }
        }
        ErrorSiteKind::OkOr => (
            ErrorOriginClass::Internal,
            "ElicitDocError".to_string(),
            "Option::ok_or constructs crate error in this codebase".to_string(),
        ),
        ErrorSiteKind::QuestionMark if source.contains(".map_err") => (
            ErrorOriginClass::Internal,
            "ElicitDocResult".to_string(),
            "propagation after map_err conversion".to_string(),
        ),
        ErrorSiteKind::MapErr => {
            classify_call_source(source, crate_name, "foreign Result before map_err")
        }
        ErrorSiteKind::QuestionMark | ErrorSiteKind::IfLetErr | ErrorSiteKind::MatchErr => {
            classify_call_source(source, crate_name, "Result-bearing expression")
        }
    }
}

#[instrument(skip(source, crate_name, context_label))]
fn classify_call_source(
    source: &str,
    crate_name: &str,
    context_label: &str,
) -> (ErrorOriginClass, String, String) {
    if source.starts_with("writeln!(…)")
        || source.starts_with("write!(…)")
        || source.contains("writeln!(…)")
        || source.contains("write!(…)")
    {
        return (
            ErrorOriginClass::Other,
            "std".to_string(),
            format!("{context_label}; std formatting macro"),
        );
    }

    if source.contains("std::") {
        let detail = extract_path_root(source).unwrap_or_else(|| "std".to_string());
        return (
            ErrorOriginClass::Other,
            detail,
            format!("{context_label}; std library path"),
        );
    }

    if source.contains("crate::") || source.contains(&format!("{crate_name}::")) {
        return (
            ErrorOriginClass::Internal,
            crate_name.to_string(),
            format!("{context_label}; same-crate path"),
        );
    }

    if is_bare_local_call(source) {
        return (
            ErrorOriginClass::Internal,
            "crate-local".to_string(),
            format!("{context_label}; unqualified fn call"),
        );
    }

    if let Some(root) = extract_path_root(source) {
        if matches!(root.as_str(), "std" | "core" | "alloc") {
            return (
                ErrorOriginClass::Other,
                root,
                format!("{context_label}; standard library path"),
            );
        }
        return (
            ErrorOriginClass::Other,
            root,
            format!("{context_label}; third-party crate path"),
        );
    }

    if source.contains('.') {
        return (
            ErrorOriginClass::Edge,
            "method-call".to_string(),
            format!("{context_label}; receiver type not resolved"),
        );
    }

    (
        ErrorOriginClass::Edge,
        "unknown".to_string(),
        format!("{context_label}; could not classify from snippet"),
    )
}

#[instrument(skip(source, site))]
fn mentions_crate_error(source: &str, site: &str) -> bool {
    for snippet in [source, site] {
        if snippet.contains("ElicitDocError") {
            return true;
        }
        for constructor in [
            "::invariant(",
            "::cargo_invocation(",
            "::artifact_detail(",
            "::cargo_metadata_detail(",
            "::artifact_missing(",
            "::rustdoc_missing(",
        ] {
            if snippet.contains(constructor) {
                return true;
            }
        }
    }
    false
}

#[instrument(skip(source, site, crate_name))]
fn is_internal_propagation(source: &str, site: &str, crate_name: &str) -> bool {
    if site.contains("ok_or(") || site.contains("ok_or_else(") {
        return true;
    }
    if source.contains("ok_or(") || source.contains("ok_or_else(") {
        return true;
    }
    if source.contains("crate::") || source.contains(&format!("{crate_name}::")) {
        return true;
    }
    false
}

#[instrument(skip(source))]
fn is_opaque_snippet(source: &str) -> bool {
    source == "…" || source.starts_with("…")
}

#[instrument(skip(source))]
fn is_bare_local_call(source: &str) -> bool {
    let Some(head) = source.split('(').next() else {
        return false;
    };
    let head = head.trim();
    if head.contains("::") || head.contains('.') || head.ends_with('!') {
        return false;
    }
    head.chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_lowercase() || ch == '_')
}

#[instrument(skip(source))]
fn extract_path_root(source: &str) -> Option<String> {
    let before_paren = source.split('(').next()?.trim();
    let path_prefix = before_paren.split('.').next()?.trim();
    let root_end = path_prefix.find("::")?;
    Some(path_prefix[..root_end].to_string())
}

/// Build a Phase 2 partition report from a Phase 1 scan report.
#[instrument(skip(report), fields(crate_name = %report.crate_name))]
pub fn build_error_site_partition_report(report: &ErrorSiteScanReport) -> ErrorSitePartitionReport {
    ErrorSitePartitionReport {
        crate_name: report.crate_name.clone(),
        findings: partition_error_site_findings(&report.findings, &report.crate_name),
    }
}
