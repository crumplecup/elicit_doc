//! JSON artifact read/write helpers for pipeline stages.

use std::fs;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::pipeline::manifest::RunManifest;

/// Metadata for one `cargo rustdoc` invocation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BuildArtifact {
    pub cache_key: String,
    pub crate_name: String,
    pub build_kind: crate::pipeline::manifest::BuildKind,
    pub reference_member: Option<String>,
    pub features: Vec<String>,
    pub uses_default_features: bool,
    pub rustdoc_json: std::path::PathBuf,
    pub built_at: String,
    #[serde(default)]
    pub fingerprint: Option<crate::pipeline::fingerprint::DocFingerprint>,
}

#[instrument(skip(value), fields(path = %path.display()))]
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> ElicitDocResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }
    let body =
        serde_json::to_string_pretty(value).map_err(|e| ElicitDocError::artifact(e.to_string()))?;
    fs::write(path, body).map_err(|e| ElicitDocError::io(e.to_string()))?;
    Ok(())
}

#[instrument(fields(path = %path.display()))]
pub fn read_json<T: DeserializeOwned>(path: &Path) -> ElicitDocResult<T> {
    if !path.exists() {
        return Err(ElicitDocError::artifact_missing(path.display().to_string()));
    }
    let body = fs::read_to_string(path).map_err(|e| ElicitDocError::io(e.to_string()))?;
    serde_json::from_str(&body).map_err(|e| ElicitDocError::artifact(e.to_string()))
}

pub fn write_manifest(path: &Path, manifest: &RunManifest) -> ElicitDocResult<()> {
    write_json(path, manifest)
}

pub fn read_manifest(path: &Path) -> ElicitDocResult<RunManifest> {
    read_json(path)
}

pub fn artifact_exists(path: &Path) -> bool {
    path.is_file()
}
