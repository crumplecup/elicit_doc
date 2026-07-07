//! Data model for internal error type graph and compliance probes.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::instrument;

/// Classification of one node in the crate error type graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InternalErrorNodeClass {
    /// String/path detail variant with no `source()` chain.
    InternalLeaf,
    /// `source` field or manual `Error::source()` points at another crate error type.
    InternalLink,
    /// `*Source` wrapper whose `source` field is a foreign error type.
    ForeignBridge,
    /// Top-level wrapper (e.g. `ElicitDocError`) delegating to an umbrella kind.
    UmbrellaWrapper,
}

impl std::fmt::Display for InternalErrorNodeClass {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InternalLeaf => write!(f, "ERROR-CHAIN-INTERNAL-LEAF"),
            Self::InternalLink => write!(f, "ERROR-CHAIN-INTERNAL-LINK"),
            Self::ForeignBridge => write!(f, "ERROR-CHAIN-FOREIGN-BRIDGE"),
            Self::UmbrellaWrapper => write!(f, "ERROR-CHAIN-INTERNAL-UMBRELLA"),
        }
    }
}

/// Type-graph probe rule identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InternalErrorTypeProbeId {
    /// Enum variant / struct with `detail` or `path: String` and no typed `source`.
    InternalLeaf001,
    /// Named `source:` field typed as a crate-local error type.
    InternalLink001,
    /// Manual `impl Error for T { fn source() … }` returning an inner error.
    InternalNested001,
}

impl std::fmt::Display for InternalErrorTypeProbeId {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InternalLeaf001 => write!(f, "ERROR-CHAIN-INTERNAL-LEAF-001"),
            Self::InternalLink001 => write!(f, "ERROR-CHAIN-INTERNAL-LINK-001"),
            Self::InternalNested001 => write!(f, "ERROR-CHAIN-INTERNAL-NESTED-001"),
        }
    }
}

/// Non-compliant error-handling pattern at a call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InternalErrorComplianceId {
    /// Foreign error stringified in `.map_err` (or nested in a wrapper literal).
    StringifyForeign001,
    /// Typed foreign error discarded in favor of an internal string-leaf constructor.
    DiscardTyped001,
}

impl std::fmt::Display for InternalErrorComplianceId {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StringifyForeign001 => write!(f, "ERROR-CHAIN-COMPLIANCE-STRINGIFY-001"),
            Self::DiscardTyped001 => write!(f, "ERROR-CHAIN-COMPLIANCE-DISCARD-TYPED-001"),
        }
    }
}

/// One row in the static error type graph inventory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalErrorTypeNode {
    pub crate_name: String,
    pub type_path: String,
    pub node_class: InternalErrorNodeClass,
    pub probe_id: InternalErrorTypeProbeId,
    pub source_target: Option<String>,
    pub reaches_foreign: bool,
    pub chain_depth: u32,
    pub file: PathBuf,
    pub line: u32,
    pub snippet: String,
}

/// One non-compliant error-handling site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalErrorComplianceFinding {
    pub crate_name: String,
    pub rule_id: InternalErrorComplianceId,
    pub context: String,
    pub file: PathBuf,
    pub line: u32,
    pub snippet: String,
    pub foreign_error_type: Option<String>,
    pub internal_constructor: Option<String>,
}

/// Type graph scan output for one crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalErrorTypeGraphReport {
    pub crate_name: String,
    pub nodes: Vec<InternalErrorTypeNode>,
}

/// Compliance scan output for one crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalErrorComplianceReport {
    pub crate_name: String,
    pub findings: Vec<InternalErrorComplianceFinding>,
}

/// Combined internal error-chain scan for one crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalErrorChainScanReport {
    pub crate_name: String,
    pub type_graph: InternalErrorTypeGraphReport,
    pub compliance: InternalErrorComplianceReport,
}

/// Count type-graph nodes by class.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InternalErrorNodeClassCounts {
    pub internal_leaf: usize,
    pub internal_link: usize,
    pub foreign_bridge: usize,
    pub umbrella_wrapper: usize,
}

impl InternalErrorTypeGraphReport {
    /// Aggregate node counts by class.
    #[instrument(skip(self))]
    pub fn class_counts(&self) -> InternalErrorNodeClassCounts {
        let mut counts = InternalErrorNodeClassCounts::default();
        for node in &self.nodes {
            match node.node_class {
                InternalErrorNodeClass::InternalLeaf => counts.internal_leaf += 1,
                InternalErrorNodeClass::InternalLink => counts.internal_link += 1,
                InternalErrorNodeClass::ForeignBridge => counts.foreign_bridge += 1,
                InternalErrorNodeClass::UmbrellaWrapper => counts.umbrella_wrapper += 1,
            }
        }
        counts
    }
}

impl InternalErrorComplianceReport {
    /// Count compliance findings by rule.
    #[instrument(skip(self))]
    pub fn stringify_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.rule_id == InternalErrorComplianceId::StringifyForeign001)
            .count()
    }

    /// Count typed-error discard findings.
    #[instrument(skip(self))]
    pub fn discard_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.rule_id == InternalErrorComplianceId::DiscardTyped001)
            .count()
    }
}

/// Workspace rollup for internal error-chain scans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceInternalErrorChainSummary {
    pub type_nodes: usize,
    pub internal_leaves: usize,
    pub internal_links: usize,
    pub foreign_bridges: usize,
    pub compliance_findings: usize,
    pub stringify_violations: usize,
    pub discard_violations: usize,
    pub crates: Vec<InternalErrorChainCrateSummary>,
}

/// Per-crate rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InternalErrorChainCrateSummary {
    pub crate_name: String,
    pub type_nodes: usize,
    pub internal_leaves: usize,
    pub internal_links: usize,
    pub foreign_bridges: usize,
    pub compliance_findings: usize,
    pub stringify_violations: usize,
    pub discard_violations: usize,
}

/// Build workspace summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_internal_error_chain_summary(
    reports: &[InternalErrorChainScanReport],
) -> WorkspaceInternalErrorChainSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut type_nodes = 0usize;
    let mut internal_leaves = 0usize;
    let mut internal_links = 0usize;
    let mut foreign_bridges = 0usize;
    let mut compliance_findings = 0usize;
    let mut stringify_violations = 0usize;
    let mut discard_violations = 0usize;

    for report in reports {
        let counts = report.type_graph.class_counts();
        type_nodes += report.type_graph.nodes.len();
        internal_leaves += counts.internal_leaf;
        internal_links += counts.internal_link + counts.umbrella_wrapper;
        foreign_bridges += counts.foreign_bridge;
        compliance_findings += report.compliance.findings.len();
        stringify_violations += report.compliance.stringify_count();
        discard_violations += report.compliance.discard_count();
        crates.push(InternalErrorChainCrateSummary {
            crate_name: report.crate_name.clone(),
            type_nodes: report.type_graph.nodes.len(),
            internal_leaves: counts.internal_leaf,
            internal_links: counts.internal_link + counts.umbrella_wrapper,
            foreign_bridges: counts.foreign_bridge,
            compliance_findings: report.compliance.findings.len(),
            stringify_violations: report.compliance.stringify_count(),
            discard_violations: report.compliance.discard_count(),
        });
    }

    crates.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));

    WorkspaceInternalErrorChainSummary {
        type_nodes,
        internal_leaves,
        internal_links,
        foreign_bridges,
        compliance_findings,
        stringify_violations,
        discard_violations,
        crates,
    }
}
