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

#[instrument]
fn resolve_nightly_cargo_binary() -> Option<PathBuf> {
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
    // Reuse a target dir under elicit_doc so report generation never writes into
    // the sibling elicitation workspace.
    let own_target = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("target");

    let mut cmd = nightly_cargo();
    cmd.current_dir(workspace_root)
        .arg("rustdoc")
        .arg("-p")
        .arg(crate_name);

    if !features.is_empty() {
        cmd.arg("--features").arg(features.join(","));
    }

    cmd.arg("--target-dir")
        .arg(&own_target)
        .arg("--")
        .arg("--output-format")
        .arg("json")
        .arg("-Z")
        .arg("unstable-options");

    tracing::debug!("running cargo rustdoc");
    let status = cmd
        .status()?;

    if !status.success() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "cargo rustdoc for {crate_name} exited with {status}"
        )));
    }

    // Rustdoc writes to target/doc/<crate_name>.json (underscores, not hyphens)
    let normalized = crate_name.replace('-', "_");
    let json_path = own_target.join("doc").join(format!("{normalized}.json"));

    if !json_path.exists() {
        return Err(ElicitDocError::rustdoc_missing(
            json_path.display().to_string(),
        ));
    }

    tracing::debug!(path = %json_path.display(), "rustdoc JSON produced");
    Ok(json_path)
}
