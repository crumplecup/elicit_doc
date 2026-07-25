use std::path::{Path, PathBuf};
use std::process::Command;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};

/// `cargo` from the nightly toolchain (rustdoc JSON output requires nightly).
#[instrument]
pub(crate) fn nightly_cargo() -> Command {
    if let Some(cargo) = resolve_nightly_cargo_binary() {
        let mut cmd = Command::new(&cargo);
        if let Some(bin_dir) = cargo.parent() {
            let rustc = bin_dir.join("rustc");
            if rustc.is_file() {
                cmd.env("RUSTC", &rustc);
            }
            let path = std::env::var_os("PATH").map_or_else(
                || bin_dir.as_os_str().to_owned(),
                |existing| {
                    let mut combined = bin_dir.as_os_str().to_owned();
                    combined.push(":");
                    combined.push(existing);
                    combined
                },
            );
            cmd.env("PATH", path);
        }
        cmd
    } else {
        let mut cmd = Command::new("cargo");
        cmd.env("RUSTUP_TOOLCHAIN", "nightly");
        cmd
    }
}

/// Path to the nightly `rustc` binary used for rustdoc JSON collection.
#[instrument]
pub(crate) fn resolve_nightly_rustc_binary() -> ElicitDocResult<PathBuf> {
    if let Some(cargo) = resolve_nightly_cargo_binary() {
        let rustc = cargo
            .parent()
            .map(|bin_dir| bin_dir.join("rustc"))
            .filter(|path| path.is_file())
            .ok_or_else(|| {
                ElicitDocError::cargo_invocation(
                    "nightly toolchain cargo found but rustc binary missing".to_string(),
                )
            })?;
        return Ok(rustc);
    }

    Ok(PathBuf::from("rustc"))
}

/// Host target triple for the active nightly toolchain (`rustc -vV`).
#[instrument]
pub(crate) fn nightly_host_target() -> ElicitDocResult<String> {
    let mut cmd = Command::new(resolve_nightly_rustc_binary()?);
    if resolve_nightly_cargo_binary().is_none() {
        cmd.env("RUSTUP_TOOLCHAIN", "nightly");
    }
    let output = cmd.arg("-vV").output()?;
    if !output.status.success() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "rustc -vV exited with {}",
            output.status
        )));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(str::trim)
        .filter(|host| !host.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(
                "rustc -vV output missing host target triple".to_string(),
            )
        })
}

/// Stable identity for the active nightly toolchain (commit hash from `rustc -vV`).
#[instrument]
pub(crate) fn nightly_toolchain_identity() -> ElicitDocResult<String> {
    let mut cmd = Command::new(resolve_nightly_rustc_binary()?);
    if resolve_nightly_cargo_binary().is_none() {
        cmd.env("RUSTUP_TOOLCHAIN", "nightly");
    }
    let output = cmd.arg("-vV").output()?;
    if !output.status.success() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "rustc -vV exited with {}",
            output.status
        )));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some(commit) = line.strip_prefix("commit-hash: ") {
            return Ok(commit.trim().to_string());
        }
    }
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("release: "))
        .map(|release| release.trim().to_string())
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(
                "rustc -vV output missing commit-hash or release".to_string(),
            )
        })
}

#[instrument]
pub(crate) fn resolve_nightly_cargo_binary() -> Option<PathBuf> {
    let rustup_home = std::env::var_os("RUSTUP_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".rustup")))?;
    let toolchains = rustup_home.join("toolchains");
    let entries = std::fs::read_dir(&toolchains).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("nightly-") {
            let cargo = entry.path().join("bin/cargo");
            if cargo.is_file() {
                return Some(cargo);
            }
        }
    }
    None
}

/// Run `cargo rustdoc -p <crate> --output-format json` and return the path
/// to the generated JSON file.
#[instrument(skip(workspace_root), fields(crate_name))]
pub(crate) fn run_cargo_rustdoc(
    workspace_root: &Path,
    crate_name: &str,
    features: &[&str],
) -> ElicitDocResult<PathBuf> {
    // Reuse the project workspace target directory when building rustdoc JSON.
    let project_target = workspace_root.join("target");

    let mut cmd = nightly_cargo();
    cmd.current_dir(workspace_root)
        .arg("rustdoc")
        .arg("-p")
        .arg(crate_name);

    if !features.is_empty() {
        cmd.arg("--features").arg(features.join(","));
    }

    cmd.arg("--target-dir")
        .arg(&project_target)
        .arg("--")
        .arg("--output-format")
        .arg("json")
        .arg("-Z")
        .arg("unstable-options");

    tracing::debug!("running cargo rustdoc");
    let status = cmd.status()?;

    if !status.success() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "cargo rustdoc for {crate_name} exited with {status}"
        )));
    }

    // Rustdoc writes to target/doc/<crate_name>.json (underscores, not hyphens)
    let normalized = crate_name.replace('-', "_");
    let json_path = project_target.join("doc").join(format!("{normalized}.json"));

    if !json_path.exists() {
        return Err(ElicitDocError::rustdoc_missing(
            json_path.display().to_string(),
        ));
    }

    tracing::debug!(path = %json_path.display(), "rustdoc JSON produced");
    Ok(json_path)
}
