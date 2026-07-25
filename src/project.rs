//! Resolve the target Cargo workspace and local artifact store under `~/.elicit_doc`.

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};

const PROJECT_ROOT_MARKER: &str = ".project-root";
const DEFAULT_STORE_HOME: &str = ".elicit_doc";
const BUNDLED_SEEDS_DIR: &str = "_seeds";

/// Optional path overrides when resolving a [`ProjectContext`].
#[derive(Debug, Clone, Default)]
pub struct ProjectOptions {
    /// Cargo workspace root (default: metadata from cwd).
    pub project: Option<PathBuf>,
    /// Store parent directory (default: `~/.elicit_doc` or `ELICIT_DOC_HOME`).
    pub store_home: Option<PathBuf>,
    /// Store folder name override (default: derived from project root).
    pub slug: Option<String>,
    pub coverage_dir: Option<PathBuf>,
    pub quality_dir: Option<PathBuf>,
    pub cache_dir: Option<PathBuf>,
    pub snapshots_dir: Option<PathBuf>,
}

/// One target workspace and its local artifact store.
#[derive(Debug, Clone)]
pub struct ProjectContext {
    pub root: PathBuf,
    pub slug: String,
    pub store: PathBuf,
    coverage_dir: PathBuf,
    quality_dir: PathBuf,
    cache_dir: PathBuf,
    snapshots_dir: PathBuf,
}

impl ProjectContext {
    /// Cargo workspace root being analyzed.
    #[instrument]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Store folder name under the global cache home.
    #[instrument]
    pub fn slug(&self) -> &str {
        &self.slug
    }

    /// Root of this project's artifact store (`~/.elicit_doc/{slug}/`).
    #[instrument]
    pub fn store(&self) -> &Path {
        &self.store
    }

    /// Coverage CSV and checklist output directory.
    #[instrument]
    pub fn coverage_dir(&self) -> &Path {
        &self.coverage_dir
    }

    /// Quality heuristic report directory.
    #[instrument]
    pub fn quality_dir(&self) -> &Path {
        &self.quality_dir
    }

    /// Pipeline and scan intermediate cache.
    #[instrument]
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// Lightweight snapshot digests for drift review.
    #[instrument]
    pub fn snapshots_dir(&self) -> &Path {
        &self.snapshots_dir
    }

    /// Coverage skip-list patches (`{crate}.json`, `{crate}-shadow.json`).
    #[instrument]
    pub fn coverage_patches_dir(&self) -> PathBuf {
        self.store.join("patches")
    }

    /// Quality exception patches root.
    #[instrument]
    pub fn quality_patches_dir(&self) -> PathBuf {
        self.quality_dir.join("patches")
    }

    /// Antipattern exception JSON files.
    #[instrument]
    pub fn antipattern_patches_dir(&self) -> PathBuf {
        self.quality_patches_dir().join("antipatterns")
    }

    /// Per-scanner quality cache under the main cache directory.
    #[instrument]
    pub fn quality_cache_dir(&self) -> PathBuf {
        self.cache_dir.join("quality")
    }

    /// Default tracing instrument checklist path.
    #[instrument]
    pub fn tracing_checklist_path(&self) -> PathBuf {
        self.quality_dir.join("tracing-instrument.checklist.md")
    }

    /// Default log file path.
    #[instrument]
    pub fn log_path(&self) -> PathBuf {
        self.cache_dir.join("elicit_doc.log")
    }

    /// Ensure store directories exist and copy bundled patch seeds when missing.
    #[instrument]
    pub fn ensure_dirs(&self) -> ElicitDocResult<()> {
        for dir in [
            &self.store,
            &self.coverage_dir,
            &self.quality_dir,
            &self.cache_dir,
            &self.snapshots_dir,
            &self.coverage_patches_dir(),
            &self.quality_patches_dir(),
            &self.antipattern_patches_dir(),
            &self.quality_cache_dir(),
        ] {
            fs::create_dir_all(dir)?;
        }
        self.seed_bundled_patches()?;
        Ok(())
    }

    /// Copy bundled patch seeds into this store when target files are absent.
    ///
    /// Seeds live under `{store_home}/_seeds/{slug}/`, the repo `seeds/` tree (for
    /// `cargo run`), or `ELICIT_DOC_SEED_ROOT`. Existing store files are never overwritten.
    #[instrument]
    pub fn seed_bundled_patches(&self) -> ElicitDocResult<usize> {
        let store_home = self.store.parent().ok_or_else(|| {
            ElicitDocError::invariant(format!(
                "project store has no parent directory: {}",
                self.store.display()
            ))
        })?;
        let Some(seed_root) = resolve_seed_root(store_home) else {
            return Ok(0);
        };
        let seed_project = seed_root.join(&self.slug);
        if !seed_project.is_dir() {
            return Ok(0);
        }
        let copied = copy_seed_tree(&seed_project, &self.store)?;
        if copied > 0 {
            tracing::info!(slug = %self.slug, copied, "seeded bundled patch files");
        }
        Ok(copied)
    }
}

/// Resolve the project workspace and artifact store from CLI options.
#[instrument(skip(options))]
pub fn resolve_project(options: &ProjectOptions) -> ElicitDocResult<ProjectContext> {
    let root = resolve_project_root(options.project.clone())?;
    let store_home = resolve_store_home(options.store_home.clone())?;
    let slug = resolve_store_slug(&root, &store_home, options.slug.clone())?;
    let store = store_home.join(&slug);
    write_project_root_marker(&store, &root)?;

    let coverage_dir = options
        .coverage_dir
        .clone()
        .unwrap_or_else(|| store.join("coverage"));
    let quality_dir = options
        .quality_dir
        .clone()
        .unwrap_or_else(|| store.join("quality"));
    let cache_dir = options
        .cache_dir
        .clone()
        .unwrap_or_else(|| store.join("cache"));
    let snapshots_dir = options
        .snapshots_dir
        .clone()
        .unwrap_or_else(|| store.join("snapshots"));

    let ctx = ProjectContext {
        root,
        slug,
        store,
        coverage_dir,
        quality_dir,
        cache_dir,
        snapshots_dir,
    };
    ctx.seed_bundled_patches()?;
    Ok(ctx)
}

/// Resolve the Cargo workspace root from an explicit path or the current directory.
#[instrument]
pub fn resolve_project_root(project: Option<PathBuf>) -> ElicitDocResult<PathBuf> {
    if let Some(path) = project {
        return workspace_root_from(&path);
    }
    workspace_root_from(Path::new("."))
}

/// Default parent directory for all project stores.
#[instrument]
pub fn resolve_store_home(override_home: Option<PathBuf>) -> ElicitDocResult<PathBuf> {
    if let Some(home) = override_home {
        return Ok(home);
    }
    if let Ok(from_env) = std::env::var("ELICIT_DOC_HOME") {
        if !from_env.is_empty() {
            return Ok(PathBuf::from(from_env));
        }
    }
    let home = dirs_home().ok_or_else(|| {
        ElicitDocError::invariant(
            "cannot resolve home directory for artifact store; set ELICIT_DOC_HOME",
        )
    })?;
    Ok(home.join(DEFAULT_STORE_HOME))
}

/// Print a store-relative file to stdout for agent piping.
#[instrument(skip(project))]
pub fn view_store_file(project: &ProjectContext, relative: &Path) -> ElicitDocResult<()> {
    let path = resolve_store_relative(project.store(), relative)?;
    let body = fs::read_to_string(&path)?;
    io::stdout()
        .write_all(body.as_bytes())?;
    Ok(())
}

/// List files under the project store, optionally filtered by prefix.
#[instrument(skip(project))]
pub fn list_store_files(project: &ProjectContext, prefix: Option<&Path>) -> ElicitDocResult<()> {
    let start = match prefix {
        Some(prefix) => resolve_store_relative(project.store(), prefix)?,
        None => project.store().to_path_buf(),
    };
    if !start.exists() {
        return Err(ElicitDocError::invariant(format!(
            "store path not found: {}",
            start.display()
        )));
    }

    let mut entries = Vec::new();
    if start.is_file() {
        entries.push(relativize_store_path(project.store(), &start)?);
    } else {
        collect_store_entries(project.store(), &start, &mut entries)?;
    }
    entries.sort();
    for entry in entries {
        println!("{entry}");
    }
    Ok(())
}

/// Collect actionable report paths relative to the project store root.
#[instrument(skip(project))]
pub fn actionable_report_paths(
    project: &ProjectContext,
    prefix: Option<&Path>,
) -> ElicitDocResult<Vec<String>> {
    let roots = match prefix {
        Some(prefix) => vec![resolve_store_relative(project.store(), prefix)?],
        None => vec![
            project.coverage_dir().to_path_buf(),
            project.quality_dir().to_path_buf(),
        ],
    };

    let mut entries = Vec::new();
    for root in roots {
        if !root.exists() {
            continue;
        }
        if root.is_file() {
            if is_actionable_report(&root) {
                entries.push(relativize_store_path(project.store(), &root)?);
            }
        } else {
            collect_actionable_reports(project.store(), &root, &mut entries)?;
        }
    }
    entries.sort();
    Ok(entries)
}

/// List actionable reports (checklists and summaries) for agents and humans.
///
/// Scans `coverage/` and `quality/` by default, omitting cache JSON, CSV dumps,
/// fingerprints, and snapshots. Pass an optional prefix to narrow the search.
#[instrument(skip(project))]
pub fn list_actionable_reports(
    project: &ProjectContext,
    prefix: Option<&Path>,
) -> ElicitDocResult<()> {
    for entry in actionable_report_paths(project, prefix)? {
        println!("{entry}");
    }
    Ok(())
}

/// Remove this project's artifact store, or only its cache subdirectory.
#[instrument(skip(project))]
pub fn clean_project_store(project: &ProjectContext, cache_only: bool) -> ElicitDocResult<()> {
    if cache_only {
        if project.cache_dir().exists() {
            fs::remove_dir_all(project.cache_dir())?;
        }
        return Ok(());
    }
    if project.store().exists() {
        fs::remove_dir_all(project.store())?;
    }
    Ok(())
}

/// Remove every project store under the global cache home.
#[instrument]
pub fn clean_all_stores(store_home: Option<PathBuf>) -> ElicitDocResult<()> {
    let home = resolve_store_home(store_home)?;
    if !home.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(&home)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == BUNDLED_SEEDS_DIR {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

#[instrument]
fn resolve_seed_root(store_home: &Path) -> Option<PathBuf> {
    if let Ok(from_env) = std::env::var("ELICIT_DOC_SEED_ROOT") {
        if !from_env.is_empty() {
            return Some(PathBuf::from(from_env));
        }
    }
    let installed = store_home.join(BUNDLED_SEEDS_DIR);
    if installed.is_dir() {
        return Some(installed);
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("seeds");
    if manifest.is_dir() {
        return Some(manifest);
    }
    None
}

#[instrument]
fn copy_seed_tree(from: &Path, to: &Path) -> ElicitDocResult<usize> {
    let mut copied = 0usize;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let src = entry.path();
        let dest = to.join(entry.file_name());
        if src.is_dir() {
            fs::create_dir_all(&dest)?;
            copied += copy_seed_tree(&src, &dest)?;
        } else if src.is_file() && !dest.exists() {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&src, &dest)?;
            copied += 1;
        }
    }
    Ok(copied)
}

#[instrument]
fn workspace_root_from(start: &Path) -> ElicitDocResult<PathBuf> {
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(start)
        .exec()?;
    Ok(meta.workspace_root.into())
}

#[instrument]
fn resolve_store_slug(
    root: &Path,
    store_home: &Path,
    slug_override: Option<String>,
) -> ElicitDocResult<String> {
    if let Some(slug) = slug_override {
        return Ok(sanitize_slug(&slug));
    }

    let canonical = root
        .canonicalize()
        .unwrap_or_else(|_| root.to_path_buf());
    let base = root
        .file_name()
        .and_then(|name| name.to_str())
        .map(sanitize_slug)
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| "project".to_string());

    let candidate = store_home.join(&base);
    if !candidate.exists() {
        return Ok(base);
    }

    if marker_matches_root(&candidate, &canonical)? {
        return Ok(base);
    }

    Ok(format!("{}-{}", base, hash8(&canonical)))
}

#[instrument]
fn write_project_root_marker(store: &Path, root: &Path) -> ElicitDocResult<()> {
    fs::create_dir_all(store)?;
    let canonical = root
        .canonicalize()
        .unwrap_or_else(|_| root.to_path_buf());
    fs::write(store.join(PROJECT_ROOT_MARKER), canonical.display().to_string())?;
    Ok(())
}

#[instrument]
fn marker_matches_root(store: &Path, root: &Path) -> ElicitDocResult<bool> {
    let marker = store.join(PROJECT_ROOT_MARKER);
    if !marker.is_file() {
        return Ok(false);
    }
    let recorded = fs::read_to_string(marker)?.trim().to_string();
    let canonical = root
        .canonicalize()
        .unwrap_or_else(|_| root.to_path_buf());
    Ok(recorded == canonical.display().to_string())
}

#[instrument]
fn sanitize_slug(raw: &str) -> String {
    raw.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

#[instrument]
fn hash8(path: &Path) -> String {
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    format!("{:08x}", hasher.finish() & 0xffff_ffff)
}

#[instrument]
fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

#[instrument]
fn resolve_store_relative(store: &Path, relative: &Path) -> ElicitDocResult<PathBuf> {
    if relative.is_absolute() {
        return Err(ElicitDocError::invariant(format!(
            "view path must be relative to the store root: {}",
            relative.display()
        )));
    }
    for component in relative.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ElicitDocError::invariant(format!(
                    "view path must stay inside the store: {}",
                    relative.display()
                )));
            }
        }
    }
    Ok(store.join(relative))
}

#[instrument]
fn relativize_store_path(store: &Path, path: &Path) -> ElicitDocResult<String> {
    let relative = path.strip_prefix(store).map_err(|_| {
        ElicitDocError::invariant(format!(
            "path {} is outside store {}",
            path.display(),
            store.display()
        ))
    })?;
    Ok(relative.display().to_string())
}

#[instrument]
fn is_actionable_report(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.ends_with(".checklist.md")
                || name == "summary.md"
                || name.ends_with("-summary.md")
                || name == "quality-report.md"
        })
}

#[instrument]
fn collect_actionable_reports(
    store: &Path,
    dir: &Path,
    entries: &mut Vec<String>,
) -> ElicitDocResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_actionable_reports(store, &path, entries)?;
        } else if path.is_file() && is_actionable_report(&path) {
            entries.push(relativize_store_path(store, &path)?);
        }
    }
    Ok(())
}

#[instrument]
fn collect_store_entries(
    store: &Path,
    dir: &Path,
    entries: &mut Vec<String>,
) -> ElicitDocResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_store_entries(store, &path, entries)?;
        } else if path.is_file() {
            entries.push(relativize_store_path(store, &path)?);
        }
    }
    Ok(())
}
