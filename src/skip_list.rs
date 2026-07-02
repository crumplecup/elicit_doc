//! Intentional coverage gap declarations for the impl-coverage checklist.
//!
//! Each crate can have a `verif/patches/{crate}.json` file listing types that
//! are deliberately excluded from coverage tracking.  The excluded types are
//! removed from both the numerator and denominator of the coverage percentage
//! and appear in a dedicated section at the bottom of the checklist instead of
//! as open tasks.

use std::collections::HashMap;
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
