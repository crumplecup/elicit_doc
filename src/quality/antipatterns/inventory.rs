//! Data model for antipattern quality scans.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::instrument;

/// Stable rule identifier for an antipattern probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AntipatternRuleId {
    /// `Box<dyn Error>` (or `Box<dyn std::error::Error>`) used as an error carrier.
    BoxDynError001,
}

impl std::fmt::Display for AntipatternRuleId {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BoxDynError001 => write!(f, "ANTIPATTERN-BOX-DYN-ERROR-001"),
        }
    }
}

/// One detected antipattern site in source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AntipatternFinding {
    pub crate_name: String,
    pub rule_id: AntipatternRuleId,
    pub context: String,
    pub file: PathBuf,
    pub line: u32,
    pub snippet: String,
}

/// All antipattern findings for one crate `src/` tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AntipatternScanReport {
    pub crate_name: String,
    pub findings: Vec<AntipatternFinding>,
}

/// Count findings by rule for summaries.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AntipatternRuleCounts {
    pub box_dyn_error: usize,
}

impl AntipatternScanReport {
    /// Aggregate counts by rule.
    #[instrument(skip(self))]
    pub fn rule_counts(&self) -> AntipatternRuleCounts {
        let mut counts = AntipatternRuleCounts::default();
        for finding in &self.findings {
            match finding.rule_id {
                AntipatternRuleId::BoxDynError001 => counts.box_dyn_error += 1,
            }
        }
        counts
    }
}

/// Workspace rollup across crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceAntipatternsSummary {
    pub total: usize,
    pub box_dyn_error: usize,
    pub crates: Vec<AntipatternCrateSummary>,
}

/// Per-crate rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AntipatternCrateSummary {
    pub crate_name: String,
    pub total: usize,
    pub box_dyn_error: usize,
}

/// Build workspace summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_antipatterns_summary(
    reports: &[AntipatternScanReport],
) -> WorkspaceAntipatternsSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut total = 0usize;
    let mut box_dyn_error = 0usize;

    for report in reports {
        let counts = report.rule_counts();
        total += report.findings.len();
        box_dyn_error += counts.box_dyn_error;
        crates.push(AntipatternCrateSummary {
            crate_name: report.crate_name.clone(),
            total: report.findings.len(),
            box_dyn_error: counts.box_dyn_error,
        });
    }

    crates.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));

    WorkspaceAntipatternsSummary {
        total,
        box_dyn_error,
        crates,
    }
}
