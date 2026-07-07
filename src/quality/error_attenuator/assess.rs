//! Join foreign-error typing with positive/negative chain probes.

use std::collections::HashMap;
use std::path::PathBuf;

use tracing::instrument;

use crate::quality::error_attenuator::{
    ErrorHandlingResolutionId, ForeignErrorAttenuationFinding, ForeignErrorAttenuationReport,
    ForeignErrorHandlingClass,
};
use crate::quality::error_chain::{ErrorChainFinding, ErrorChainProbeId, ErrorChainScanReport};
use crate::quality::error_sites::{ErrorSiteKind, ForeignErrorTypeReport};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SiteKey {
    file: PathBuf,
    line: u32,
}

/// Merge typed foreign sites with chain-preservation probe results.
#[instrument(skip(foreign_report, chain_report), fields(crate_name = %foreign_report.crate_name))]
pub fn build_foreign_error_attenuation_report(
    foreign_report: &ForeignErrorTypeReport,
    chain_report: &ErrorChainScanReport,
) -> ForeignErrorAttenuationReport {
    let preserved_by_site = index_preserved_propagation_sites(chain_report);
    let findings = foreign_report
        .findings
        .iter()
        .map(|foreign| classify_foreign_site(foreign, &preserved_by_site))
        .collect();

    ForeignErrorAttenuationReport {
        crate_name: foreign_report.crate_name.clone(),
        findings,
    }
}

#[instrument(skip(chain_report))]
fn index_preserved_propagation_sites(
    chain_report: &ErrorChainScanReport,
) -> HashMap<SiteKey, ErrorChainFinding> {
    let mut map = HashMap::new();
    for finding in &chain_report.findings {
        if !is_propagation_probe(finding.rule_id) {
            continue;
        }
        map.insert(
            SiteKey {
                file: finding.file.clone(),
                line: finding.line,
            },
            finding.clone(),
        );
    }
    map
}

#[instrument(skip(rule_id))]
fn is_propagation_probe(rule_id: ErrorChainProbeId) -> bool {
    matches!(
        rule_id,
        ErrorChainProbeId::PreservedQuestionMark001 | ErrorChainProbeId::PreservedMapErr001
    )
}

#[instrument(skip(foreign, preserved_by_site))]
fn classify_foreign_site(
    foreign: &crate::quality::error_sites::ForeignErrorTypeFinding,
    preserved_by_site: &HashMap<SiteKey, ErrorChainFinding>,
) -> ForeignErrorAttenuationFinding {
    let key = SiteKey {
        file: foreign.file.clone(),
        line: foreign.line,
    };
    if let Some(preserved) = preserved_by_site.get(&key) {
        return ForeignErrorAttenuationFinding {
            crate_name: foreign.crate_name.clone(),
            foreign_error_type: foreign.foreign_error_type.clone(),
            inference_rule_id: foreign.rule_id.clone(),
            confidence: foreign.confidence,
            handling_class: ForeignErrorHandlingClass::ChainPreserved,
            resolution_id: ErrorHandlingResolutionId::MaintainExemplar,
            resolution: "Reference pattern — preserve wrapper `source` field and umbrella \
                          `ErrorKind` payload; keep chain-preserving `?` or `map_err`."
                .to_string(),
            kind: foreign.kind,
            context: foreign.context.clone(),
            file: foreign.file.clone(),
            line: foreign.line,
            source_snippet: foreign.source_snippet.clone(),
            site_snippet: foreign.site_snippet.clone(),
            good_pattern: preserved.snippet.clone(),
            bad_pattern: String::new(),
        };
    }

    if foreign.chain_break {
        let (resolution_id, resolution, good_pattern) =
            chain_break_resolution(&foreign.foreign_error_type, &foreign.source_snippet);
        return ForeignErrorAttenuationFinding {
            crate_name: foreign.crate_name.clone(),
            foreign_error_type: foreign.foreign_error_type.clone(),
            inference_rule_id: foreign.rule_id.clone(),
            confidence: foreign.confidence,
            handling_class: ForeignErrorHandlingClass::ChainBreak,
            resolution_id,
            resolution,
            kind: foreign.kind,
            context: foreign.context.clone(),
            file: foreign.file.clone(),
            line: foreign.line,
            source_snippet: foreign.source_snippet.clone(),
            site_snippet: foreign.site_snippet.clone(),
            good_pattern,
            bad_pattern: foreign.site_snippet.clone(),
        };
    }

    if foreign.kind == ErrorSiteKind::QuestionMark {
        if foreign.source_snippet.contains(".ok(") || foreign.site_snippet.contains(".ok(") {
            return neutral_finding(foreign);
        }
        let (resolution_id, resolution, good_pattern) =
            pending_infrastructure_resolution(&foreign.foreign_error_type, &foreign.source_snippet);
        return ForeignErrorAttenuationFinding {
            crate_name: foreign.crate_name.clone(),
            foreign_error_type: foreign.foreign_error_type.clone(),
            inference_rule_id: foreign.rule_id.clone(),
            confidence: foreign.confidence,
            handling_class: ForeignErrorHandlingClass::PendingInfrastructure,
            resolution_id,
            resolution,
            kind: foreign.kind,
            context: foreign.context.clone(),
            file: foreign.file.clone(),
            line: foreign.line,
            source_snippet: foreign.source_snippet.clone(),
            site_snippet: foreign.site_snippet.clone(),
            good_pattern,
            bad_pattern: foreign.site_snippet.clone(),
        };
    }

    ForeignErrorAttenuationFinding {
        crate_name: foreign.crate_name.clone(),
        foreign_error_type: foreign.foreign_error_type.clone(),
        inference_rule_id: foreign.rule_id.clone(),
        confidence: foreign.confidence,
        handling_class: ForeignErrorHandlingClass::Neutral,
        resolution_id: ErrorHandlingResolutionId::ManualReview,
        resolution: "Review typed foreign exposure — not a chain-break `map_err` or preserved \
                      propagation site."
            .to_string(),
        kind: foreign.kind,
        context: foreign.context.clone(),
        file: foreign.file.clone(),
        line: foreign.line,
        source_snippet: foreign.source_snippet.clone(),
        site_snippet: foreign.site_snippet.clone(),
        good_pattern: good_pattern_template(&foreign.foreign_error_type, &foreign.source_snippet),
        bad_pattern: foreign.site_snippet.clone(),
    }
}

#[instrument(skip(foreign))]
fn neutral_finding(
    foreign: &crate::quality::error_sites::ForeignErrorTypeFinding,
) -> ForeignErrorAttenuationFinding {
    ForeignErrorAttenuationFinding {
        crate_name: foreign.crate_name.clone(),
        foreign_error_type: foreign.foreign_error_type.clone(),
        inference_rule_id: foreign.rule_id.clone(),
        confidence: foreign.confidence,
        handling_class: ForeignErrorHandlingClass::Neutral,
        resolution_id: ErrorHandlingResolutionId::ManualReview,
        resolution: "Option propagation (`.ok()?`) — not a foreign `Result` chain boundary."
            .to_string(),
        kind: foreign.kind,
        context: foreign.context.clone(),
        file: foreign.file.clone(),
        line: foreign.line,
        source_snippet: foreign.source_snippet.clone(),
        site_snippet: foreign.site_snippet.clone(),
        good_pattern: String::new(),
        bad_pattern: foreign.site_snippet.clone(),
    }
}

#[instrument(skip(foreign_error_type, source_snippet))]
fn chain_break_resolution(
    foreign_error_type: &str,
    source_snippet: &str,
) -> (ErrorHandlingResolutionId, String, String) {
    let wrapper = wrapper_label(foreign_error_type);
    let good = good_pattern_template(foreign_error_type, source_snippet);
    let resolution = format!(
        "Add `{wrapper}Source {{ source: {foreign_error_type} }}`, umbrella \
         `ErrorKind::{wrapper}({wrapper}Source)`, `impl From<{foreign_error_type}> for \
         {wrapper}Source`, then replace stringifying `.map_err` with \
         `.map_err({wrapper}Source::from)?` (or direct `?` once `From` chain is wired)."
    );
    (
        ErrorHandlingResolutionId::ReplaceStringifyingMapErr,
        resolution,
        good,
    )
}

#[instrument(skip(foreign_error_type, source_snippet))]
fn pending_infrastructure_resolution(
    foreign_error_type: &str,
    source_snippet: &str,
) -> (ErrorHandlingResolutionId, String, String) {
    let wrapper = wrapper_label(foreign_error_type);
    let good = format!("{source_snippet}?");
    let resolution = format!(
        "Add `{wrapper}Source`, umbrella `ErrorKind::{wrapper}({wrapper}Source)`, and \
         `impl From<{foreign_error_type}> for {wrapper}Source` (+ `From<{wrapper}Source> for \
         ErrorKind`) so `{good}` preserves the foreign error in `source`."
    );
    (
        ErrorHandlingResolutionId::AddInfrastructureThenQuestionMark,
        resolution,
        good,
    )
}

#[instrument(skip(foreign_error_type, source_snippet))]
fn good_pattern_template(foreign_error_type: &str, source_snippet: &str) -> String {
    let wrapper = wrapper_label(foreign_error_type);
    format!("{source_snippet}.map_err({wrapper}Source::from)?")
}

#[instrument(skip(foreign_error_type))]
fn wrapper_label(foreign_error_type: &str) -> String {
    match foreign_error_type {
        "std::io::Error" => "Io".to_string(),
        "std::fmt::Error" => "Fmt".to_string(),
        "serde_json::Error" => "Serde".to_string(),
        "cargo_metadata::Error" => "CargoMetadata".to_string(),
        "csv::Error" => "Csv".to_string(),
        "syn::Error" => "Syn".to_string(),
        other => other.rsplit("::").nth(1).unwrap_or("Foreign").to_string(),
    }
}
