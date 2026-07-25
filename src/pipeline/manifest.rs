//! Run manifest tying pipeline stages together.

use std::path::PathBuf;
use tracing::instrument;

use serde::{Deserialize, Serialize};

use crate::pipeline::layout::CacheKey;

/// Current manifest schema version.
pub const MANIFEST_VERSION: u32 = 2;

/// How a cached build was produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildKind {
    WorkspaceMember,
    MemberDependency,
    /// Std-family library (`std`, `core`, `alloc`) from the nightly sysroot.
    SysrootLibrary,
}

/// One rustdoc build recorded in the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildRecord {
    pub cache_key: String,
    pub crate_name: String,
    pub build_kind: BuildKind,
    /// Workspace member used to resolve an external dep, when applicable.
    pub reference_member: Option<String>,
    pub features: Vec<String>,
    pub uses_default_features: bool,
    pub rustdoc_json: PathBuf,
    pub inventory_path: Option<PathBuf>,
    pub built_at: String,
    #[serde(default)]
    pub fingerprint: Option<crate::pipeline::fingerprint::DocFingerprint>,
}

/// A shadow pair that could not be built during the shadow pass.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkippedBuildRecord {
    pub upstream_crate: String,
    pub shadow_crate: String,
    pub cache_key: String,
    pub error: String,
}

/// Top-level manifest written after build/inventory stages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunManifest {
    pub version: u32,
    pub generated_at: String,
    pub workspace: PathBuf,
    pub builds: Vec<BuildRecord>,
    pub skipped: Vec<SkippedBuildRecord>,
}

impl RunManifest {
    #[instrument(skip(workspace))]
    pub fn new(workspace: PathBuf) -> Self {
        Self {
            version: MANIFEST_VERSION,
            generated_at: today_string(),
            workspace,
            builds: Vec::new(),
            skipped: Vec::new(),
        }
    }

    #[instrument(skip(self, record))]
    pub fn upsert_build(&mut self, record: BuildRecord) {
        if let Some(existing) = self
            .builds
            .iter_mut()
            .find(|b| b.cache_key == record.cache_key)
        {
            *existing = record;
        } else {
            self.builds.push(record);
        }
    }

    #[instrument(skip(self, key))]
    pub fn find_build(&self, key: &CacheKey) -> Option<&BuildRecord> {
        let stem = key.stem();
        self.builds.iter().find(|b| b.cache_key == stem)
    }

    #[instrument(skip(self, upstream_crate, shadow_crate, key, error))]
    pub fn record_skip(
        &mut self,
        upstream_crate: impl Into<String>,
        shadow_crate: impl Into<String>,
        key: &CacheKey,
        error: impl Into<String>,
    ) {
        let cache_key = key.stem();
        if let Some(existing) = self.skipped.iter_mut().find(|s| s.cache_key == cache_key) {
            existing.error = error.into();
            return;
        }
        self.skipped.push(SkippedBuildRecord {
            upstream_crate: upstream_crate.into(),
            shadow_crate: shadow_crate.into(),
            cache_key,
            error: error.into(),
        });
    }
}

#[instrument]
fn today_string() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}
