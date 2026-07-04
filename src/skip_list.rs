//! Intentional coverage gap declarations for the impl-coverage and shadow-method checklists.
//!
//! **Type-level patches** (`{crate}.json`): whole types deliberately excluded from the
//! impl-coverage checklist.  Removed from both numerator and denominator; appear in a
//! dedicated section at the bottom of the checklist.
//!
//! **Method-level patches** (`{crate}-shadow.json`): individual deprecated or otherwise
//! intentionally uncovered methods on shadow types.  Removed from the shadow-method
//! checklist's missing-methods list and its total count; appear in a "Skipped" section.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use tracing::instrument;

/// One intentionally-skipped type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkipEntry {
    /// Fully-qualified type path as it appears in the checklist (e.g. `"chrono::Date"`).
    pub path: String,
    /// Human-readable explanation of why this type is excluded.
    pub reason: String,
}

/// The full skip list for one crate, keyed by type path.
pub type SkipMap = HashMap<String, String>;

/// Load the skip list for `crate_name` from `patches_dir/{crate_name}.json`.
///
/// Returns an empty map if the file does not exist.
#[instrument(skip(patches_dir), fields(crate_name))]
pub fn load_skip_map(patches_dir: &Path, crate_name: &str) -> SkipMap {
    let path = patches_dir.join(format!("{crate_name}.json"));
    if !path.exists() {
        return SkipMap::new();
    }
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "failed to read skip list");
            return SkipMap::new();
        }
    };
    let entries: Vec<SkipEntry> = match serde_json::from_slice(&bytes) {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "failed to parse skip list");
            return SkipMap::new();
        }
    };
    entries.into_iter().map(|e| (e.path, e.reason)).collect()
}

// ── Method-level patches ──────────────────────────────────────────────────────

/// One method-level patch entry: skip specific methods on one upstream type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodPatchEntry {
    /// Upstream type path as it appears in `TypeMethodCoverage.upstream_type`
    /// (e.g. `"chrono::NaiveDate"`).
    #[serde(rename = "type")]
    pub type_path: String,
    /// Method names to skip.
    pub methods: Vec<String>,
    /// Why these methods are excluded (e.g. `"deprecated in chrono 0.4.x"`).
    pub reason: String,
}

/// Per-type set of method names to skip, with a shared reason string.
///
/// Keyed by upstream type path (matching `TypeMethodCoverage.upstream_type`).
pub type MethodSkipMap = HashMap<String, MethodSkipEntry>;

/// The skipped methods and reason for one upstream type.
#[derive(Debug, Clone)]
pub struct MethodSkipEntry {
    /// Method names that are intentionally not covered.
    pub methods: HashSet<String>,
    /// Human-readable explanation (displayed in the checklist).
    pub reason: String,
}

/// Load the method-level skip list from `patches_dir/{crate_name}-shadow.json`.
///
/// Returns an empty map if the file does not exist.
#[instrument(skip(patches_dir), fields(crate_name))]
pub fn load_method_skip_map(patches_dir: &Path, crate_name: &str) -> MethodSkipMap {
    let path = patches_dir.join(format!("{crate_name}-shadow.json"));
    if !path.exists() {
        return MethodSkipMap::new();
    }
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "failed to read method skip list");
            return MethodSkipMap::new();
        }
    };
    let entries: Vec<MethodPatchEntry> = match serde_json::from_slice(&bytes) {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(
                path = %path.display(),
                error = %e,
                "failed to parse method skip list"
            );
            return MethodSkipMap::new();
        }
    };
    entries
        .into_iter()
        .map(|e| {
            (
                e.type_path,
                MethodSkipEntry {
                    methods: e.methods.into_iter().collect(),
                    reason: e.reason,
                },
            )
        })
        .collect()
}
