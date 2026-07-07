use std::collections::HashSet;
use std::path::{Path, PathBuf};

use tracing::instrument;

use super::cargo::{nightly_cargo, run_cargo_rustdoc};
use super::inventory::parse_rustdoc_json;
use super::types::DepBuildConfig;
use crate::error::{ElicitDocError, ElicitDocResult};
use crate::inventory::Inventory;

/// Invoke `cargo rustdoc --output-format json` for a **workspace member** crate
/// at `workspace_root`, then parse the resulting JSON into an [`Inventory`].
///
/// Pass `features` as extra feature flags, e.g. `&["uuid", "chrono"]`.
#[instrument(skip(workspace_root), fields(crate_name, workspace_root = %workspace_root.display()))]
pub fn collect_inventory(
    workspace_root: &Path,
    crate_name: &str,
    features: &[&str],
) -> ElicitDocResult<Inventory> {
    let (inventory, _) = collect_inventory_with_json_path(workspace_root, crate_name, features)?;
    Ok(inventory)
}

/// Invoke `cargo rustdoc --output-format json` for a **workspace member** crate
/// and return both the parsed [`Inventory`] and the exact JSON path that rustdoc produced.
///
/// This is useful when follow-on analyses need to read the same JSON again
/// (for example to inspect impl blocks) without re-guessing where cargo placed it.
#[instrument(skip(workspace_root), fields(crate_name, workspace_root = %workspace_root.display()))]
pub fn collect_inventory_with_json_path(
    workspace_root: &Path,
    crate_name: &str,
    features: &[&str],
) -> ElicitDocResult<(Inventory, PathBuf)> {
    let json_path = run_cargo_rustdoc(workspace_root, crate_name, features)?;
    // Workspace members: exact name match (no transitive dep bleed)
    let inventory = parse_rustdoc_json(&json_path, crate_name, false)?;
    Ok((inventory, json_path))
}

/// Collect the [`Inventory`] for an **external dependency** (not a workspace
/// member) by locating it via `cargo metadata` in `reference_workspace` and
/// running `cargo rustdoc` from a lockfile-seeded probe crate so transitive
/// versions match the reference workspace.
///
/// `activated_features` are the exact features our workspace has declared for
/// this dep (e.g. `&["json", "cookies", "stream"]` for reqwest).  The build
/// uses exactly those features — no `--all-features` guessing.  This gives an
/// accurate picture of what trait impls are available in the context we actually
/// use the crate in.
#[instrument(skip(reference_workspace), fields(crate_name))]
pub fn collect_dep_inventory(
    reference_workspace: &Path,
    crate_name: &str,
    activated_features: &[&str],
    uses_default_features: bool,
) -> ElicitDocResult<Inventory> {
    collect_member_dep_inventory(
        reference_workspace,
        "elicitation",
        crate_name,
        activated_features,
        uses_default_features,
    )
}

/// Collect the [`Inventory`] for an external dependency as resolved from a
/// specific workspace member.
#[instrument(skip(reference_workspace), fields(member_crate_name, crate_name))]
pub fn collect_member_dep_inventory(
    reference_workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
    activated_features: &[&str],
    uses_default_features: bool,
) -> ElicitDocResult<Inventory> {
    let (inventory, _) = collect_member_dep_inventory_with_json_path(
        reference_workspace,
        member_crate_name,
        crate_name,
        activated_features,
        uses_default_features,
    )?;
    Ok(inventory)
}

/// Collect the [`Inventory`] for an external dependency and return the exact rustdoc JSON
/// path that was produced for the build.
#[instrument(skip(reference_workspace), fields(crate_name))]
pub fn collect_dep_inventory_with_json_path(
    reference_workspace: &Path,
    crate_name: &str,
    activated_features: &[&str],
    uses_default_features: bool,
) -> ElicitDocResult<(Inventory, PathBuf)> {
    collect_member_dep_inventory_with_json_path(
        reference_workspace,
        "elicitation",
        crate_name,
        activated_features,
        uses_default_features,
    )
}

/// Collect the [`Inventory`] for an external dependency as resolved from a
/// specific workspace member and return the exact rustdoc JSON path.
#[instrument(skip(reference_workspace), fields(member_crate_name, crate_name))]
pub fn collect_member_dep_inventory_with_json_path(
    reference_workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
    activated_features: &[&str],
    uses_default_features: bool,
) -> ElicitDocResult<(Inventory, PathBuf)> {
    let dep_config = DepBuildConfig {
        activated_features: activated_features
            .iter()
            .map(|feature| (*feature).to_string())
            .collect(),
        uses_default_features,
    };
    let json_path = run_dep_cargo_rustdoc(
        reference_workspace,
        member_crate_name,
        crate_name,
        &dep_config,
    )?;
    let inventory = parse_rustdoc_json(&json_path, crate_name, true)?;
    Ok((inventory, json_path))
}

#[instrument(skip(reference_workspace, member_crate_name, crate_name, dep_config))]
fn run_dep_cargo_rustdoc(
    reference_workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
    dep_config: &DepBuildConfig,
) -> ElicitDocResult<PathBuf> {
    let package =
        resolve_resolved_dependency_package(reference_workspace, member_crate_name, crate_name)?;
    let probe_dir = dep_probe_dir(reference_workspace, member_crate_name, crate_name);
    materialize_dep_probe_workspace(
        reference_workspace,
        member_crate_name,
        crate_name,
        &package.version,
        dep_config,
        &probe_dir,
    )?;

    let own_target = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("target");

    let package_spec = resolve_probe_package_spec(&probe_dir, crate_name)?;
    let mut cmd = nightly_cargo();
    cmd.current_dir(&probe_dir)
        .arg("rustdoc")
        .arg("-p")
        .arg(&package_spec)
        .arg("--lib")
        .arg("--target-dir")
        .arg(&own_target)
        .arg("--")
        .arg("--output-format")
        .arg("json")
        .arg("-Z")
        .arg("unstable-options");

    tracing::debug!(
        probe_dir = %probe_dir.display(),
        package_spec,
        features = ?dep_config.activated_features,
        "running cargo rustdoc on dep via lockfile-seeded probe"
    );
    let status = cmd.status()?;

    if !status.success() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "cargo rustdoc for dep {crate_name} exited with {status}"
        )));
    }

    let normalized = crate_name.replace('-', "_");
    let json_path = own_target.join("doc").join(format!("{normalized}.json"));

    if !json_path.exists() {
        return Err(ElicitDocError::rustdoc_missing(
            json_path.display().to_string(),
        ));
    }

    tracing::debug!(path = %json_path.display(), "dep rustdoc JSON produced");
    Ok(json_path)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResolvedDependencyPackage {
    name: String,
    version: String,
}

#[instrument(skip(reference_workspace, member_crate_name, crate_name))]
fn resolve_resolved_dependency_package(
    reference_workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
) -> ElicitDocResult<ResolvedDependencyPackage> {
    let manifest = find_dep_manifest(reference_workspace, member_crate_name, crate_name)?;
    let meta = cargo_metadata::MetadataCommand::new()
        .manifest_path(reference_workspace.join("Cargo.toml"))
        .exec()?;

    let package = meta
        .packages
        .iter()
        .find(|pkg| pkg.manifest_path.as_std_path() == manifest)
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "resolved package metadata missing for dependency `{crate_name}` from `{member_crate_name}`"
            ))
        })?;

    Ok(ResolvedDependencyPackage {
        name: package.name.to_string(),
        version: package.version.to_string(),
    })
}

#[instrument(skip(reference_workspace, member_crate_name, crate_name))]
fn dep_probe_dir(reference_workspace: &Path, member_crate_name: &str, crate_name: &str) -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("target")
        .join("dep-probes")
        .join(format!(
            "{}-{}-{}",
            reference_workspace
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("workspace"),
            member_crate_name,
            crate_name
        ))
}

#[instrument(skip(reference_workspace, member_crate_name, crate_name, package_version, dep_config, probe_dir))]
fn materialize_dep_probe_workspace(
    reference_workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
    package_version: &str,
    dep_config: &DepBuildConfig,
    probe_dir: &Path,
) -> ElicitDocResult<()> {
    let stamp_path = probe_dir.join(".probe-inputs");
    let manifest = render_dep_probe_manifest(crate_name, package_version, dep_config);
    let stamp = probe_inputs_stamp(
        reference_workspace,
        member_crate_name,
        crate_name,
        &manifest,
    );
    if stamp_path.is_file()
        && std::fs::read_to_string(&stamp_path).ok().as_deref() == Some(stamp.as_str())
        && probe_dir.join("Cargo.toml").is_file()
        && probe_dir.join("Cargo.lock").is_file()
        && std::fs::read_to_string(probe_dir.join("Cargo.toml"))
            .ok()
            .as_deref()
            == Some(manifest.as_str())
    {
        return Ok(());
    }

    std::fs::create_dir_all(probe_dir.join("src"))?;
    std::fs::write(probe_dir.join("Cargo.toml"), &manifest)?;
    std::fs::write(
        probe_dir.join("src/lib.rs"),
        "// Lockfile-seeded probe for upstream rustdoc.\npub fn probe() {}\n",
    )?;

    let workspace_lock = reference_workspace.join("Cargo.lock");
    if workspace_lock.is_file() {
        std::fs::copy(&workspace_lock, probe_dir.join("Cargo.lock"))?;
    }

    let mut update_cmd = nightly_cargo();
    update_cmd.current_dir(probe_dir).arg("update");
    let update_status = update_cmd.status()?;
    if !update_status.success() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "cargo update for dep probe `{member_crate_name}/{crate_name}` exited with {update_status}"
        )));
    }

    std::fs::write(&stamp_path, stamp)?;
    Ok(())
}

#[instrument(skip(reference_workspace, member_crate_name, crate_name, manifest))]
fn probe_inputs_stamp(
    reference_workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
    manifest: &str,
) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    reference_workspace.hash(&mut hasher);
    member_crate_name.hash(&mut hasher);
    crate_name.hash(&mut hasher);
    manifest.hash(&mut hasher);
    if let Ok(lock) = std::fs::read(reference_workspace.join("Cargo.lock")) {
        lock.hash(&mut hasher);
    }
    format!("{:016x}", hasher.finish())
}

#[instrument(skip(crate_name, package_version, dep_config))]
fn render_dep_probe_manifest(
    crate_name: &str,
    package_version: &str,
    dep_config: &DepBuildConfig,
) -> String {
    let dependency = format_dep_probe_dependency(crate_name, package_version, dep_config);
    // The empty [workspace] table prevents Cargo from walking up to the
    // elicitation workspace root and complaining that this probe package
    // isn't listed as a workspace member.
    format!(
        "[workspace]\n\n\
         [package]\n\
         name = \"elicit-doc-dep-probe\"\n\
         version = \"0.0.0\"\n\
         edition = \"2021\"\n\
         publish = false\n\n\
         [lib]\n\
         path = \"src/lib.rs\"\n\
         doc = false\n\n\
         [dependencies]\n\
         {dependency}\n"
    )
}

#[instrument(skip(crate_name, package_version, dep_config))]
#[doc(hidden)]
pub fn format_dep_probe_dependency(
    crate_name: &str,
    package_version: &str,
    dep_config: &DepBuildConfig,
) -> String {
    let features: Vec<String> = dep_config
        .activated_features
        .iter()
        .map(|feature| format!("\"{feature}\""))
        .collect();
    let mut line = format!("{crate_name} = {{ version = \"={package_version}\"");
    if !dep_config.uses_default_features {
        line.push_str(", default-features = false");
    }
    if !features.is_empty() {
        line.push_str(&format!(", features = [{}]", features.join(", ")));
    }
    line.push('}');
    line
}

#[instrument(skip(probe_dir, crate_name))]
fn resolve_probe_package_spec(probe_dir: &Path, crate_name: &str) -> ElicitDocResult<String> {
    let meta = cargo_metadata::MetadataCommand::new()
        .manifest_path(probe_dir.join("Cargo.toml"))
        .exec()?;

    let package = meta
        .packages
        .iter()
        .find(|pkg| package_matches_crate_name(&pkg.name, crate_name))
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "dependency `{crate_name}` not found in dep probe metadata at {}",
                probe_dir.display()
            ))
        })?;

    Ok(format!("{}@{}", package.name, package.version))
}

/// Resolve the dependency features and `default-features` setting the `elicitation`
/// crate currently uses for an upstream dep.
#[instrument(skip(reference_workspace), fields(crate_name))]
pub fn collect_dep_build_config(
    reference_workspace: &Path,
    crate_name: &str,
) -> ElicitDocResult<DepBuildConfig> {
    collect_member_dep_build_config(reference_workspace, "elicitation", crate_name)
}

/// Resolve the dependency features and `default-features` setting a specific
/// workspace member currently uses for an upstream dep.
#[instrument(skip(reference_workspace), fields(member_crate_name, crate_name))]
pub fn collect_member_dep_build_config(
    reference_workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
) -> ElicitDocResult<DepBuildConfig> {
    let meta = cargo_metadata::MetadataCommand::new()
        .manifest_path(reference_workspace.join("Cargo.toml"))
        .exec()?;

    let member_pkg = meta
        .packages
        .iter()
        .find(|pkg| pkg.name == member_crate_name)
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "workspace package `{member_crate_name}` not found in cargo metadata"
            ))
        })?;

    let normalized = crate_name.replace('-', "_");
    let dep = member_pkg
        .dependencies
        .iter()
        .find(|dep| {
            dep.name == crate_name
                || dep.name.replace('-', "_") == normalized
                || dep.rename.as_deref().is_some_and(|rename| {
                    rename == crate_name || rename.replace('-', "_") == normalized
                })
        })
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "dependency '{crate_name}' not found in `{member_crate_name}` package metadata"
            ))
        })?;

    let mut activated_features = dep.features.clone();
    activated_features.sort();
    activated_features.dedup();

    Ok(DepBuildConfig {
        activated_features,
        uses_default_features: dep.uses_default_features,
    })
}

/// Scan the elicitation rustdoc JSON and return all `(foreign_type, wrapper)` pairs
/// found in `impl From<ForeignType> for OurWrapper` blocks where:
/// - `OurWrapper` is in the `elicitation` namespace
/// - `ForeignType` is not in the `elicitation`, `std`, `core`, or `alloc` namespaces
///
/// This captures both `select_trenchcoat!`-generated newtypes and hand-written
/// owned wrappers (e.g. `BevyColor`, `EguiColor32`) without requiring either to
/// already be `ElicitComplete`, making it suitable for gap analysis.
/// Returns `(available_serde_features, expanded_activated_features)`.
///
/// `available_serde_features` — feature names whose transitive closure reaches
/// serde / schemars / serde_json-related deps or sibling features. This catches
/// alias features and oddly-named gates rather than relying only on the feature's
/// own spelling.
///
/// `expanded_activated_features` — the transitive closure of `activated` through
/// the package's own feature graph.  For example, if `geo` has `use-serde → serde`,
/// and we activate `["use-serde"]`, the expanded set is `{"use-serde", "serde"}`.
/// This prevents spurious `FeatureGated` classification when an alias feature name
/// is used (e.g. `use-serde` activates `serde` indirectly).
#[instrument(
    skip(reference_workspace, activated),
    fields(crate_name, uses_default_features)
)]
pub fn collect_dep_serde_features(
    reference_workspace: &Path,
    crate_name: &str,
    activated: &[&str],
    uses_default_features: bool,
) -> ElicitDocResult<(Vec<String>, Vec<String>)> {
    let meta = cargo_metadata::MetadataCommand::new()
        .manifest_path(reference_workspace.join("Cargo.toml"))
        .features(cargo_metadata::CargoOpt::AllFeatures)
        .exec()?;

    let normalized = crate_name.replace('-', "_");
    let pkg = meta
        .packages
        .iter()
        .find(|pkg| pkg.name == crate_name || pkg.name.replace('-', "_") == normalized)
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "package '{crate_name}' not found in workspace metadata"
            ))
        })?;

    let available = collect_available_serde_features(&pkg.features);
    let mut activated_owned: Vec<String> = activated
        .iter()
        .map(|feature| (*feature).to_string())
        .collect();
    if uses_default_features && pkg.features.contains_key("default") {
        activated_owned.push("default".to_string());
    }
    let expanded_activated = expand_same_package_features(&pkg.features, &activated_owned);

    tracing::debug!(
        crate_name,
        available_count = available.len(),
        ?available,
        expanded_activated_count = expanded_activated.len(),
        ?expanded_activated,
        "collected dep serde features"
    );
    Ok((available, expanded_activated))
}

#[instrument(skip(features))]
fn collect_available_serde_features(
    features: &std::collections::BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    const KEYWORDS: &[&str] = &["serde", "schemars", "schema", "json"];
    let mut available: Vec<String> = features
        .keys()
        .filter(|name| {
            name.as_str() != "default" && feature_reaches_external_support(name, features, KEYWORDS)
        })
        .cloned()
        .collect();
    available.sort();
    available
}

#[instrument(skip(features, activated))]
fn expand_same_package_features(
    features: &std::collections::BTreeMap<String, Vec<String>>,
    activated: &[String],
) -> Vec<String> {
    let mut expanded: std::collections::HashSet<String> = activated.iter().cloned().collect();
    let mut queue: std::collections::VecDeque<String> = activated.iter().cloned().collect();

    while let Some(feature) = queue.pop_front() {
        let Some(edges) = features.get(&feature) else {
            continue;
        };

        for edge in edges {
            if !edge.contains(':') && !edge.contains('/') && expanded.insert(edge.clone()) {
                queue.push_back(edge.clone());
            }
        }
    }

    let mut expanded_features: Vec<String> = expanded.into_iter().collect();
    expanded_features.sort();
    expanded_features
}

#[instrument(skip(root, features, keywords))]
fn feature_reaches_external_support(
    root: &str,
    features: &std::collections::BTreeMap<String, Vec<String>>,
    keywords: &[&str],
) -> bool {
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue: std::collections::VecDeque<String> = std::iter::once(root.to_string()).collect();

    while let Some(feature) = queue.pop_front() {
        if !seen.insert(feature.clone()) {
            continue;
        }

        let feature_lc = feature.to_lowercase();
        if keywords.iter().any(|kw| feature_lc.contains(kw)) {
            return true;
        }

        let Some(edges) = features.get(&feature) else {
            continue;
        };

        for edge in edges {
            let edge_lc = edge.to_lowercase();
            if keywords.iter().any(|kw| edge_lc.contains(kw)) {
                return true;
            }

            // Same-package feature edge.
            if !edge.contains(':') && !edge.contains('/') {
                queue.push_back(edge.clone());
                continue;
            }

            // dep:serde / foo?/serde / foo/serde_with kinds of edges.
            let normalized = edge.trim_start_matches("dep:").replace(['?', ':'], "/");
            if normalized.split('/').any(|segment| {
                keywords
                    .iter()
                    .any(|kw| segment.to_lowercase().contains(kw))
            }) {
                return true;
            }
        }
    }

    false
}

/// Find the `Cargo.toml` path for a dependency named `crate_name` as seen from
/// the workspace at `reference_workspace`.
#[instrument(skip(reference_workspace), fields(crate_name))]
pub fn find_dep_manifest(
    reference_workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
) -> ElicitDocResult<PathBuf> {
    let meta = cargo_metadata::MetadataCommand::new()
        .manifest_path(reference_workspace.join("Cargo.toml"))
        .exec()?;

    let member_pkg = meta
        .packages
        .iter()
        .find(|pkg| pkg.name == member_crate_name)
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "workspace package `{member_crate_name}` not found in cargo metadata"
            ))
        })?;
    let resolve = meta.resolve.as_ref().ok_or_else(|| {
        ElicitDocError::cargo_invocation(format!(
            "cargo metadata resolve graph missing while locating dependency `{crate_name}` for `{member_crate_name}`"
        ))
    })?;
    let member_node = resolve
        .nodes
        .iter()
        .find(|node| node.id == member_pkg.id)
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "resolve node for workspace package `{member_crate_name}` not found"
            ))
        })?;
    let dependency = member_pkg
        .dependencies
        .iter()
        .find(|dep| dependency_matches_requested_crate(dep, crate_name))
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "dependency '{crate_name}' not found in `{member_crate_name}` package metadata"
            ))
        })?;
    let edge_name = dependency_edge_name(dependency);
    let dep_pkg_id = member_node
        .deps
        .iter()
        .find(|dep| dep.name == edge_name)
        .map(|dep| &dep.pkg)
        .or_else(|| {
            member_node.deps.iter().find_map(|dep| {
                meta.packages
                    .iter()
                    .find(|pkg| pkg.id == dep.pkg)
                    .filter(|pkg| package_matches_crate_name(&pkg.name, crate_name))
                    .map(|_| &dep.pkg)
            })
        })
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "resolved dependency edge `{edge_name}` for `{member_crate_name}` not found while locating `{crate_name}`"
            ))
        })?;

    meta.packages
        .iter()
        .find(|pkg| pkg.id == *dep_pkg_id)
        .map(|pkg| PathBuf::from(pkg.manifest_path.as_std_path()))
        .ok_or_else(|| {
            ElicitDocError::cargo_invocation(format!(
                "resolved package for dependency '{crate_name}' from `{member_crate_name}` not found in cargo metadata"
            ))
        })
}

#[instrument(skip(dependency, crate_name))]
fn dependency_matches_requested_crate(
    dependency: &cargo_metadata::Dependency,
    crate_name: &str,
) -> bool {
    package_matches_crate_name(&dependency.name, crate_name)
        || dependency
            .rename
            .as_deref()
            .is_some_and(|rename| package_matches_crate_name(rename, crate_name))
}

#[instrument(skip(package_name, crate_name))]
fn package_matches_crate_name(package_name: &str, crate_name: &str) -> bool {
    package_name == crate_name || package_name.replace('-', "_") == crate_name.replace('-', "_")
}

#[instrument]
fn dependency_edge_name(dependency: &cargo_metadata::Dependency) -> String {
    dependency
        .rename
        .clone()
        .unwrap_or_else(|| dependency.name.clone())
}
