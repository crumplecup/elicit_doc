//! Resolve crates and paths for quality scans.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use cargo_metadata::{Metadata, Package, TargetKind};
use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::project::ProjectContext;

/// One crate to scan for tracing coverage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanTarget {
    pub crate_name: String,
    pub crate_root: PathBuf,
    pub binary_entry_files: HashSet<PathBuf>,
}

/// List workspace members to scan in the current project.
#[instrument(skip(project, only_crate))]
pub fn list_scan_targets(
    project: &ProjectContext,
    only_crate: Option<&str>,
) -> ElicitDocResult<Vec<ScanTarget>> {
    let project_root = project.root();
    if !is_cargo_workspace(project_root) {
        return Err(ElicitDocError::invariant(format!(
            "workspace not found at {}",
            project_root.display()
        )));
    }

    let meta = workspace_metadata(project_root)?;
    let mut targets = Vec::new();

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
        let root = pkg.manifest_path.parent().ok_or_else(|| {
            ElicitDocError::invariant(format!("no parent for {}", pkg.manifest_path))
        })?;
        targets.push(scan_target_for_package(
            pkg.name.as_str(),
            Path::new(root.as_str()),
            &meta,
        )?);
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
