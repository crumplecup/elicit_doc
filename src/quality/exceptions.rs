//! Documented exceptions for quality scanners (patch-set style).
//!
//! JSON files live at `verif/quality/patches/{scanner}/{crate_name}.json`.
//! Each entry suppresses matching findings from open checklists while still
//! appearing in a documented-exceptions section of generated reports.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::quality::derives::{DeriveFinding, DeriveRuleId, DeriveScanReport, DocumentedDeriveFinding};
use crate::quality::panics::{DocumentedPanicFinding, PanicFinding, PanicScanReport, PanicSourceKind};

/// Quality scanner that supports documented exceptions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QualityScannerId {
    Panics,
    Derives,
}

impl QualityScannerId {
    #[instrument(skip(self))]
    fn dir_name(self) -> &'static str {
        match self {
            Self::Panics => "panics",
            Self::Derives => "derives",
        }
    }
}

/// One documented exception row in a patch file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, derive_getters::Getters)]
pub struct QualityExceptionEntry {
    /// Path relative to the crate root, e.g. `tests/fixtures/quality/panics/panic_sources.rs`.
    file: String,
    /// When set, only findings on this line match. When omitted, the whole file matches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    line: Option<u32>,
    /// When set, only findings of this kind match. When omitted, all kinds in scope match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<PanicSourceKind>,
    /// Human-readable explanation (shown in reports, like coverage patch reasons).
    reason: String,
}

/// One documented exception for a derive-pattern finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, derive_getters::Getters)]
pub struct DeriveExceptionEntry {
    /// Qualified site id, e.g. `error::wrapper::ElicitDocError::new`.
    qualified_name: String,
    /// When set, only findings with this rule match (`new`, `DERIVE-NEW-001`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rule_id: Option<String>,
    /// Human-readable explanation (shown in reports).
    reason: String,
}

/// Loaded exception patch set for one crate and scanner.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QualityExceptionSet {
    entries: Vec<QualityExceptionEntry>,
}

/// Loaded derive-pattern exception patch set for one crate.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeriveExceptionSet {
    entries: Vec<DeriveExceptionEntry>,
}

/// Directory containing per-scanner exception patch sets.
#[instrument(skip(own_root))]
pub fn resolve_quality_patches_dir(own_root: &Path) -> PathBuf {
    own_root.join("verif/quality/patches")
}

/// Load exceptions for one crate/scanner pair. Returns empty when the patch file is missing.
#[instrument(skip(patches_dir, scanner, crate_name))]
pub fn load_quality_exceptions(
    patches_dir: &Path,
    scanner: QualityScannerId,
    crate_name: &str,
) -> QualityExceptionSet {
    let path = patches_dir
        .join(scanner.dir_name())
        .join(format!("{crate_name}.json"));
    if !path.is_file() {
        return QualityExceptionSet::default();
    }

    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "failed to read quality exception patch");
            return QualityExceptionSet::default();
        }
    };

    match serde_json::from_slice::<Vec<QualityExceptionEntry>>(&bytes) {
        Ok(entries) => QualityExceptionSet { entries },
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "failed to parse quality exception patch");
            QualityExceptionSet::default()
        }
    }
}

/// Load derive-pattern exceptions for one crate. Returns empty when the patch file is missing.
#[instrument(skip(patches_dir, crate_name))]
pub fn load_derive_exceptions(patches_dir: &Path, crate_name: &str) -> DeriveExceptionSet {
    let path = patches_dir
        .join(QualityScannerId::Derives.dir_name())
        .join(format!("{crate_name}.json"));
    if !path.is_file() {
        return DeriveExceptionSet::default();
    }

    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "failed to read derive exception patch");
            return DeriveExceptionSet::default();
        }
    };

    match serde_json::from_slice::<Vec<DeriveExceptionEntry>>(&bytes) {
        Ok(entries) => DeriveExceptionSet { entries },
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "failed to parse derive exception patch");
            DeriveExceptionSet::default()
        }
    }
}

impl DeriveExceptionSet {
    /// Reason when `finding` is covered by a patch entry.
    #[instrument(skip(self, finding))]
    pub fn match_derive_reason(&self, finding: &DeriveFinding) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.matches_derive(finding))
            .map(|entry| entry.reason().as_str())
    }
}

impl DeriveExceptionEntry {
    #[instrument(skip(self, finding))]
    fn matches_derive(&self, finding: &DeriveFinding) -> bool {
        if self.qualified_name() != finding.qualified_name() {
            return false;
        }
        if let Some(rule_id) = self.rule_id() {
            return parse_derive_rule_id(rule_id)
                .map(|parsed| parsed == *finding.rule_id())
                .unwrap_or(false);
        }
        true
    }
}

/// Split raw derive scan findings into open items and documented exceptions.
#[instrument(skip(report, exceptions))]
pub fn apply_derives_exceptions(
    report: DeriveScanReport,
    exceptions: &DeriveExceptionSet,
) -> DeriveScanReport {
    let (crate_name, findings, _) = report.into_parts();
    let mut open = Vec::new();
    let mut documented = Vec::new();

    for finding in findings {
        if let Some(reason) = exceptions.match_derive_reason(&finding) {
            documented.push(DocumentedDeriveFinding::new(
                finding,
                reason.to_string(),
            ));
        } else {
            open.push(finding);
        }
    }

    DeriveScanReport::new(crate_name, open, documented)
}

#[instrument(skip(text))]
fn parse_derive_rule_id(text: &str) -> Option<DeriveRuleId> {
    match text.trim() {
        "builder" | "DERIVE-BUILDER-001" => Some(DeriveRuleId::Builder001),
        "getter" | "DERIVE-GETTER-001" => Some(DeriveRuleId::Getter001),
        "setter" | "DERIVE-SETTER-001" => Some(DeriveRuleId::Setter001),
        "new" | "DERIVE-NEW-001" => Some(DeriveRuleId::New001),
        "pub_field" | "DERIVE-PUB-FIELD-001" => Some(DeriveRuleId::PubField001),
        _ => None,
    }
}

impl QualityExceptionSet {
    /// Reason when `finding` is covered by a patch entry.
    #[instrument(skip(self, finding))]
    pub fn match_panic_reason(&self, finding: &PanicFinding) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.matches_panic(finding))
            .map(|entry| entry.reason().as_str())
    }
}

impl QualityExceptionEntry {
    #[instrument(skip(self, finding))]
    fn matches_panic(&self, finding: &PanicFinding) -> bool {
        if !paths_match(self.file(), finding.file()) {
            return false;
        }
        if self.line().is_some_and(|line| *finding.line() != line) {
            return false;
        }
        if self.kind().is_some_and(|kind| *finding.kind() != kind) {
            return false;
        }
        true
    }
}

/// Split raw scan findings into open items and documented exceptions.
#[instrument(skip(report, exceptions))]
pub fn apply_panic_exceptions(
    report: PanicScanReport,
    exceptions: &QualityExceptionSet,
) -> PanicScanReport {
    let (crate_name, findings, _) = report.into_parts();
    let mut open = Vec::new();
    let mut documented = Vec::new();

    for finding in findings {
        if let Some(reason) = exceptions.match_panic_reason(&finding) {
            documented.push(DocumentedPanicFinding::new(
                finding,
                reason.to_string(),
            ));
        } else {
            open.push(finding);
        }
    }

    PanicScanReport::new(crate_name, open, documented)
}

/// Parse a panic-source kind from patch JSON (`"panic"`, `"PANIC-SOURCE-PANIC"`, …).
#[instrument(skip(text))]
pub fn parse_panic_source_kind(text: &str) -> ElicitDocResult<PanicSourceKind> {
    match text.trim() {
        "panic" | "PANIC-SOURCE-PANIC" => Ok(PanicSourceKind::Panic),
        "unreachable" | "PANIC-SOURCE-UNREACHABLE" => Ok(PanicSourceKind::Unreachable),
        "expect" | "PANIC-SOURCE-EXPECT" => Ok(PanicSourceKind::Expect),
        "unwrap" | "PANIC-SOURCE-UNWRAP" => Ok(PanicSourceKind::Unwrap),
        "compile_error" | "compile-error" | "PANIC-SOURCE-COMPILE-ERROR" => {
            Ok(PanicSourceKind::CompileError)
        }
        other => Err(crate::error::ElicitDocError::invariant(format!(
            "unknown panic source kind in quality patch: {other}"
        ))),
    }
}

#[instrument(skip(patch_path, finding_path))]
fn paths_match(patch_path: &str, finding_path: &Path) -> bool {
    normalize_rel_path(Path::new(patch_path)) == normalize_rel_path(finding_path)
}

#[instrument(skip(path))]
fn normalize_rel_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
