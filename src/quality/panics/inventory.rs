//! Data model for panic-source quality scans.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::instrument;

/// Category of panic or hard-fail site detected in source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PanicSourceKind {
    /// `panic!(…)` macro invocation.
    Panic,
    /// `unreachable!(…)` macro invocation.
    Unreachable,
    /// `.expect(…)` method call.
    Expect,
    /// `compile_error!(…)` macro invocation.
    CompileError,
}

impl std::fmt::Display for PanicSourceKind {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Panic => write!(f, "PANIC-SOURCE-PANIC"),
            Self::Unreachable => write!(f, "PANIC-SOURCE-UNREACHABLE"),
            Self::Expect => write!(f, "PANIC-SOURCE-EXPECT"),
            Self::CompileError => write!(f, "PANIC-SOURCE-COMPILE-ERROR"),
        }
    }
}

/// One detected panic, unreachable, expect, or compile_error site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanicFinding {
    pub crate_name: String,
    pub kind: PanicSourceKind,
    pub context: String,
    pub file: PathBuf,
    pub line: u32,
    pub snippet: String,
}

/// All panic-source findings for one crate `src/` tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanicScanReport {
    pub crate_name: String,
    pub findings: Vec<PanicFinding>,
}

/// Count findings by kind for summaries.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PanicKindCounts {
    pub panic: usize,
    pub unreachable: usize,
    pub expect: usize,
    pub compile_error: usize,
}

impl PanicScanReport {
    /// Aggregate counts by kind.
    #[instrument(skip(self))]
    pub fn kind_counts(&self) -> PanicKindCounts {
        let mut counts = PanicKindCounts::default();
        for finding in &self.findings {
            match finding.kind {
                PanicSourceKind::Panic => counts.panic += 1,
                PanicSourceKind::Unreachable => counts.unreachable += 1,
                PanicSourceKind::Expect => counts.expect += 1,
                PanicSourceKind::CompileError => counts.compile_error += 1,
            }
        }
        counts
    }
}

/// Workspace rollup across crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspacePanicsSummary {
    pub total: usize,
    pub panic: usize,
    pub unreachable: usize,
    pub expect: usize,
    pub compile_error: usize,
    pub crates: Vec<PanicCrateSummary>,
}

/// Per-crate rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanicCrateSummary {
    pub crate_name: String,
    pub total: usize,
    pub panic: usize,
    pub unreachable: usize,
    pub expect: usize,
    pub compile_error: usize,
}

/// Build workspace summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_panics_summary(reports: &[PanicScanReport]) -> WorkspacePanicsSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut total = 0usize;
    let mut panic = 0usize;
    let mut unreachable = 0usize;
    let mut expect = 0usize;
    let mut compile_error = 0usize;

    for report in reports {
        let counts = report.kind_counts();
        total += report.findings.len();
        panic += counts.panic;
        unreachable += counts.unreachable;
        expect += counts.expect;
        compile_error += counts.compile_error;
        crates.push(PanicCrateSummary {
            crate_name: report.crate_name.clone(),
            total: report.findings.len(),
            panic: counts.panic,
            unreachable: counts.unreachable,
            expect: counts.expect,
            compile_error: counts.compile_error,
        });
    }

    crates.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));

    WorkspacePanicsSummary {
        total,
        panic,
        unreachable,
        expect,
        compile_error,
        crates,
    }
}
