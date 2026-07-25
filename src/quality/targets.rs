//! Resolve crates and paths for quality scans.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use cargo_metadata::{Metadata, Package, TargetKind};
use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};

/// One crate to scan for tracing coverage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanTarget {
    pub crate_name: String,
    pub crate_root: PathBuf,
    pub binary_entry_files: HashSet<PathBuf>,
}

/// Default elicitation workspace root relative to the elicitation workspace env or CLI flag.
///
/// Requires `ELICITATION_WORKSPACE` (for example from `.env`) or an explicit `--workspace` path.
#[instrument]
pub fn resolve_elicitation_workspace(workspace: Option<PathBuf>) -> ElicitDocResult<PathBuf> {
    workspace.ok_or_else(|| {
        ElicitDocError::invariant(
            "elicitation workspace not configured: set ELICITATION_WORKSPACE in .env \
             or pass --workspace /path/to/elicitation",
        )
    })
}

/// Default committed quality report directory inside the elicit_doc repo.
#[instrument(skip(own_root))]
pub fn resolve_quality_output_dir(own_root: &Path) -> PathBuf {
    own_root.join("verif/quality")
}

/// Default cache directory for quality scan intermediates.
#[instrument(skip(cache_dir))]
pub fn resolve_quality_cache_dir(cache_dir: &Path) -> PathBuf {
    cache_dir.join("quality")
}

/// List crates to scan: `elicit_doc` plus workspace members from elicitation.
#[instrument(skip(own_root, elicitation_workspace, only_crate))]
pub fn list_scan_targets(
    own_root: &Path,
    elicitation_workspace: &Path,
    only_crate: Option<&str>,
) -> ElicitDocResult<Vec<ScanTarget>> {
    let mut targets = Vec::new();

    if only_crate.is_none_or(|name| name == "elicit_doc") {
        targets.push(scan_target_for_package(
            "elicit_doc",
            own_root,
            &workspace_metadata(own_root)?,
        )?);
    }

    if is_cargo_workspace(elicitation_workspace) {
        let meta = workspace_metadata(elicitation_workspace)?;
        for package in &meta.workspace_members {
            let pkg = meta
                .packages
                .iter()
                .find(|candidate| &candidate.id == package)
                .ok_or_else(|| {
                    ElicitDocError::invariant(format!("missing package metadata for {package}"))
                })?;
            if only_crate.is_some_and(|name| name != pkg.name.as_str()) {
                continue;
            }
            if pkg.name.as_str() == "elicit_doc" {
                continue;
            }
            let root = pkg.manifest_path.parent().ok_or_else(|| {
                ElicitDocError::invariant(format!("no parent for {}", pkg.manifest_path))
            })?;
            targets.push(scan_target_for_package(
                pkg.name.as_str(),
                Path::new(root.as_str()),
                &meta,
            )?);
        }
    } else if only_crate.is_some_and(|name| name != "elicit_doc") {
        let name = only_crate.expect("checked some");
        return Err(ElicitDocError::invariant(format!(
            "workspace not found at {} (needed for crate {name})",
            elicitation_workspace.display()
        )));
    }

    if let Some(name) = only_crate
        && !targets.iter().any(|target| target.crate_name == name)
    {
        return Err(ElicitDocError::invariant(format!(
            "crate not found in scan targets: {name}"
        )));
    }

    targets.sort_by(|a, b| a.crate_name.cmp(&b.crate_name));
    Ok(targets)
}

#[instrument(skip(workspace_root))]
fn is_cargo_workspace(workspace_root: &Path) -> bool {
    workspace_root.join("Cargo.toml").is_file()
}

#[instrument(skip(workspace_root))]
fn workspace_metadata(workspace_root: &Path) -> ElicitDocResult<Metadata> {
    Ok(cargo_metadata::MetadataCommand::new()
        .current_dir(workspace_root)
        .exec()?)
}

#[instrument(skip(crate_name, crate_root, meta))]
fn scan_target_for_package(
    crate_name: &str,
    crate_root: &Path,
    meta: &Metadata,
) -> ElicitDocResult<ScanTarget> {
    let package = meta
        .packages
        .iter()
        .find(|pkg| pkg.name == crate_name)
        .ok_or_else(|| ElicitDocError::invariant(format!("package not found: {crate_name}")))?;

    Ok(ScanTarget {
        crate_name: crate_name.to_string(),
        crate_root: crate_root.to_path_buf(),
        binary_entry_files: binary_entry_files(package, crate_root),
    })
}

#[instrument(skip(package, crate_root))]
fn binary_entry_files(package: &Package, crate_root: &Path) -> HashSet<PathBuf> {
    let mut files = HashSet::new();
    for target in &package.targets {
        if !target
            .kind
            .iter()
            .any(|kind| matches!(kind, TargetKind::Bin))
        {
            continue;
        }
        let path = crate_root.join(&target.src_path);
        files.insert(path.canonicalize().unwrap_or(path));
    }

    let default_main = crate_root.join("src/main.rs");
    if default_main.is_file() {
        files.insert(default_main.canonicalize().unwrap_or(default_main));
    }
    files
}

/// Persist one scan report JSON under the quality cache directory.
#[instrument(skip(report, cache_dir), fields(crate_name = %report.crate_name))]
pub fn write_scan_cache(
    cache_dir: &Path,
    report: &crate::quality::ScanReport,
) -> ElicitDocResult<PathBuf> {
    std::fs::create_dir_all(cache_dir)?;
    let path = cache_dir.join(format!("{}.scan.json", report.crate_name));
    let json = serde_json::to_string_pretty(report)?;
    std::fs::write(&path, json)?;
    Ok(path)
}
