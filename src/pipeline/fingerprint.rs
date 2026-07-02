//! Fingerprints for rustdoc builds and derived cache artifacts.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};
use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::inventory::Inventory;
use crate::pipeline::layout::{CacheKey, CacheLayout};
use crate::pipeline::manifest::BuildKind;

/// Inputs that determine which rustdoc JSON a build produces.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuildInputs {
    /// Stable hash of the elicitation workspace lockfile/manifest (not an absolute path).
    pub workspace_identity: String,
    pub cache_key: String,
    pub crate_name: String,
    pub build_kind: BuildKind,
    pub reference_member: Option<String>,
    pub features: Vec<String>,
    pub uses_default_features: bool,
    pub resolved_version: String,
    pub package_checksum: Option<String>,
    pub manifest_sha256: Option<String>,
}

/// Fingerprint of one rustdoc JSON artifact and the inputs that produced it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DocFingerprint {
    pub build_inputs_hash: String,
    pub rustdoc_sha256: String,
    pub crate_version: String,
}

/// Cached inventory with the doc fingerprint it was derived from.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InventoryCache {
    pub fingerprint: DocFingerprint,
    pub inventory: Inventory,
}

/// Why a cached artifact is or is not reusable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheStatus {
    Valid(DocFingerprint),
    Missing,
    Stale {
        reason: String,
        expected: Option<Box<BuildInputs>>,
        cached: Option<DocFingerprint>,
    },
}

impl BuildInputs {
    pub fn fingerprint_hash(&self) -> String {
        hash_json_value(self)
    }
}

impl DocFingerprint {
    pub fn matches_inputs_and_doc(
        &self,
        inputs: &BuildInputs,
        rustdoc_json: &Path,
    ) -> ElicitDocResult<bool> {
        if self.build_inputs_hash != inputs.fingerprint_hash() {
            return Ok(false);
        }
        let current_doc_hash = hash_file_sha256(rustdoc_json)?;
        Ok(self.rustdoc_sha256 == current_doc_hash)
    }
}

/// Resolve build inputs for a workspace member crate.
#[instrument(skip(workspace))]
pub fn resolve_member_build_inputs(
    workspace: &Path,
    cache_key: &str,
    crate_name: &str,
    features: &[&str],
) -> ElicitDocResult<BuildInputs> {
    let identity = resolve_workspace_package_identity(workspace, crate_name)?;
    Ok(BuildInputs {
        workspace_identity: workspace_identity(workspace)?,
        cache_key: cache_key.to_string(),
        crate_name: crate_name.to_string(),
        build_kind: BuildKind::WorkspaceMember,
        reference_member: None,
        features: features.iter().map(|f| (*f).to_string()).collect(),
        uses_default_features: true,
        resolved_version: identity.version,
        package_checksum: identity.checksum,
        manifest_sha256: identity.manifest_sha256,
    })
}

/// Resolve build inputs for an external dependency built via a workspace member.
#[instrument(skip(workspace, dep_config))]
pub fn resolve_dep_build_inputs(
    workspace: &Path,
    cache_key: &str,
    member_crate_name: &str,
    crate_name: &str,
    dep_config: &crate::collect::DepBuildConfig,
) -> ElicitDocResult<BuildInputs> {
    let identity = resolve_dependency_identity(workspace, member_crate_name, crate_name)?;
    Ok(BuildInputs {
        workspace_identity: workspace_identity(workspace)?,
        cache_key: cache_key.to_string(),
        crate_name: crate_name.to_string(),
        build_kind: BuildKind::MemberDependency,
        reference_member: Some(member_crate_name.to_string()),
        features: dep_config.activated_features.clone(),
        uses_default_features: dep_config.uses_default_features,
        resolved_version: identity.version,
        package_checksum: identity.checksum,
        manifest_sha256: identity.manifest_sha256,
    })
}

/// Compute a doc fingerprint after rustdoc JSON has been produced.
#[instrument(skip(rustdoc_json))]
pub fn fingerprint_rustdoc_json(
    inputs: &BuildInputs,
    rustdoc_json: &Path,
) -> ElicitDocResult<DocFingerprint> {
    let rustdoc_sha256 = hash_file_sha256(rustdoc_json)?;
    let crate_version = read_rustdoc_crate_version(rustdoc_json)
        .unwrap_or_else(|_| inputs.resolved_version.clone());
    Ok(DocFingerprint {
        build_inputs_hash: inputs.fingerprint_hash(),
        rustdoc_sha256,
        crate_version,
    })
}

pub fn validate_build_cache(
    inputs: &BuildInputs,
    rustdoc_json: &Path,
    cached: Option<&DocFingerprint>,
) -> CacheStatus {
    let Some(cached) = cached else {
        return CacheStatus::Missing;
    };

    if cached.build_inputs_hash != inputs.fingerprint_hash() {
        return CacheStatus::Stale {
            reason: "build inputs changed (workspace, features, or resolved crate identity)"
                .to_string(),
            expected: Some(Box::new(inputs.clone())),
            cached: Some(cached.clone()),
        };
    }

    if !rustdoc_json.is_file() {
        return CacheStatus::Stale {
            reason: "rustdoc JSON file missing".to_string(),
            expected: Some(Box::new(inputs.clone())),
            cached: Some(cached.clone()),
        };
    }

    match hash_file_sha256(rustdoc_json) {
        Ok(current_hash) if current_hash == cached.rustdoc_sha256 => {
            CacheStatus::Valid(cached.clone())
        }
        Ok(_) => CacheStatus::Stale {
            reason: "rustdoc JSON content changed".to_string(),
            expected: Some(Box::new(inputs.clone())),
            cached: Some(cached.clone()),
        },
        Err(error) => CacheStatus::Stale {
            reason: format!("could not hash rustdoc JSON: {error}"),
            expected: Some(Box::new(inputs.clone())),
            cached: Some(cached.clone()),
        },
    }
}

pub fn validate_inventory_cache(
    inputs: &BuildInputs,
    rustdoc_json: &Path,
    cached: Option<&DocFingerprint>,
) -> CacheStatus {
    validate_build_cache(inputs, rustdoc_json, cached)
}

/// Resolve build inputs from artifact metadata (for cache validation without rebuilding).
pub fn resolve_build_inputs(
    workspace: &Path,
    cache_key: &str,
    crate_name: &str,
    build_kind: &BuildKind,
    reference_member: Option<&str>,
    features: &[String],
    uses_default_features: bool,
) -> ElicitDocResult<BuildInputs> {
    match build_kind {
        BuildKind::WorkspaceMember => {
            let feature_refs: Vec<&str> = features.iter().map(String::as_str).collect();
            resolve_member_build_inputs(workspace, cache_key, crate_name, &feature_refs)
        }
        BuildKind::MemberDependency => {
            let member = reference_member.ok_or_else(|| {
                ElicitDocError::artifact(
                    "member dependency build missing reference_member".to_string(),
                )
            })?;
            let dep_config = crate::collect::DepBuildConfig {
                activated_features: features.to_vec(),
                uses_default_features,
            };
            resolve_dep_build_inputs(workspace, cache_key, member, crate_name, &dep_config)
        }
    }
}

/// Load inventory from a fingerprinted cache file.
pub fn load_cached_inventory(path: &Path) -> ElicitDocResult<Inventory> {
    read_inventory_cache(path).map(|cache| cache.inventory)
}

/// Abbreviate a hex digest for log lines.
pub fn short_hash(full: &str) -> String {
    if full.len() <= 12 {
        full.to_string()
    } else {
        format!("{}…", &full[..12])
    }
}

pub fn read_inventory_cache(path: &Path) -> ElicitDocResult<InventoryCache> {
    let body = fs::read_to_string(path).map_err(|e| ElicitDocError::io(e.to_string()))?;
    if let Ok(cache) = serde_json::from_str::<InventoryCache>(&body) {
        return Ok(cache);
    }
    let inventory: Inventory =
        serde_json::from_str(&body).map_err(|e| ElicitDocError::artifact(e.to_string()))?;
    let _ = inventory;
    Err(ElicitDocError::artifact(format!(
        "legacy inventory cache without fingerprint at {}",
        path.display()
    )))
}

pub fn write_inventory_cache(path: &Path, cache: &InventoryCache) -> ElicitDocResult<()> {
    crate::pipeline::artifacts::write_json(path, cache)
}

/// Copy rustdoc JSON into the pipeline cache and return the cache-local path.
#[instrument(skip(cache, source), fields(key = %key.stem()))]
pub fn persist_rustdoc_to_cache(
    cache: &CacheLayout,
    key: &CacheKey,
    source: &Path,
) -> ElicitDocResult<PathBuf> {
    let destination = cache.rustdoc_artifact(key);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }
    fs::copy(source, &destination).map_err(|e| ElicitDocError::io(e.to_string()))?;
    Ok(destination)
}

/// Resolve the on-disk rustdoc JSON for a build, preferring the cached copy.
pub fn resolve_rustdoc_json_path(cache: &CacheLayout, key: &CacheKey, recorded: &Path) -> PathBuf {
    let cached = cache.rustdoc_artifact(key);
    if cached.is_file() {
        return cached;
    }
    let resolved = cache.resolve_cache_path(recorded);
    if resolved.is_file() {
        return resolved;
    }
    resolved
}

#[derive(Debug, Clone)]
struct ResolvedIdentity {
    version: String,
    checksum: Option<String>,
    manifest_sha256: Option<String>,
}

fn resolve_workspace_package_identity(
    workspace: &Path,
    crate_name: &str,
) -> ElicitDocResult<ResolvedIdentity> {
    let meta = workspace_metadata(workspace)?;
    let package = meta
        .packages
        .iter()
        .find(|pkg| pkg.name == crate_name)
        .ok_or_else(|| {
            ElicitDocError::cargo_metadata(format!("package `{crate_name}` not found in workspace"))
        })?;
    identity_from_package(package)
}

fn resolve_dependency_identity(
    workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
) -> ElicitDocResult<ResolvedIdentity> {
    let manifest = crate::collect::find_dep_manifest(workspace, member_crate_name, crate_name)?;
    let meta = workspace_metadata(workspace)?;
    let manifest_text =
        fs::read_to_string(&manifest).map_err(|e| ElicitDocError::io(e.to_string()))?;
    let manifest_sha256 = Some(hash_bytes(manifest_text.as_bytes()));

    if let Some(package) = meta
        .packages
        .iter()
        .find(|pkg| pkg.manifest_path == manifest)
    {
        return identity_from_package(package);
    }

    Ok(ResolvedIdentity {
        version: "unknown".to_string(),
        checksum: None,
        manifest_sha256,
    })
}

fn identity_from_package(package: &cargo_metadata::Package) -> ElicitDocResult<ResolvedIdentity> {
    let manifest_sha256 = fs::read(package.manifest_path.as_std_path())
        .ok()
        .map(|bytes| hash_bytes(&bytes));
    Ok(ResolvedIdentity {
        version: package.version.to_string(),
        checksum: None,
        manifest_sha256,
    })
}

fn workspace_metadata(workspace: &Path) -> ElicitDocResult<cargo_metadata::Metadata> {
    cargo_metadata::MetadataCommand::new()
        .manifest_path(workspace.join("Cargo.toml"))
        .exec()
        .map_err(|e| ElicitDocError::cargo_metadata(e.to_string()))
}

/// Stable hash of the elicitation workspace lockfile/manifest.
pub fn workspace_identity(workspace: &Path) -> ElicitDocResult<String> {
    let mut material = Vec::new();
    for name in ["Cargo.toml", "Cargo.lock"] {
        let path = workspace.join(name);
        if path.is_file() {
            material.extend_from_slice(name.as_bytes());
            material.extend_from_slice(
                &fs::read(&path).map_err(|e| ElicitDocError::io(e.to_string()))?,
            );
        }
    }
    if material.is_empty() {
        return Err(ElicitDocError::artifact(format!(
            "could not fingerprint workspace at {}",
            workspace.display()
        )));
    }
    Ok(hash_bytes(&material))
}

fn read_rustdoc_crate_version(rustdoc_json: &Path) -> ElicitDocResult<String> {
    let content =
        fs::read_to_string(rustdoc_json).map_err(|e| ElicitDocError::io(e.to_string()))?;
    let krate: rustdoc_types::Crate =
        serde_json::from_str(&content).map_err(|e| ElicitDocError::rustdoc_parse(e.to_string()))?;
    Ok(krate.crate_version.unwrap_or_else(|| "unknown".to_string()))
}

fn hash_file_sha256(path: &Path) -> ElicitDocResult<String> {
    let bytes = fs::read(path).map_err(|e| ElicitDocError::io(e.to_string()))?;
    Ok(hash_bytes(&bytes))
}

fn hash_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex_encode(hasher.finalize().as_slice())
}

fn hash_json_value<T: Serialize>(value: &T) -> String {
    let json = serde_json::to_string(value).expect("BuildInputs should serialize");
    hash_bytes(json.as_bytes())
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_inputs_hash_is_stable_for_same_inputs() {
        let inputs = BuildInputs {
            workspace_identity: "workspace-hash".to_string(),
            cache_key: "impl-dep-url".to_string(),
            crate_name: "url".to_string(),
            build_kind: BuildKind::MemberDependency,
            reference_member: Some("elicitation".to_string()),
            features: vec!["serde".to_string()],
            uses_default_features: true,
            resolved_version: "2.5.8".to_string(),
            package_checksum: Some("abc".to_string()),
            manifest_sha256: None,
        };
        assert_eq!(inputs.fingerprint_hash(), inputs.fingerprint_hash());
    }

    #[test]
    fn validate_build_cache_detects_input_change() {
        let inputs = BuildInputs {
            workspace_identity: "workspace-hash".to_string(),
            cache_key: "impl-dep-url".to_string(),
            crate_name: "url".to_string(),
            build_kind: BuildKind::MemberDependency,
            reference_member: Some("elicitation".to_string()),
            features: vec!["serde".to_string()],
            uses_default_features: true,
            resolved_version: "2.5.8".to_string(),
            package_checksum: None,
            manifest_sha256: None,
        };
        let cached = DocFingerprint {
            build_inputs_hash: "old".to_string(),
            rustdoc_sha256: "deadbeef".to_string(),
            crate_version: "2.5.8".to_string(),
        };
        let status = validate_build_cache(&inputs, Path::new("/missing.json"), Some(&cached));
        assert!(matches!(status, CacheStatus::Stale { .. }));
    }
}
