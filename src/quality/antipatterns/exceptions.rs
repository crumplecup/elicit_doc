//! Documented exceptions for antipattern findings.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::quality::antipatterns::{AntipatternFinding, AntipatternRuleId, AntipatternScanReport};

/// One documented exception row in `verif/quality/patches/antipatterns/{crate}.json`.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, derive_getters::Getters, derive_new::new,
)]
pub struct AntipatternExceptionEntry {
    /// Path relative to the crate root.
    file: String,
    /// When set, only findings on this line match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    line: Option<u32>,
    /// When set, only findings with this rule match (`unused_underscore_arg`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rule_id: Option<String>,
    /// When set, only findings in this qualified context match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    context: Option<String>,
    /// Human-readable explanation shown in the checklist.
    reason: String,
}

/// Loaded antipattern exception patch set for one crate.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AntipatternExceptionSet {
    entries: Vec<AntipatternExceptionEntry>,
}

/// A finding suppressed by a documented exception patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentedAntipatternFinding {
    finding: AntipatternFinding,
    reason: String,
}

impl DocumentedAntipatternFinding {
    /// Build a documented exception row.
    #[instrument]
    pub fn new(finding: AntipatternFinding, reason: String) -> Self {
        Self { finding, reason }
    }

    /// Underlying finding.
    #[instrument(skip(self))]
    pub fn finding(&self) -> &AntipatternFinding {
        &self.finding
    }

    /// Patch reason text.
    #[instrument(skip(self))]
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

/// Scan report split into open checklist items and documented exceptions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AntipatternScanReportWithExceptions {
    crate_name: String,
    open_findings: Vec<AntipatternFinding>,
    documented_findings: Vec<DocumentedAntipatternFinding>,
}

impl AntipatternScanReportWithExceptions {
    /// Crate name for this report.
    #[instrument(skip(self))]
    pub fn crate_name(&self) -> &str {
        &self.crate_name
    }

    /// Findings that still need resolution.
    #[instrument(skip(self))]
    pub fn open_findings(&self) -> &[AntipatternFinding] {
        &self.open_findings
    }

    /// Findings covered by patch entries.
    #[instrument(skip(self))]
    pub fn documented_findings(&self) -> &[DocumentedAntipatternFinding] {
        &self.documented_findings
    }
}

/// Directory containing antipattern exception patch sets.
#[instrument(skip(own_root))]
pub fn resolve_antipattern_patches_dir(own_root: &Path) -> PathBuf {
    own_root.join("verif/quality/patches/antipatterns")
}

/// Load exceptions for one crate. Returns empty when the patch file is missing.
#[instrument(skip(patches_dir, crate_name))]
pub fn load_antipattern_exceptions(
    patches_dir: &Path,
    crate_name: &str,
) -> AntipatternExceptionSet {
    let path = patches_dir.join(format!("{crate_name}.json"));
    if !path.is_file() {
        return AntipatternExceptionSet::default();
    }

    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "failed to read antipattern exception patch");
            return AntipatternExceptionSet::default();
        }
    };

    match serde_json::from_slice::<Vec<AntipatternExceptionEntry>>(&bytes) {
        Ok(entries) => AntipatternExceptionSet { entries },
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "failed to parse antipattern exception patch");
            AntipatternExceptionSet::default()
        }
    }
}

/// Split raw findings into open items and documented exceptions.
#[instrument(skip(report, exceptions))]
pub fn apply_antipattern_exceptions(
    report: AntipatternScanReport,
    exceptions: &AntipatternExceptionSet,
) -> AntipatternScanReportWithExceptions {
    let mut open_findings = Vec::new();
    let mut documented_findings = Vec::new();

    for finding in report.findings {
        if let Some(reason) = exceptions.match_reason(&finding) {
            documented_findings.push(DocumentedAntipatternFinding::new(
                finding,
                reason.to_string(),
            ));
        } else {
            open_findings.push(finding);
        }
    }

    AntipatternScanReportWithExceptions {
        crate_name: report.crate_name,
        open_findings,
        documented_findings,
    }
}

impl AntipatternExceptionSet {
    /// Build a patch set from loaded entries (used in tests and tooling).
    #[instrument(skip(entries))]
    pub fn from_entries(entries: Vec<AntipatternExceptionEntry>) -> Self {
        Self { entries }
    }

    /// Reason when `finding` is covered by a patch entry.
    #[instrument(skip(self, finding))]
    pub fn match_reason(&self, finding: &AntipatternFinding) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.matches(finding))
            .map(|entry| entry.reason().as_str())
    }
}

impl AntipatternExceptionEntry {
    #[instrument(skip(self, finding))]
    fn matches(&self, finding: &AntipatternFinding) -> bool {
        if !paths_match(self.file(), finding.file.as_path()) {
            return false;
        }
        if self.line().is_some_and(|line| finding.line != line) {
            return false;
        }
        if let Some(rule_id) = self.rule_id() {
            return parse_antipattern_rule_id(rule_id)
                .map(|parsed| parsed == finding.rule_id)
                .unwrap_or(false);
        }
        if let Some(context) = self.context().as_ref()
            && context != &finding.context
        {
            return false;
        }
        true
    }
}

#[instrument(skip(text))]
fn parse_antipattern_rule_id(text: &str) -> Option<AntipatternRuleId> {
    match text.trim() {
        "box_dyn_error" | "ANTIPATTERN-BOX-DYN-ERROR-001" => Some(AntipatternRuleId::BoxDynError001),
        "unused_underscore_arg" | "ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001" => {
            Some(AntipatternRuleId::UnusedUnderscoreArg001)
        }
        "struct_static_ref" | "ANTIPATTERN-STRUCT-STATIC-REF-001" => {
            Some(AntipatternRuleId::StructStaticRef001)
        }
        _ => None,
    }
}

#[instrument(skip(patch_path, finding_path))]
fn paths_match(patch_path: &str, finding_path: &Path) -> bool {
    let patch = normalize_rel_path(Path::new(patch_path));
    let finding = normalize_rel_path(finding_path);
    patch == finding
        || finding.ends_with(&patch)
        || finding.ends_with(&format!("/{patch}"))
}

#[instrument(skip(path))]
fn normalize_rel_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
