//! Data model for `#[allow(...)]` quality scans.

use std::path::{Path, PathBuf};

use derive_getters::Getters;
use serde::{Deserialize, Serialize};
use tracing::instrument;

/// Stable rule identifier for an allow-attribute probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AllowRuleId {
    /// Any `#[allow(...)]` or `#![allow(...)]` attribute.
    Attr001,
}

impl std::fmt::Display for AllowRuleId {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Attr001 => write!(f, "ALLOW-ATTR-001"),
        }
    }
}

/// One detected `#[allow(...)]` site in source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Getters, derive_new::new)]
#[getter(get = "pub")]
pub struct AllowFinding {
    crate_name: String,
    rule_id: AllowRuleId,
    context: String,
    file: PathBuf,
    line: u32,
    snippet: String,
}

/// All allow-attribute findings for one crate tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Getters, derive_new::new)]
#[getter(get = "pub")]
pub struct AllowScanReport {
    crate_name: String,
    findings: Vec<AllowFinding>,
}

impl AllowScanReport {
    /// Aggregate counts by rule.
    #[instrument(skip(self))]
    pub fn rule_counts(&self) -> AllowRuleCounts {
        let mut counts = AllowRuleCounts::default();
        for finding in self.findings() {
            match finding.rule_id() {
                AllowRuleId::Attr001 => counts.attr += 1,
            }
        }
        counts
    }
}

/// Count findings by rule for summaries.
#[derive(Debug, Clone, PartialEq, Eq, Default, Getters)]
#[getter(get = "pub")]
pub struct AllowRuleCounts {
    attr: usize,
}

/// Workspace rollup across crates.
#[derive(Debug, Clone, PartialEq, Eq, Getters)]
#[getter(get = "pub")]
pub struct WorkspaceAllowsSummary {
    total: usize,
    attr: usize,
    crates: Vec<AllowCrateSummary>,
}

/// Per-crate rollup row.
#[derive(Debug, Clone, PartialEq, Eq, Getters)]
#[getter(get = "pub")]
pub struct AllowCrateSummary {
    crate_name: String,
    total: usize,
    attr: usize,
}

/// Relativize finding paths against `base`.
#[instrument(skip(findings, base))]
pub fn relativize_allow_paths(findings: &mut [AllowFinding], base: &Path) {
    for finding in findings {
        if let Ok(rel) = finding.file.strip_prefix(base) {
            finding.file = rel.to_path_buf();
        }
    }
}

/// Build workspace summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_allows_summary(reports: &[AllowScanReport]) -> WorkspaceAllowsSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut total = 0usize;
    let mut attr = 0usize;

    for report in reports {
        let counts = report.rule_counts();
        total += report.findings().len();
        attr += *counts.attr();
        crates.push(AllowCrateSummary {
            crate_name: report.crate_name().clone(),
            total: report.findings().len(),
            attr: *counts.attr(),
        });
    }

    crates.sort_by(|a, b| a.crate_name().cmp(b.crate_name()));

    WorkspaceAllowsSummary {
        total,
        attr,
        crates,
    }
}
