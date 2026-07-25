//! Data model for modularity (file and function size) quality scans.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::instrument;

/// What kind of source unit exceeded a size threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModularityKind {
    /// A Rust source file under `src/`.
    File,
    /// A function or method body in source.
    Function,
}

impl std::fmt::Display for ModularityKind {
    #[instrument(skip(self, formatter))]
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File => write!(formatter, "MODULARITY-FILE"),
            Self::Function => write!(formatter, "MODULARITY-FUNCTION"),
        }
    }
}

/// Thresholds controlling inventory vs checklist inclusion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModularityThresholds {
    /// Minimum lines for a file row in the CSV inventory.
    pub file_inventory_min_lines: u32,
    /// Minimum lines for a function row in the CSV inventory.
    pub function_inventory_min_lines: u32,
    /// Minimum lines for a file to appear on the action checklist.
    pub file_checklist_min_lines: u32,
    /// Minimum lines for a function to appear on the action checklist.
    pub function_checklist_min_lines: u32,
}

impl Default for ModularityThresholds {
    #[instrument]
    fn default() -> Self {
        Self {
            file_inventory_min_lines: 500,
            function_inventory_min_lines: 150,
            file_checklist_min_lines: 1000,
            function_checklist_min_lines: 300,
        }
    }
}

impl ModularityThresholds {
    /// Build thresholds with checklist cutoffs only (inventory uses half the checklist values).
    #[instrument]
    pub fn with_checklist_cutoffs(file_checklist_min_lines: u32, function_checklist_min_lines: u32) -> Self {
        Self {
            file_inventory_min_lines: file_checklist_min_lines / 2,
            function_inventory_min_lines: function_checklist_min_lines / 2,
            file_checklist_min_lines,
            function_checklist_min_lines,
        }
    }
}

/// One oversized file or function discovered during a scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModularityFinding {
    pub crate_name: String,
    pub kind: ModularityKind,
    /// Qualified path for functions; empty for files.
    pub context: String,
    pub file: PathBuf,
    pub line: u32,
    pub lines: u32,
}

impl ModularityFinding {
    /// Whether this row qualifies for the action checklist at `thresholds`.
    #[instrument(skip(self, thresholds))]
    pub fn is_checklist_item(&self, thresholds: ModularityThresholds) -> bool {
        match self.kind {
            ModularityKind::File => self.lines >= thresholds.file_checklist_min_lines,
            ModularityKind::Function => self.lines >= thresholds.function_checklist_min_lines,
        }
    }
}

/// All modularity findings for one crate `src/` tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModularityScanReport {
    pub crate_name: String,
    pub thresholds: ModularityThresholds,
    pub findings: Vec<ModularityFinding>,
}

impl ModularityScanReport {
    /// Findings large enough for the action checklist, sorted by size descending.
    #[instrument(skip(self))]
    pub fn checklist_findings(&self) -> Vec<&ModularityFinding> {
        let mut items: Vec<_> = self
            .findings
            .iter()
            .filter(|finding| finding.is_checklist_item(self.thresholds))
            .collect();
        items.sort_by(|left, right| {
            right
                .lines
                .cmp(&left.lines)
                .then_with(|| left.kind.to_string().cmp(&right.kind.to_string()))
                .then_with(|| left.context.cmp(&right.context))
        });
        items
    }

    /// Inventory findings sorted by size descending (includes sub-checklist items).
    #[instrument(skip(self))]
    pub fn inventory_findings(&self) -> Vec<&ModularityFinding> {
        let mut items: Vec<_> = self.findings.iter().collect();
        items.sort_by(|left, right| {
            right
                .lines
                .cmp(&left.lines)
                .then_with(|| left.kind.to_string().cmp(&right.kind.to_string()))
                .then_with(|| left.context.cmp(&right.context))
        });
        items
    }
}

/// Per-crate rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModularityCrateSummary {
    pub crate_name: String,
    pub inventory_total: usize,
    pub checklist_total: usize,
    pub large_files: usize,
    pub large_functions: usize,
    pub largest_file_lines: u32,
    pub largest_function_lines: u32,
}

/// Workspace rollup across crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceModularitySummary {
    pub inventory_total: usize,
    pub checklist_total: usize,
    pub large_files: usize,
    pub large_functions: usize,
    pub crates: Vec<ModularityCrateSummary>,
}

/// Build workspace summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_modularity_summary(
    reports: &[ModularityScanReport],
) -> WorkspaceModularitySummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut inventory_total = 0usize;
    let mut checklist_total = 0usize;
    let mut large_files = 0usize;
    let mut large_functions = 0usize;

    for report in reports {
        let checklist = report.checklist_findings();
        let file_count = checklist
            .iter()
            .filter(|finding| finding.kind == ModularityKind::File)
            .count();
        let function_count = checklist
            .iter()
            .filter(|finding| finding.kind == ModularityKind::Function)
            .count();
        let largest_file_lines = report
            .findings
            .iter()
            .filter(|finding| finding.kind == ModularityKind::File)
            .map(|finding| finding.lines)
            .max()
            .unwrap_or(0);
        let largest_function_lines = report
            .findings
            .iter()
            .filter(|finding| finding.kind == ModularityKind::Function)
            .map(|finding| finding.lines)
            .max()
            .unwrap_or(0);

        inventory_total += report.findings.len();
        checklist_total += checklist.len();
        large_files += file_count;
        large_functions += function_count;
        crates.push(ModularityCrateSummary {
            crate_name: report.crate_name.clone(),
            inventory_total: report.findings.len(),
            checklist_total: checklist.len(),
            large_files: file_count,
            large_functions: function_count,
            largest_file_lines,
            largest_function_lines,
        });
    }

    crates.sort_by(|left, right| left.crate_name.cmp(&right.crate_name));

    WorkspaceModularitySummary {
        inventory_total,
        checklist_total,
        large_files,
        large_functions,
        crates,
    }
}
