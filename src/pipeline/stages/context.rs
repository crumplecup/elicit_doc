use std::path::PathBuf;

use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::pipeline::{CacheLayout, RunManifest, SnapshotLayout, artifact_exists, write_manifest};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportKind {
    Impls,
    Shadows,
}

/// Shared paths and manifest for one pipeline invocation.
#[derive(Debug, Clone)]
pub struct PipelineContext {
    pub workspace: PathBuf,
    pub workspace_config: crate::pipeline::WorkspacePipelineConfig,
    pub cache: CacheLayout,
    pub snapshots: SnapshotLayout,
    pub output_dir: PathBuf,
    pub manifest: RunManifest,
}

/// Options controlling stage behavior.
#[derive(Debug, Clone, Default)]
pub struct StageOptions {
    pub force: bool,
    pub only_crate: Option<String>,
    pub kind: Option<ReportKind>,
    /// Include `#![feature]` / nightly-only std types in framework std coverage.
    pub include_nightly: bool,
}

impl PipelineContext {
    #[instrument(skip(workspace, cache_dir, snapshots_dir, output_dir))]
    pub fn new(
        workspace: PathBuf,
        cache_dir: PathBuf,
        snapshots_dir: PathBuf,
        output_dir: PathBuf,
    ) -> ElicitDocResult<Self> {
        let cache = CacheLayout::new(cache_dir);
        cache.ensure_dirs()?;
        let snapshots = SnapshotLayout::new(snapshots_dir);
        snapshots.ensure_dirs()?;
        std::fs::create_dir_all(&output_dir)?;

        let workspace_config = crate::pipeline::WorkspacePipelineConfig::resolve(&workspace)?;

        let manifest = if artifact_exists(&cache.manifest()) {
            crate::pipeline::artifacts::read_manifest(&cache.manifest())?
        } else {
            RunManifest::new(workspace.clone())
        };

        Ok(Self {
            workspace,
            workspace_config,
            cache,
            snapshots,
            output_dir,
            manifest,
        })
    }

    #[instrument]
    pub fn persist_manifest(&self) -> ElicitDocResult<()> {
        write_manifest(&self.cache.manifest(), &self.manifest)
    }
}
