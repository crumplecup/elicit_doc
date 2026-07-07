//! Data model for error-site inventory scans (intermediate artifact).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::instrument;

/// Partition bucket for a Phase 1 error site row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorOriginClass {
    /// Crate-local `ElicitDocError` / `ElicitDocResult` propagation or construction.
    Internal,
    /// Std or third-party `Result` error before conversion.
    Other,
    /// Opaque receiver, unresolved callee, or ambiguous inference.
    Edge,
}

impl std::fmt::Display for ErrorOriginClass {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Internal => write!(f, "ERROR-ORIGIN-INTERNAL"),
            Self::Other => write!(f, "ERROR-ORIGIN-OTHER"),
            Self::Edge => write!(f, "ERROR-ORIGIN-EDGE"),
        }
    }
}

/// Phase 1 error site row plus Phase 2 partition metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartitionedErrorSiteFinding {
    pub crate_name: String,
    pub kind: ErrorSiteKind,
    pub context: String,
    pub file: PathBuf,
    pub line: u32,
    pub source_snippet: String,
    pub site_snippet: String,
    pub origin_class: ErrorOriginClass,
    /// Short label: `std`, `serde_json`, `ElicitDocError`, `crate-local`, etc.
    pub origin_detail: String,
    /// Human-readable heuristic rationale.
    pub rationale: String,
}

/// Partitioned findings for one crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorSitePartitionReport {
    pub crate_name: String,
    pub findings: Vec<PartitionedErrorSiteFinding>,
}

/// Count partitioned rows by origin class.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ErrorOriginClassCounts {
    pub internal: usize,
    pub other: usize,
    pub edge: usize,
}

impl ErrorSitePartitionReport {
    /// Aggregate counts by origin class.
    #[instrument(skip(self))]
    pub fn origin_counts(&self) -> ErrorOriginClassCounts {
        let mut counts = ErrorOriginClassCounts::default();
        for finding in &self.findings {
            match finding.origin_class {
                ErrorOriginClass::Internal => counts.internal += 1,
                ErrorOriginClass::Other => counts.other += 1,
                ErrorOriginClass::Edge => counts.edge += 1,
            }
        }
        counts
    }
}

/// Workspace rollup for partitioned error sites.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceErrorSitePartitionSummary {
    pub total: usize,
    pub internal: usize,
    pub other: usize,
    pub edge: usize,
    pub foreign_pool: usize,
    pub crates: Vec<ErrorSitePartitionCrateSummary>,
}

/// Per-crate partition rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorSitePartitionCrateSummary {
    pub crate_name: String,
    pub total: usize,
    pub internal: usize,
    pub other: usize,
    pub edge: usize,
    pub foreign_pool: usize,
}

/// Build workspace partition summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_error_site_partition_summary(
    reports: &[ErrorSitePartitionReport],
) -> WorkspaceErrorSitePartitionSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut total = 0usize;
    let mut internal = 0usize;
    let mut other = 0usize;
    let mut edge = 0usize;

    for report in reports {
        let counts = report.origin_counts();
        total += report.findings.len();
        internal += counts.internal;
        other += counts.other;
        edge += counts.edge;
        let foreign_pool = counts.other + counts.edge;
        crates.push(ErrorSitePartitionCrateSummary {
            crate_name: report.crate_name.clone(),
            total: report.findings.len(),
            internal: counts.internal,
            other: counts.other,
            edge: counts.edge,
            foreign_pool,
        });
    }

    crates.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));

    WorkspaceErrorSitePartitionSummary {
        total,
        internal,
        other,
        edge,
        foreign_pool: other + edge,
        crates,
    }
}

/// How an error enters or moves through control flow at this site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorSiteKind {
    /// `expr?` propagates a `Result` error.
    QuestionMark,
    /// `expr.map_err(…)` converts a `Result` error at the call site.
    MapErr,
    /// `return Err(…)` returns an error value.
    ReturnErr,
    /// `if let Err(…) = expr` binds an error from a `Result`.
    IfLetErr,
    /// `match expr { Err(…) => … }` binds an error from a `Result`.
    MatchErr,
    /// `option.ok_or(…)` or `option.ok_or_else(…)` constructs a `Result` error.
    OkOr,
}

impl std::fmt::Display for ErrorSiteKind {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::QuestionMark => write!(f, "ERROR-SITE-QUESTION-MARK"),
            Self::MapErr => write!(f, "ERROR-SITE-MAP-ERR"),
            Self::ReturnErr => write!(f, "ERROR-SITE-RETURN-ERR"),
            Self::IfLetErr => write!(f, "ERROR-SITE-IF-LET-ERR"),
            Self::MatchErr => write!(f, "ERROR-SITE-MATCH-ERR"),
            Self::OkOr => write!(f, "ERROR-SITE-OK-OR"),
        }
    }
}

/// One error-producing or error-handling site in source.
///
/// This is an **intermediate** inventory row: partition into internal vs foreign
/// error origins is a follow-up pass (`origin` stays unset here).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorSiteFinding {
    pub crate_name: String,
    pub kind: ErrorSiteKind,
    pub context: String,
    pub file: PathBuf,
    pub line: u32,
    /// Expression whose `Result` (or constructed error) is involved — callee / receiver.
    pub source_snippet: String,
    /// Full site for human review (`?`, `.map_err(…)`, `return Err(…)`, etc.).
    pub site_snippet: String,
}

/// All error-site findings for one crate `src/` tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorSiteScanReport {
    pub crate_name: String,
    pub findings: Vec<ErrorSiteFinding>,
}

/// Count findings by site kind for summaries.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ErrorSiteKindCounts {
    pub question_mark: usize,
    pub map_err: usize,
    pub return_err: usize,
    pub if_let_err: usize,
    pub match_err: usize,
    pub ok_or: usize,
}

impl ErrorSiteScanReport {
    /// Aggregate counts by site kind.
    #[instrument(skip(self))]
    pub fn kind_counts(&self) -> ErrorSiteKindCounts {
        let mut counts = ErrorSiteKindCounts::default();
        for finding in &self.findings {
            match finding.kind {
                ErrorSiteKind::QuestionMark => counts.question_mark += 1,
                ErrorSiteKind::MapErr => counts.map_err += 1,
                ErrorSiteKind::ReturnErr => counts.return_err += 1,
                ErrorSiteKind::IfLetErr => counts.if_let_err += 1,
                ErrorSiteKind::MatchErr => counts.match_err += 1,
                ErrorSiteKind::OkOr => counts.ok_or += 1,
            }
        }
        counts
    }
}

/// Workspace rollup across crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceErrorSitesSummary {
    pub total: usize,
    pub question_mark: usize,
    pub map_err: usize,
    pub return_err: usize,
    pub if_let_err: usize,
    pub match_err: usize,
    pub ok_or: usize,
    pub crates: Vec<ErrorSiteCrateSummary>,
}

/// Per-crate rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorSiteCrateSummary {
    pub crate_name: String,
    pub total: usize,
    pub question_mark: usize,
    pub map_err: usize,
    pub return_err: usize,
    pub if_let_err: usize,
    pub match_err: usize,
    pub ok_or: usize,
}

/// Build workspace summary from per-crate reports.
#[instrument(skip(reports))]
pub fn build_workspace_error_sites_summary(
    reports: &[ErrorSiteScanReport],
) -> WorkspaceErrorSitesSummary {
    let mut crates = Vec::with_capacity(reports.len());
    let mut total = 0usize;
    let mut question_mark = 0usize;
    let mut map_err = 0usize;
    let mut return_err = 0usize;
    let mut if_let_err = 0usize;
    let mut match_err = 0usize;
    let mut ok_or = 0usize;

    for report in reports {
        let counts = report.kind_counts();
        total += report.findings.len();
        question_mark += counts.question_mark;
        map_err += counts.map_err;
        return_err += counts.return_err;
        if_let_err += counts.if_let_err;
        match_err += counts.match_err;
        ok_or += counts.ok_or;
        crates.push(ErrorSiteCrateSummary {
            crate_name: report.crate_name.clone(),
            total: report.findings.len(),
            question_mark: counts.question_mark,
            map_err: counts.map_err,
            return_err: counts.return_err,
            if_let_err: counts.if_let_err,
            match_err: counts.match_err,
            ok_or: counts.ok_or,
        });
    }

    crates.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));

    WorkspaceErrorSitesSummary {
        total,
        question_mark,
        map_err,
        return_err,
        if_let_err,
        match_err,
        ok_or,
        crates,
    }
}

/// Confidence for a pattern-based foreign error type inference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ForeignTypeConfidence {
    /// Path or method signature matched a curated rule.
    High,
    /// Heuristic method-name match on an unresolved receiver.
    Medium,
}

impl std::fmt::Display for ForeignTypeConfidence {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::High => write!(f, "FOREIGN-TYPE-CONFIDENCE-HIGH"),
            Self::Medium => write!(f, "FOREIGN-TYPE-CONFIDENCE-MEDIUM"),
        }
    }
}

/// One site with an inferred std / third-party error type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForeignErrorTypeFinding {
    pub crate_name: String,
    pub foreign_error_type: String,
    pub rule_id: String,
    pub confidence: ForeignTypeConfidence,
    /// `true` when `.map_err(…)` converts the foreign error (chain break point).
    pub chain_break: bool,
    pub kind: ErrorSiteKind,
    pub context: String,
    pub file: PathBuf,
    pub line: u32,
    pub source_snippet: String,
    pub site_snippet: String,
}

/// Inferred foreign error types for one crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForeignErrorTypeReport {
    pub crate_name: String,
    pub findings: Vec<ForeignErrorTypeFinding>,
}

/// Per foreign error type rollup row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignErrorTypeSummaryRow {
    pub foreign_error_type: String,
    pub chain_breaks: usize,
    pub total: usize,
}

/// Workspace rollup for inferred foreign error types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceForeignErrorTypeSummary {
    pub inferred_sites: usize,
    pub chain_breaks: usize,
    pub types: Vec<ForeignErrorTypeSummaryRow>,
}

/// Build workspace summary from per-crate foreign type reports.
#[instrument(skip(reports))]
pub fn build_workspace_foreign_error_type_summary(
    reports: &[ForeignErrorTypeReport],
) -> WorkspaceForeignErrorTypeSummary {
    let mut by_type: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut inferred_sites = 0usize;
    let mut chain_breaks = 0usize;

    for report in reports {
        for finding in &report.findings {
            inferred_sites += 1;
            if finding.chain_break {
                chain_breaks += 1;
            }
            let entry = by_type
                .entry(finding.foreign_error_type.clone())
                .or_default();
            entry.1 += 1;
            if finding.chain_break {
                entry.0 += 1;
            }
        }
    }

    let mut types: Vec<ForeignErrorTypeSummaryRow> = by_type
        .into_iter()
        .map(
            |(foreign_error_type, (chain_break_count, total))| ForeignErrorTypeSummaryRow {
                foreign_error_type,
                chain_breaks: chain_break_count,
                total,
            },
        )
        .collect();
    types.sort_by(|a, b| {
        b.chain_breaks
            .cmp(&a.chain_breaks)
            .then(b.total.cmp(&a.total))
            .then(a.foreign_error_type.cmp(&b.foreign_error_type))
    });

    WorkspaceForeignErrorTypeSummary {
        inferred_sites,
        chain_breaks,
        types,
    }
}
