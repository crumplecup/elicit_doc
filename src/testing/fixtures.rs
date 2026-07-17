//! Synthetic workspace and cache seeding for pipeline tests.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use rustdoc_types::{
    Crate, Generics, Id, Item, ItemEnum, ItemKind, ItemSummary, Module, Struct, StructKind, Target,
    Visibility,
};
use tempfile::TempDir;

use crate::error::ElicitDocResult;
use crate::pipeline::{
    BuildArtifact, BuildInputs, BuildKind, BuildRecord, CacheKey, CacheLayout, PipelineContext,
    PipelineUi, ReportKind, StageOptions, fingerprint_rustdoc_json, persist_rustdoc_to_cache,
    read_json, resolve_build_inputs, write_json,
};

/// Which stages a [`StageFixtureSet`] prepares cache artifacts for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageFixtureSet {
    /// Build metadata only (`builds/` + manifest).
    Build,
    /// Through inventory (`inventories/` + digests).
    Inventory,
    /// Through extract (`extracts/`).
    Extract,
    /// Through assess (`assessed/`).
    Assess,
}

struct SeedBuildSpec<'a> {
    key: &'a CacheKey,
    crate_name: &'a str,
    build_kind: BuildKind,
    reference_member: Option<&'a str>,
    rustdoc_json: &'a Path,
    features: &'a [&'a str],
    uses_default_features: bool,
}

/// Minimal workspace + cache directories for offline pipeline tests.
pub struct PipelineFixture {
    _workspace: TempDir,
    _cache: TempDir,
    _snapshots: TempDir,
    _output: TempDir,
    ctx: PipelineContext,
}

impl PipelineFixture {
    /// Copy the checked-in minimal workspace and initialize empty cache/output dirs.
    pub fn new() -> ElicitDocResult<Self> {
        let workspace =
            tempfile::tempdir().map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        copy_dir(&fixture_root().join("minimal-workspace"), workspace.path())?;

        let cache =
            tempfile::tempdir().map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        let snapshots =
            tempfile::tempdir().map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        let output =
            tempfile::tempdir().map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;

        let ctx = PipelineContext::new(
            workspace.path().to_path_buf(),
            cache.path().to_path_buf(),
            snapshots.path().to_path_buf(),
            output.path().to_path_buf(),
        )?;

        Ok(Self {
            _workspace: workspace,
            _cache: cache,
            _snapshots: snapshots,
            _output: output,
            ctx,
        })
    }

    pub fn workspace(&self) -> &Path {
        self._workspace.path()
    }

    pub fn cache_root(&self) -> &Path {
        self._cache.path()
    }

    pub fn output_dir(&self) -> &Path {
        self._output.path()
    }

    pub fn ctx(&mut self) -> &mut PipelineContext {
        &mut self.ctx
    }

    pub fn cache(&self) -> &CacheLayout {
        &self.ctx.cache
    }

    pub fn snapshots(&self) -> &crate::pipeline::SnapshotLayout {
        &self.ctx.snapshots
    }

    pub fn ui() -> PipelineUi {
        PipelineUi::hidden()
    }

    /// Write a minimal public struct into `{workspace}/target/doc/{crate}.json`.
    pub fn write_rustdoc(&self, crate_name: &str, type_name: &str) -> ElicitDocResult<PathBuf> {
        let doc_dir = self.workspace().join("target/doc");
        fs::create_dir_all(&doc_dir)
            .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        let path = doc_dir.join(format!("{crate_name}.json"));
        write_minimal_rustdoc(&path, crate_name, type_name)?;
        Ok(path)
    }

    /// Seed build artifacts for `member-elicitation` and `impl-dep-url`.
    pub fn seed_url_impl_builds(&mut self) -> ElicitDocResult<()> {
        let elicitation_json = self.write_rustdoc("elicitation", "Handle")?;
        let url_json = self.write_rustdoc("url", "Widget")?;

        self.seed_build(&SeedBuildSpec {
            key: &CacheKey::member("elicitation"),
            crate_name: "elicitation",
            build_kind: BuildKind::WorkspaceMember,
            reference_member: None,
            rustdoc_json: &elicitation_json,
            features: &["full"],
            uses_default_features: true,
        })?;
        self.seed_build(&SeedBuildSpec {
            key: &CacheKey::impl_dep("url"),
            crate_name: "url",
            build_kind: BuildKind::MemberDependency,
            reference_member: Some("elicitation"),
            rustdoc_json: &url_json,
            features: &["serde"],
            uses_default_features: true,
        })?;
        self.ctx.persist_manifest()
    }

    fn seed_build(&mut self, spec: &SeedBuildSpec<'_>) -> ElicitDocResult<()> {
        let feature_strings: Vec<String> = spec.features.iter().map(|f| (*f).to_string()).collect();
        let inputs = resolve_build_inputs(
            self.workspace(),
            &spec.key.stem(),
            spec.crate_name,
            &spec.build_kind,
            spec.reference_member,
            &feature_strings,
            spec.uses_default_features,
        )?;

        let cached_rustdoc =
            persist_rustdoc_to_cache(&self.ctx.cache, spec.key, spec.rustdoc_json)?;
        let fingerprint = fingerprint_rustdoc_json(&inputs, &cached_rustdoc)?;
        let rustdoc_record = self.ctx.cache.rustdoc_relative_path(spec.key);
        let built_at = self.ctx.manifest.generated_at.clone();

        let artifact = BuildArtifact {
            cache_key: spec.key.stem(),
            crate_name: spec.crate_name.to_string(),
            build_kind: spec.build_kind.clone(),
            reference_member: spec.reference_member.map(str::to_string),
            features: feature_strings.clone(),
            uses_default_features: spec.uses_default_features,
            rustdoc_json: rustdoc_record.clone(),
            built_at: built_at.clone(),
            fingerprint: Some(fingerprint.clone()),
        };
        write_json(&self.ctx.cache.build_artifact(spec.key), &artifact)?;
        self.ctx.manifest.upsert_build(BuildRecord {
            cache_key: spec.key.stem(),
            crate_name: spec.crate_name.to_string(),
            build_kind: spec.build_kind.clone(),
            reference_member: spec.reference_member.map(str::to_string),
            features: feature_strings,
            uses_default_features: spec.uses_default_features,
            rustdoc_json: rustdoc_record,
            inventory_path: None,
            built_at,
            fingerprint: Some(fingerprint),
        });
        Ok(())
    }

    /// Run pipeline stages up to the requested fixture depth.
    pub fn prepare(&mut self, target: StageFixtureSet) -> ElicitDocResult<()> {
        use crate::pipeline::{stage_assess, stage_extract, stage_inventory};

        self.seed_url_impl_builds()?;
        if target == StageFixtureSet::Build {
            return Ok(());
        }

        let options = url_only_options();
        let ui = Self::ui();
        stage_inventory(self.ctx(), &options, &ui)?;

        if target == StageFixtureSet::Inventory {
            return Ok(());
        }

        stage_extract(self.ctx(), &options, &ui)?;

        if target == StageFixtureSet::Extract {
            return Ok(());
        }

        stage_assess(self.ctx(), &full_impl_fixture_options(), &ui)?;
        Ok(())
    }

    pub fn build_inputs(&self, key: &CacheKey) -> ElicitDocResult<BuildInputs> {
        let build: BuildArtifact = read_json(&self.ctx.cache.build_artifact(key))?;
        resolve_build_inputs(
            self.workspace(),
            &build.cache_key,
            &build.crate_name,
            &build.build_kind,
            build.reference_member.as_deref(),
            &build.features,
            build.uses_default_features,
        )
    }
}

/// Stage options scoped to the url impl fixture (`elicitation` + `url` only).
pub fn url_only_options() -> StageOptions {
    StageOptions {
        force: false,
        only_crate: Some("url".to_string()),
        kind: Some(ReportKind::Impls),
    }
}

/// Options for assess/report when both seeded crates should produce output.
pub fn full_impl_fixture_options() -> StageOptions {
    StageOptions {
        force: false,
        only_crate: None,
        kind: Some(ReportKind::Impls),
    }
}

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn write_minimal_rustdoc(path: &Path, crate_name: &str, type_name: &str) -> ElicitDocResult<()> {
    let root_id = Id(1);
    let struct_id = Id(2);
    let crate_key = crate_name.replace('-', "_");

    let mut index = HashMap::new();
    index.insert(
        root_id,
        Item {
            id: root_id,
            crate_id: 0,
            name: Some(crate_key.clone()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            stability: None,
            const_stability: None,
            inner: ItemEnum::Module(Module {
                is_crate: true,
                items: vec![struct_id],
                is_stripped: false,
            }),
        },
    );
    index.insert(
        struct_id,
        Item {
            id: struct_id,
            crate_id: 0,
            name: Some(type_name.to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            stability: None,
            const_stability: None,
            inner: ItemEnum::Struct(Struct {
                kind: StructKind::Unit,
                impls: Vec::new(),
                generics: Generics {
                    params: Vec::new(),
                    where_predicates: Vec::new(),
                },
            }),
        },
    );

    let mut paths = HashMap::new();
    paths.insert(
        root_id,
        ItemSummary {
            crate_id: 0,
            path: vec![crate_key.clone()],
            kind: ItemKind::Module,
        },
    );
    paths.insert(
        struct_id,
        ItemSummary {
            crate_id: 0,
            path: vec![crate_key, type_name.to_string()],
            kind: ItemKind::Struct,
        },
    );

    let krate = Crate {
        root: root_id,
        crate_version: Some("0.1.0".to_string()),
        includes_private: false,
        index,
        paths,
        external_crates: HashMap::new(),
        target: Target {
            triple: "x86_64-unknown-linux-gnu".to_string(),
            target_features: Vec::new(),
        },
        format_version: rustdoc_types::FORMAT_VERSION,
    };

    let body = serde_json::to_string_pretty(&krate)
        .map_err(|e| crate::error::ElicitDocError::artifact(e.to_string()))?;
    fs::write(path, body).map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> ElicitDocResult<()> {
    if !from.is_dir() {
        return Err(crate::error::ElicitDocError::io(format!(
            "fixture directory missing: {}",
            from.display()
        )));
    }
    fs::create_dir_all(to).map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
    for entry in fs::read_dir(from).map_err(|e| crate::error::ElicitDocError::io(e.to_string()))? {
        let entry = entry.map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        let target = to.join(entry.file_name());
        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)
                .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        }
    }
    Ok(())
}
