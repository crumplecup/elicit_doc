//! Version-control-friendly pipeline snapshots (fingerprints + digest markdown).

use std::path::{Path, PathBuf};
use tracing::instrument;

use serde::{Deserialize, Serialize};

use crate::error::ElicitDocResult;
use crate::pipeline::artifacts::{BuildArtifact, read_json, write_json};
use crate::pipeline::fingerprint::{DocFingerprint, workspace_identity};
use crate::pipeline::layout::{CacheKey, CacheLayout};
use crate::pipeline::manifest::{BuildKind, RunManifest, SkippedBuildRecord};

/// Snapshot schema version written to `fingerprints.json`.
pub const SNAPSHOT_VERSION: u32 = 1;

/// Compact, check-in friendly record of one cached rustdoc build.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintBuildRecord {
    pub cache_key: String,
    pub crate_name: String,
    pub build_kind: BuildKind,
    pub reference_member: Option<String>,
    pub features: Vec<String>,
    pub uses_default_features: bool,
    pub fingerprint: DocFingerprint,
}

/// Fingerprint manifest for offline review and cache validation baselines.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintSnapshot {
    pub version: u32,
    pub generated_at: String,
    pub workspace_identity: String,
    pub builds: Vec<FingerprintBuildRecord>,
    pub skipped_shadows: Vec<SkippedBuildRecord>,
}

/// Paths for VCS-tracked snapshot artifacts under `verif/snapshots/`.
#[derive(Debug, Clone)]
pub struct SnapshotLayout {
    root: PathBuf,
}

impl SnapshotLayout {
    #[instrument(skip(root))]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    #[instrument(skip(self))]
    pub fn root(&self) -> &Path {
        &self.root
    }

    #[instrument(skip(self))]
    pub fn digests_dir(&self) -> PathBuf {
        self.root.join("digests")
    }

    #[instrument(skip(self))]
    pub fn index_md(&self) -> PathBuf {
        self.root.join("index.md")
    }

    #[instrument(skip(self))]
    pub fn fingerprints_json(&self) -> PathBuf {
        self.root.join("fingerprints.json")
    }

    #[instrument(skip(self, cache_stem))]
    pub fn inventory_digest_md(&self, cache_stem: &str) -> PathBuf {
        self.digests_dir()
            .join(format!("{cache_stem}.inventory.md"))
    }

    #[instrument(skip(self, target))]
    pub fn shadow_compare_md(&self, target: &str) -> PathBuf {
        self.digests_dir()
            .join(format!("shadow-{target}.compare.md"))
    }

    #[instrument(skip(self))]
    pub fn shadow_core_support_md(&self) -> PathBuf {
        self.digests_dir().join("shadow-core-support.md")
    }

    #[instrument(skip(self))]
    pub fn shadow_target_roster_md(&self) -> PathBuf {
        self.digests_dir().join("shadow-target-roster.md")
    }

    #[instrument(skip(self, target))]
    pub fn shadow_core_support_target_md(&self, target: &str) -> PathBuf {
        self.digests_dir()
            .join(format!("shadow-{target}.core-support.md"))
    }

    #[instrument(skip(self))]
    pub fn trenchcoat_overlay_md(&self, report_crate: &str) -> PathBuf {
        self.digests_dir()
            .join(format!("impl-dep-{report_crate}.trenchcoat.md"))
    }

    #[instrument(skip(self))]
    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(self.digests_dir())
    }
}

/// Write `fingerprints.json` from the local manifest and build artifacts.
#[instrument(skip(workspace, snapshots, cache, manifest))]
pub fn write_fingerprint_snapshot(
    workspace: &Path,
    snapshots: &SnapshotLayout,
    cache: &CacheLayout,
    manifest: &RunManifest,
) -> ElicitDocResult<()> {
    snapshots.ensure_dirs()?;

    let mut builds = Vec::with_capacity(manifest.builds.len());
    for record in &manifest.builds {
        let fingerprint = if let Some(fingerprint) = &record.fingerprint {
            fingerprint.clone()
        } else {
            let key = CacheKey::from_stem(&record.cache_key);
            let artifact: BuildArtifact = read_json(&cache.build_artifact(&key))?;
            artifact.fingerprint.ok_or_else(|| {
                crate::error::ElicitDocError::artifact_detail(format!(
                    "build {} missing doc fingerprint",
                    record.cache_key
                ))
            })?
        };
        builds.push(FingerprintBuildRecord {
            cache_key: record.cache_key.clone(),
            crate_name: record.crate_name.clone(),
            build_kind: record.build_kind.clone(),
            reference_member: record.reference_member.clone(),
            features: record.features.clone(),
            uses_default_features: record.uses_default_features,
            fingerprint,
        });
    }

    let snapshot = FingerprintSnapshot {
        version: SNAPSHOT_VERSION,
        generated_at: manifest.generated_at.clone(),
        workspace_identity: workspace_identity(workspace)?,
        builds,
        skipped_shadows: manifest.skipped.clone(),
    };

    write_json(&snapshots.fingerprints_json(), &snapshot)
}
