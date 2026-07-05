//! Gap assessment and workspace rollups for tracing scans.

use tracing::instrument;

use crate::quality::{FunctionRecord, ScanReport};

/// Functions missing `#[instrument]` in one crate scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapReport {
    pub crate_name: String,
    pub gaps: Vec<FunctionRecord>,
    pub total: usize,
    pub instrumented: usize,
}

/// Per-crate totals for summary output.
#[derive(Debug, Clone, PartialEq)]
pub struct CrateTracingSummary {
    pub crate_name: String,
    pub total: usize,
    pub instrumented: usize,
    pub gaps: usize,
    pub coverage_pct: f64,
}

/// Workspace-wide tracing instrument totals.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceTracingSummary {
    pub crates: Vec<CrateTracingSummary>,
    pub total: usize,
    pub instrumented: usize,
    pub gaps: usize,
    pub coverage_pct: f64,
}

/// Split one scan into covered vs gap functions.
#[instrument(skip(report), fields(crate_name = %report.crate_name, total = report.records.len()))]
pub fn assess_scan(report: &ScanReport) -> GapReport {
    let total = report.records.len();
    let gaps: Vec<FunctionRecord> = report
        .records
        .iter()
        .filter(|record| !record.instrumented)
        .cloned()
        .collect();
    let instrumented = total.saturating_sub(gaps.len());
    GapReport {
        crate_name: report.crate_name.clone(),
        gaps,
        total,
        instrumented,
    }
}

/// Aggregate multiple crate scans for summary output.
#[instrument(skip(reports), fields(crate_count = reports.len()))]
pub fn build_workspace_summary(reports: &[ScanReport]) -> WorkspaceTracingSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut total = 0usize;
    let mut instrumented = 0usize;

    for report in reports {
        let gap_report = assess_scan(report);
        total += gap_report.total;
        instrumented += gap_report.instrumented;
        crates.push(CrateTracingSummary {
            crate_name: gap_report.crate_name,
            total: gap_report.total,
            instrumented: gap_report.instrumented,
            gaps: gap_report.gaps.len(),
            coverage_pct: coverage_pct(gap_report.instrumented, gap_report.total),
        });
    }

    crates.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));
    let gaps = total.saturating_sub(instrumented);
    WorkspaceTracingSummary {
        crates,
        total,
        instrumented,
        gaps,
        coverage_pct: coverage_pct(instrumented, total),
    }
}

#[instrument(fields(instrumented, total))]
fn coverage_pct(instrumented: usize, total: usize) -> f64 {
    if total == 0 {
        100.0
    } else {
        (instrumented as f64 / total as f64) * 100.0
    }
}
