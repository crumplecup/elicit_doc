//! Rustdoc JSON collection for std-family sysroot libraries (`std`, `core`, `alloc`).

use std::path::{Path, PathBuf};

use tracing::instrument;

use super::cargo::{nightly_cargo, nightly_host_target, resolve_nightly_cargo_binary};
use super::inventory::parse_rustdoc_json;
use crate::error::{ElicitDocError, ElicitDocResult};
use crate::inventory::Inventory;

/// Stable identity for the active nightly toolchain (invalidates std caches on upgrade).
#[instrument]
pub fn sysroot_toolchain_identity() -> ElicitDocResult<String> {
    super::cargo::nightly_toolchain_identity()
}

/// Whether `crate_name` is a std-family library documented from the sysroot.
#[instrument]
pub fn is_std_family_crate(crate_name: &str) -> bool {
    matches!(crate_name, "std" | "core" | "alloc")
}

/// Invoke `cargo rustdoc --output-format json` for a std-family sysroot library.
#[instrument(skip(workspace_root), fields(crate_name, workspace_root = %workspace_root.display()))]
pub fn collect_sysroot_inventory_with_json_path(
    workspace_root: &Path,
    crate_name: &str,
) -> ElicitDocResult<(Inventory, PathBuf)> {
    if !is_std_family_crate(crate_name) {
        return Err(ElicitDocError::cargo_invocation(format!(
            "sysroot rustdoc requested for non-std-family crate `{crate_name}`"
        )));
    }
    let json_path = run_sysroot_rustdoc(workspace_root, crate_name)?;
    let inventory = parse_rustdoc_json(&json_path, crate_name, true)?;
    Ok((inventory, json_path))
}

/// Path to `{toolchain}/lib/rustlib/src/rust/library/{crate}/Cargo.toml`.
#[instrument]
pub fn resolve_sysroot_library_manifest(crate_name: &str) -> ElicitDocResult<PathBuf> {
    let cargo = resolve_nightly_cargo_binary().ok_or_else(|| {
        ElicitDocError::cargo_invocation(
            "nightly toolchain required for std-family rustdoc JSON (install via rustup)".to_string(),
        )
    })?;
    let toolchain_root = cargo
        .parent()
        .and_then(|bin_dir| bin_dir.parent())
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(
                "could not resolve nightly toolchain root from cargo binary path".to_string(),
            )
        })?;
    let manifest = toolchain_root
        .join("lib/rustlib/src/rust/library")
        .join(crate_name)
        .join("Cargo.toml");
    if !manifest.is_file() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "sysroot manifest for `{crate_name}` not found at {}",
            manifest.display()
        )));
    }
    Ok(manifest)
}

#[instrument(skip(workspace_root), fields(crate_name))]
fn run_sysroot_rustdoc(workspace_root: &Path, crate_name: &str) -> ElicitDocResult<PathBuf> {
    let manifest = resolve_sysroot_library_manifest(crate_name)?;
    let host_target = nightly_host_target()?;
    let target_dir = workspace_root.join("target").join("elicit-sysroot");

    let mut cmd = nightly_cargo();
    cmd.arg("rustdoc")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--target")
        .arg(&host_target)
        .arg("--target-dir")
        .arg(&target_dir)
        .arg("--")
        .arg("--output-format")
        .arg("json")
        .arg("-Z")
        .arg("unstable-options");

    tracing::debug!(
        manifest = %manifest.display(),
        host_target,
        target_dir = %target_dir.display(),
        "running sysroot cargo rustdoc"
    );
    let status = cmd.status()?;
    if !status.success() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "sysroot cargo rustdoc for {crate_name} exited with {status}"
        )));
    }

    let normalized = crate_name.replace('-', "_");
    let json_path = target_dir
        .join(&host_target)
        .join("doc")
        .join(format!("{normalized}.json"));
    if !json_path.is_file() {
        return Err(ElicitDocError::rustdoc_missing(
            json_path.display().to_string(),
        ));
    }

    tracing::debug!(path = %json_path.display(), "sysroot rustdoc JSON produced");
    Ok(json_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_std_family_crate_recognizes_std_core_alloc() {
        assert!(is_std_family_crate("std"));
        assert!(is_std_family_crate("core"));
        assert!(is_std_family_crate("alloc"));
        assert!(!is_std_family_crate("homecoming_core"));
    }

    #[test]
    fn resolve_sysroot_library_manifest_finds_std_when_nightly_installed() {
        if resolve_nightly_cargo_binary().is_none() {
            return;
        }
        let manifest = resolve_sysroot_library_manifest("std").expect("std manifest");
        assert!(manifest.ends_with("library/std/Cargo.toml"));
        assert!(manifest.is_file());
    }
}
