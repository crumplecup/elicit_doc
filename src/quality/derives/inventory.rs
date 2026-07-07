//! Data model for derive-pattern quality scans.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::instrument;

/// Rule identifier for a manual pattern that should use a derive crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeriveRuleId {
    /// Hand-written builder type or fluent builder impl.
    Builder001,
    /// Trivial `fn field(&self)` on a private struct field.
    Getter001,
    /// Hand-written `with_*` / `set_*` setter.
    Setter001,
    /// Simple `new()` that could use `derive_new`.
    New001,
    /// Struct with one or more non-private fields.
    PubField001,
}

impl std::fmt::Display for DeriveRuleId {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Builder001 => write!(f, "DERIVE-BUILDER-001"),
            Self::Getter001 => write!(f, "DERIVE-GETTER-001"),
            Self::Setter001 => write!(f, "DERIVE-SETTER-001"),
            Self::New001 => write!(f, "DERIVE-NEW-001"),
            Self::PubField001 => write!(f, "DERIVE-PUB-FIELD-001"),
        }
    }
}

/// One detected manual builder/getter/setter/new candidate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeriveFinding {
    pub crate_name: String,
    pub rule_id: DeriveRuleId,
    pub struct_name: String,
    pub method_name: Option<String>,
    pub qualified_name: String,
    pub recommendation: String,
    pub file: PathBuf,
    pub line: u32,
    pub evidence: String,
}

/// All derive-pattern findings for one crate `src/` tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeriveScanReport {
    pub crate_name: String,
    pub findings: Vec<DeriveFinding>,
}

/// Count findings by rule for summaries.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeriveRuleCounts {
    pub builder: usize,
    pub getter: usize,
    pub setter: usize,
    pub new: usize,
    pub pub_field: usize,
}

impl DeriveScanReport {
    /// Aggregate counts by rule id.
    #[instrument(skip(self))]
    pub fn rule_counts(&self) -> DeriveRuleCounts {
        let mut counts = DeriveRuleCounts::default();
        for finding in &self.findings {
            match finding.rule_id {
                DeriveRuleId::Builder001 => counts.builder += 1,
                DeriveRuleId::Getter001 => counts.getter += 1,
                DeriveRuleId::Setter001 => counts.setter += 1,
                DeriveRuleId::New001 => counts.new += 1,
                DeriveRuleId::PubField001 => counts.pub_field += 1,
            }
        }
        counts
    }
}

/// Workspace rollup across crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceDerivesSummary {
    pub total: usize,
    pub builder: usize,
    pub getter: usize,
    pub setter: usize,
    pub new: usize,
    pub pub_field: usize,
    pub crates: Vec<DeriveCrateSummary>,
}

/// Per-crate rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeriveCrateSummary {
    pub crate_name: String,
    pub total: usize,
    pub builder: usize,
    pub getter: usize,
    pub setter: usize,
    pub new: usize,
    pub pub_field: usize,
}

/// Build workspace summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_derives_summary(reports: &[DeriveScanReport]) -> WorkspaceDerivesSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut total = 0usize;
    let mut builder = 0usize;
    let mut getter = 0usize;
    let mut setter = 0usize;
    let mut new = 0usize;
    let mut pub_field = 0usize;

    for report in reports {
        let counts = report.rule_counts();
        total += report.findings.len();
        builder += counts.builder;
        getter += counts.getter;
        setter += counts.setter;
        new += counts.new;
        pub_field += counts.pub_field;
        crates.push(DeriveCrateSummary {
            crate_name: report.crate_name.clone(),
            total: report.findings.len(),
            builder: counts.builder,
            getter: counts.getter,
            setter: counts.setter,
            new: counts.new,
            pub_field: counts.pub_field,
        });
    }

    crates.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));

    WorkspaceDerivesSummary {
        total,
        builder,
        getter,
        setter,
        new,
        pub_field,
        crates,
    }
}
