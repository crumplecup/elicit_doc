//! Fingerprints for rustdoc builds and derived cache artifacts.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};
use tracing::instrument;

use crate::error::{ArtifactJsonSource, ElicitDocError, ElicitDocResult, RustdocParseSource};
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
    /// Hash of all `.rs` source files under `src/` for workspace-member crates.
    ///
    /// `None` for external registry dependencies (version + manifest hash suffices).
    /// When present, any source file change invalidates the build cache automatically.
    ///
    /// Omitted from JSON when `None` so that dep-build fingerprints are byte-for-byte
    /// identical to pre-existing cached hashes — no spurious cache bust for target crates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src_tree_hash: Option<String>,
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
    #[instrument(skip(self))]
    pub fn fingerprint_hash(&self) -> String {
        hash_json_value(self)
    }
}

impl DocFingerprint {
    #[instrument(skip(self))]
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
#[instrument(skip(workspace, cache_key, crate_name, features))]
pub fn resolve_member_build_inputs(
    workspace: &Path,
    cache_key: &str,
    crate_name: &str,
    features: &[&str],
) -> ElicitDocResult<BuildInputs> {
    let identity = resolve_workspace_package_identity(workspace, crate_name)?;
    let src_tree_hash = identity.src_dir.as_deref().and_then(hash_src_tree);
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
        src_tree_hash,
    })
}

/// Resolve build inputs for a std-family sysroot library (`std`, `core`, `alloc`).
#[instrument(skip(cache_key, crate_name))]
pub fn resolve_sysroot_build_inputs(
    cache_key: &str,
    crate_name: &str,
) -> ElicitDocResult<BuildInputs> {
    if !crate::collect::is_std_family_crate(crate_name) {
        return Err(ElicitDocError::artifact_detail(format!(
            "sysroot build inputs requested for non-std-family crate `{crate_name}`"
        )));
    }
    let manifest = crate::collect::resolve_sysroot_library_manifest(crate_name)?;
    let manifest_sha256 = fs::read(&manifest)
        .ok()
        .map(|bytes| hash_bytes(&bytes));
    let toolchain_identity = crate::collect::sysroot_toolchain_identity()?;
    Ok(BuildInputs {
        workspace_identity: toolchain_identity.clone(),
        cache_key: cache_key.to_string(),
        crate_name: crate_name.to_string(),
        build_kind: BuildKind::SysrootLibrary,
        reference_member: None,
        features: Vec::new(),
        uses_default_features: true,
        resolved_version: toolchain_identity,
        package_checksum: None,
        manifest_sha256,
        src_tree_hash: None,
    })
}

/// Resolve build inputs for an external dependency built via a workspace member.
///
/// `workspace_identity` (which hashes `Cargo.lock`) is intentionally omitted here.
/// An external package's build is fully determined by its own version, checksum,
/// feature set, and manifest hash — not by the workspace lock file.  Including the
/// lock-file hash would invalidate *all* external-dep caches whenever any workspace
/// member adds or removes a dependency, even if those external packages are unchanged.
#[instrument(skip(workspace, cache_key, member_crate_name, crate_name, dep_config))]
pub fn resolve_dep_build_inputs(
    workspace: &Path,
    cache_key: &str,
    member_crate_name: &str,
    crate_name: &str,
    dep_config: &crate::collect::DepBuildConfig,
) -> ElicitDocResult<BuildInputs> {
    let identity = resolve_dependency_identity(workspace, member_crate_name, crate_name)?;
    Ok(BuildInputs {
        workspace_identity: String::new(),
        cache_key: cache_key.to_string(),
        crate_name: crate_name.to_string(),
        build_kind: BuildKind::MemberDependency,
        reference_member: Some(member_crate_name.to_string()),
        features: dep_config.activated_features.clone(),
        uses_default_features: dep_config.uses_default_features,
        resolved_version: identity.version,
        package_checksum: identity.checksum,
        manifest_sha256: identity.manifest_sha256,
        src_tree_hash: None,
    })
}

/// Compute a doc fingerprint after rustdoc JSON has been produced.
#[instrument(skip(inputs, rustdoc_json))]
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

#[instrument(skip(inputs, rustdoc_json, cached))]
pub fn validate_build_cache(
    inputs: &BuildInputs,
    rustdoc_json: &Path,
    cached: Option<&DocFingerprint>,
) -> CacheStatus {
    let Some(cached) = cached else {
        return CacheStatus::Missing;
    };

    let expected_hash = inputs.fingerprint_hash();
    if cached.build_inputs_hash != expected_hash {
        tracing::info!(
            cache_key = %inputs.cache_key,
            crate_name = %inputs.crate_name,
            cached_hash = %short_hash(&cached.build_inputs_hash),
            expected_hash = %short_hash(&expected_hash),
            workspace_identity = %short_hash(&inputs.workspace_identity),
            "build cache stale: build inputs changed"
        );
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

#[instrument]
pub fn validate_inventory_cache(
    inputs: &BuildInputs,
    rustdoc_json: &Path,
    cached: Option<&DocFingerprint>,
) -> CacheStatus {
    validate_build_cache(inputs, rustdoc_json, cached)
}

/// Resolve build inputs from artifact metadata (for cache validation without rebuilding).
#[instrument(skip(workspace, cache_key, crate_name, build_kind, reference_member, features, uses_default_features))]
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
                ElicitDocError::artifact_detail(
                    "member dependency build missing reference_member".to_string(),
                )
            })?;
            let dep_config = crate::collect::DepBuildConfig {
                activated_features: features.to_vec(),
                uses_default_features,
            };
            resolve_dep_build_inputs(workspace, cache_key, member, crate_name, &dep_config)
        }
        BuildKind::SysrootLibrary => resolve_sysroot_build_inputs(cache_key, crate_name),
    }
}

/// Load inventory from a fingerprinted cache file.
#[instrument(skip(path))]
pub fn load_cached_inventory(path: &Path) -> ElicitDocResult<Inventory> {
    read_inventory_cache(path).map(|cache| cache.inventory)
}

/// Abbreviate a hex digest for log lines.
#[instrument(skip(full))]
pub fn short_hash(full: &str) -> String {
    if full.len() <= 12 {
        full.to_string()
    } else {
        format!("{}…", &full[..12])
    }
}

#[instrument(skip(path))]
pub fn read_inventory_cache(path: &Path) -> ElicitDocResult<InventoryCache> {
    let body = fs::read_to_string(path)?;
    if let Ok(cache) = serde_json::from_str::<InventoryCache>(&body) {
        return Ok(cache);
    }
    let inventory: Inventory = ArtifactJsonSource::from_json_str(&body)?;
    let _ = inventory;
    Err(ElicitDocError::artifact_detail(format!(
        "legacy inventory cache without fingerprint at {}",
        path.display()
    )))
}

#[instrument(skip(path, cache))]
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
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, &destination)?;
    Ok(destination)
}

/// Resolve the on-disk rustdoc JSON for a build, preferring the cached copy.
#[instrument(skip(cache, key, recorded))]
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
    /// Path to the crate's `src/` directory, if it exists on disk.
    ///
    /// Present only for workspace-local packages; `None` for registry crates.
    src_dir: Option<PathBuf>,
}

#[instrument(skip(workspace))]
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
            ElicitDocError::cargo_metadata_detail(format!(
                "package `{crate_name}` not found in workspace"
            ))
        })?;
    identity_from_package(package)
}

#[instrument(skip(workspace, member_crate_name, crate_name))]
fn resolve_dependency_identity(
    workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
) -> ElicitDocResult<ResolvedIdentity> {
    let manifest = crate::collect::find_dep_manifest(workspace, member_crate_name, crate_name)?;
    let meta = workspace_metadata(workspace)?;
    let manifest_text = fs::read_to_string(&manifest)?;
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
        src_dir: None,
    })
}

#[instrument]
fn identity_from_package(package: &cargo_metadata::Package) -> ElicitDocResult<ResolvedIdentity> {
    let manifest_sha256 = fs::read(package.manifest_path.as_std_path())
        .ok()
        .map(|bytes| hash_bytes(&bytes));
    let src_dir = package
        .manifest_path
        .parent()
        .map(|p| PathBuf::from(p).join("src"))
        .filter(|p| p.is_dir());
    Ok(ResolvedIdentity {
        version: package.version.to_string(),
        checksum: None,
        manifest_sha256,
        src_dir,
    })
}

#[instrument(skip(workspace))]
fn workspace_metadata(workspace: &Path) -> ElicitDocResult<cargo_metadata::Metadata> {
    Ok(cargo_metadata::MetadataCommand::new()
        .manifest_path(workspace.join("Cargo.toml"))
        .exec()?)
}

/// Stable hash of the elicitation workspace lockfile/manifest.
#[instrument(skip(workspace))]
pub fn workspace_identity(workspace: &Path) -> ElicitDocResult<String> {
    let mut material = Vec::new();
    for name in ["Cargo.toml", "Cargo.lock"] {
        let path = workspace.join(name);
        if path.is_file() {
            material.extend_from_slice(name.as_bytes());
            material.extend_from_slice(&fs::read(&path)?);
        }
    }
    if material.is_empty() {
        return Err(ElicitDocError::artifact_detail(format!(
            "could not fingerprint workspace at {}",
            workspace.display()
        )));
    }
    Ok(hash_bytes(&material))
}

#[instrument]
fn read_rustdoc_crate_version(rustdoc_json: &Path) -> ElicitDocResult<String> {
    let content = fs::read_to_string(rustdoc_json)?;
    let krate = RustdocParseSource::parse_crate_json(&content)?;
    Ok(krate.crate_version.unwrap_or_else(|| "unknown".to_string()))
}

#[instrument(skip(path))]
fn hash_file_sha256(path: &Path) -> ElicitDocResult<String> {
    let bytes = fs::read(path)?;
    Ok(hash_bytes(&bytes))
}

#[instrument(skip(bytes))]
fn hash_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex_encode(hasher.finalize().as_slice())
}

#[instrument(skip(value))]
fn hash_json_value<T: Serialize>(value: &T) -> String {
    let json = serde_json::to_string(value).expect("BuildInputs should serialize");
    hash_bytes(json.as_bytes())
}

/// Compute a stable hash of all `.rs` source files under `src_dir`.
///
/// Files are processed in sorted path order. Each file contributes its
/// relative path and content to the hash, so renames and edits both
/// invalidate the result. Returns `None` if the directory cannot be read.
#[instrument(fields(src_dir = %src_dir.display()))]
fn hash_src_tree(src_dir: &Path) -> Option<String> {
    let mut paths = Vec::new();
    collect_rs_files(src_dir, &mut paths).ok()?;
    paths.sort();

    let mut hasher = Sha256::new();
    for path in &paths {
        let rel = path.strip_prefix(src_dir).unwrap_or(path);
        hasher.update(rel.to_string_lossy().as_bytes());
        hasher.update(b"\x00");
        let content = fs::read(path).ok()?;
        hasher.update((content.len() as u64).to_le_bytes());
        hasher.update(&content);
    }
    let hash = hex_encode(hasher.finalize().as_slice());
    tracing::debug!(file_count = paths.len(), hash = %hash, "src tree hashed");
    Some(hash)
}

#[instrument(skip(out), fields(dir = %dir.display()))]
fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> ElicitDocResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

#[instrument]
fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[instrument]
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
            src_tree_hash: None,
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
            src_tree_hash: None,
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
