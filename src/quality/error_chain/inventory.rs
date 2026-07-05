//! Data model for error-chain preservation probes.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::instrument;

/// Probe rule for preserved foreign error chains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorChainProbeId {
    /// Wrapper struct carries foreign error in a `source` field (not `String`).
    WrapperSourceField001,
    /// Umbrella `ErrorKind` variant payload is a wrapper type (not `String`).
    KindWrapperPayload001,
    /// `impl From<ForeignError> for Wrapper` (or umbrella) bridge.
    FromBridge001,
    /// Foreign `Result` propagated with `?` without stringifying `map_err`.
    PreservedQuestionMark001,
    /// Foreign `Result` converted via chain-preserving `map_err` then `?`.
    PreservedMapErr001,
}

impl std::fmt::Display for ErrorChainProbeId {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrapperSourceField001 => write!(f, "ERROR-CHAIN-WRAPPER-SOURCE-001"),
            Self::KindWrapperPayload001 => write!(f, "ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001"),
            Self::FromBridge001 => write!(f, "ERROR-CHAIN-FROM-BRIDGE-001"),
            Self::PreservedQuestionMark001 => write!(f, "ERROR-CHAIN-PRESERVED-QUESTION-MARK-001"),
            Self::PreservedMapErr001 => write!(f, "ERROR-CHAIN-PRESERVED-MAP-ERR-001"),
        }
    }
}

/// One detected chain-preservation pattern site or type definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorChainFinding {
    pub crate_name: String,
    pub rule_id: ErrorChainProbeId,
    pub context: String,
    pub file: PathBuf,
    pub line: u32,
    pub snippet: String,
    /// Inferred foreign error type when applicable.
    pub foreign_error_type: Option<String>,
}

/// All error-chain findings for one crate `src/` tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorChainScanReport {
    pub crate_name: String,
    pub findings: Vec<ErrorChainFinding>,
}

/// Count findings by probe rule.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ErrorChainProbeCounts {
    pub wrapper_source: usize,
    pub kind_wrapper_payload: usize,
    pub from_bridge: usize,
    pub preserved_question_mark: usize,
    pub preserved_map_err: usize,
}

impl ErrorChainScanReport {
    /// Aggregate counts by probe rule.
    #[instrument]
    pub fn probe_counts(&self) -> ErrorChainProbeCounts {
        let mut counts = ErrorChainProbeCounts::default();
        for finding in &self.findings {
            match finding.rule_id {
                ErrorChainProbeId::WrapperSourceField001 => counts.wrapper_source += 1,
                ErrorChainProbeId::KindWrapperPayload001 => counts.kind_wrapper_payload += 1,
                ErrorChainProbeId::FromBridge001 => counts.from_bridge += 1,
                ErrorChainProbeId::PreservedQuestionMark001 => {
                    counts.preserved_question_mark += 1;
                }
                ErrorChainProbeId::PreservedMapErr001 => counts.preserved_map_err += 1,
            }
        }
        counts
    }

    /// Site-level preserved propagation (`?` or preserving `map_err`).
    #[instrument]
    pub fn preserved_propagation_count(&self) -> usize {
        self.probe_counts().preserved_question_mark + self.probe_counts().preserved_map_err
    }
}

/// Workspace rollup across crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceErrorChainSummary {
    pub total: usize,
    pub preserved_propagation: usize,
    pub infrastructure: usize,
    pub crates: Vec<ErrorChainCrateSummary>,
}

/// Per-crate rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorChainCrateSummary {
    pub crate_name: String,
    pub total: usize,
    pub preserved_propagation: usize,
    pub infrastructure: usize,
}

/// Build workspace summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_error_chain_summary(
    reports: &[ErrorChainScanReport],
) -> WorkspaceErrorChainSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut total = 0usize;
    let mut preserved_propagation = 0usize;
    let mut infrastructure = 0usize;

    for report in reports {
        let counts = report.probe_counts();
        let preserved = report.preserved_propagation_count();
        let infra = counts.wrapper_source
            + counts.kind_wrapper_payload
            + counts.from_bridge;
        total += report.findings.len();
        preserved_propagation += preserved;
        infrastructure += infra;
        crates.push(ErrorChainCrateSummary {
            crate_name: report.crate_name.clone(),
            total: report.findings.len(),
            preserved_propagation: preserved,
            infrastructure: infra,
        });
    }

    crates.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));

    WorkspaceErrorChainSummary {
        total,
        preserved_propagation,
        infrastructure,
        crates,
    }
}
