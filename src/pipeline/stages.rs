//! Pipeline stage implementations.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use tracing::instrument;

use super::ui::PipelineUi;
use crate::collect::{
    DepBuildConfig, TypeFeatureProbe, collect_dep_serde_features, collect_elicit_complete_paths,
    collect_inventory_with_json_path, collect_member_dep_build_config,
    collect_member_dep_inventory_with_json_path, collect_proof_harness, collect_trait_impl_map,
    collect_trait_prereqs, collect_trait_prereqs_for_inventory, collect_trenchcoat_pairs,
    collect_type_methods,
};
use crate::error::ElicitDocResult;
use crate::gaps::{ImplGapEntry, ShadowGapEntry, build_impl_gaps, build_shadow_gaps};
use crate::impl_coverage::{ImplCoverageReport, ProofHarness, build_impl_coverage_report};
use crate::inventory::Inventory;
use crate::pipeline::manifest::{BuildKind, BuildRecord};
use crate::pipeline::{
    BuildArtifact, CacheKey, CacheLayout, CacheStatus, InventoryCache, RunManifest, SnapshotLayout,
    TRACKED_TARGETS, artifact_exists, fingerprint_rustdoc_json, load_cached_inventory,
    persist_rustdoc_to_cache, read_inventory_cache, read_json, resolve_build_inputs,
    resolve_dep_build_inputs, resolve_member_build_inputs, resolve_rustdoc_json_path, short_hash,
    validate_build_cache, validate_inventory_cache, write_inventory_cache, write_json,
    write_manifest,
};
use crate::report::{
    wrapper_aware_covered_count, write_impl_checklist_md, write_impl_coverage_csv,
    write_impl_gaps_csv, write_shadow_checklist_md, write_shadow_csv, write_shadow_gaps_csv,
    write_trenchcoats_csv,
};
use crate::shadow::{ShadowReport, build_shadow_report};
use crate::skip_list::{load_method_skip_map, load_skip_map};
use crate::summary::{ShadowSkippedPair, write_summary_md};
use crate::trenchcoat::{
    TrenchcoatEntry, WrapperCoverageMap, build_trenchcoat_report, build_wrapper_coverage_map,
};

fn crate_selected(options: &StageOptions, name: &str) -> bool {
    options
        .only_crate
        .as_ref()
        .is_none_or(|selected| selected == name)
}

fn shadow_pair_selected(options: &StageOptions, target: &str, shadow: &str) -> bool {
    options
        .only_crate
        .as_ref()
        .is_none_or(|selected| selected == target || selected == shadow)
}

fn full_run(options: &StageOptions) -> bool {
    options.only_crate.is_none()
}

/// Which half of the coverage doctor to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportKind {
    Impls,
    Shadows,
}

/// Shared paths and manifest for one pipeline invocation.
pub struct PipelineContext {
    pub workspace: PathBuf,
    pub cache: CacheLayout,
    pub snapshots: SnapshotLayout,
    pub output_dir: PathBuf,
    pub manifest: RunManifest,
}

/// Options controlling stage behavior.
#[derive(Debug, Clone, Default)]
pub struct StageOptions {
    pub force: bool,
    pub only_crate: Option<String>,
    pub kind: Option<ReportKind>,
}

impl PipelineContext {
    pub fn new(
        workspace: PathBuf,
        cache_dir: PathBuf,
        snapshots_dir: PathBuf,
        output_dir: PathBuf,
    ) -> ElicitDocResult<Self> {
        let cache = CacheLayout::new(cache_dir);
        cache
            .ensure_dirs()
            .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        let snapshots = SnapshotLayout::new(snapshots_dir);
        snapshots
            .ensure_dirs()
            .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        std::fs::create_dir_all(&output_dir)
            .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;

        let manifest = if artifact_exists(&cache.manifest()) {
            crate::pipeline::artifacts::read_manifest(&cache.manifest())?
        } else {
            RunManifest::new(workspace.clone())
        };

        Ok(Self {
            workspace,
            cache,
            snapshots,
            output_dir,
            manifest,
        })
    }

    pub fn persist_manifest(&self) -> ElicitDocResult<()> {
        write_manifest(&self.cache.manifest(), &self.manifest)
    }
}

/// Run all pipeline stages in order (equivalent to legacy `run`).
#[instrument(skip(ctx, ui))]
pub fn run_all(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let run_impls = matches!(options.kind, None | Some(ReportKind::Impls));
    let run_shadows = matches!(options.kind, None | Some(ReportKind::Shadows));

    if run_impls {
        ui.begin_stage("Impl pipeline");
    }
    let impl_data = if run_impls {
        Some(run_impl_pipeline(ctx, options, ui)?)
    } else {
        None
    };

    if run_shadows {
        ui.begin_stage("Shadow pipeline");
    }
    let shadow_data = if run_shadows {
        Some(run_shadow_pipeline(ctx, options, ui)?)
    } else {
        None
    };

    if full_run(options) {
        finalize_cache_digests(ctx, options, true, ui)?;
    }

    if full_run(options)
        && let (
            Some((impl_reports, impl_gaps, wrapper_coverage)),
            Some((shadow_reports, shadow_gaps, skipped)),
        ) = (&impl_data, &shadow_data)
    {
        stage_summarize(
            ctx,
            &SummarizeInputs {
                impl_reports,
                impl_gaps,
                wrapper_coverage: Some(wrapper_coverage),
                shadow_reports,
                shadow_gaps,
                skipped_shadow_pairs: skipped,
            },
            ui,
        )?;
    }

    Ok(())
}

pub fn stage_build(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    rehydrate_manifest_builds(ctx)?;
    let run_impls = matches!(options.kind, None | Some(ReportKind::Impls));
    let run_shadows = matches!(options.kind, None | Some(ReportKind::Shadows));

    if run_impls {
        stage_build_impl(ctx, options, ui)?;
    }
    if run_shadows {
        stage_build_shadow(ctx, options, ui)?;
    }
    ctx.persist_manifest()?;
    Ok(())
}

pub fn stage_inventory(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let run_impls = matches!(options.kind, None | Some(ReportKind::Impls));
    let run_shadows = matches!(options.kind, None | Some(ReportKind::Shadows));

    if run_impls {
        stage_inventory_impl(ctx, options, ui)?;
    }
    if run_shadows {
        stage_inventory_shadow(ctx, options, ui)?;
    }
    ctx.persist_manifest()?;
    finalize_cache_digests(ctx, options, false, ui)?;
    Ok(())
}

pub fn stage_extract(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let run_impls = matches!(options.kind, None | Some(ReportKind::Impls));
    let run_shadows = matches!(options.kind, None | Some(ReportKind::Shadows));

    if run_impls {
        stage_extract_impl(ctx, options, ui)?;
    }
    if run_shadows {
        stage_extract_shadow(ctx, options, ui)?;
    }
    if run_impls {
        finalize_cache_digests(ctx, options, true, ui)?;
    }
    Ok(())
}

pub fn stage_assess(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let run_impls = matches!(options.kind, None | Some(ReportKind::Impls));
    let run_shadows = matches!(options.kind, None | Some(ReportKind::Shadows));

    if run_impls {
        stage_assess_impl(ctx, options, ui)?;
    }
    if run_shadows {
        stage_assess_shadow(ctx, options, ui)?;
    }
    Ok(())
}

pub fn stage_report(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let run_impls = matches!(options.kind, None | Some(ReportKind::Impls));
    let run_shadows = matches!(options.kind, None | Some(ReportKind::Shadows));

    if run_impls {
        stage_report_impl(ctx, options, ui)?;
    }
    if run_shadows {
        stage_report_shadow(ctx, options, ui)?;
    }
    Ok(())
}

type ImplPipelineResult = (
    Vec<(String, ImplCoverageReport)>,
    Vec<ImplGapEntry>,
    WrapperCoverageMap,
);

type ShadowPipelineResult = (
    Vec<(String, String, ShadowReport)>,
    Vec<ShadowGapEntry>,
    Vec<ShadowSkippedPair>,
);

fn run_impl_pipeline(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<ImplPipelineResult> {
    ui.begin_stage("Build");
    stage_build_impl(ctx, options, ui)?;
    ui.begin_stage("Inventory");
    stage_inventory_impl(ctx, options, ui)?;
    ctx.persist_manifest()?;
    ui.begin_stage("Extract");
    stage_extract_impl(ctx, options, ui)?;
    ui.begin_stage("Assess");
    stage_assess_impl(ctx, options, ui)?;
    ui.begin_stage("Report");
    stage_report_impl(ctx, options, ui)?;
    load_impl_assessment(ctx, options)
}

fn run_shadow_pipeline(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<ShadowPipelineResult> {
    ui.begin_stage("Build");
    stage_build_shadow(ctx, options, ui)?;
    ui.begin_stage("Inventory");
    stage_inventory_shadow(ctx, options, ui)?;
    ctx.persist_manifest()?;
    ui.begin_stage("Extract");
    stage_extract_shadow(ctx, options, ui)?;
    ui.begin_stage("Assess");
    stage_assess_shadow(ctx, options, ui)?;
    ui.begin_stage("Report");
    stage_report_shadow(ctx, options, ui)?;
    load_shadow_assessment(ctx, options)
}

fn load_impl_assessment(
    ctx: &PipelineContext,
    options: &StageOptions,
) -> ElicitDocResult<ImplPipelineResult> {
    let wrapper_coverage: WrapperCoverageMap = read_json(&ctx.cache.wrapper_coverage_artifact())?;
    let impl_gaps: Vec<ImplGapEntry> = if should_write_impl_gaps(options) {
        read_json(&ctx.cache.impl_gaps_artifact())?
    } else {
        Vec::new()
    };

    let mut reports = Vec::new();
    if crate_selected(options, "elicitation") {
        let path = ctx.cache.impl_report_artifact("elicitation");
        if artifact_exists(&path) {
            reports.push(("elicitation".to_string(), read_json(&path)?));
        }
    }
    for target in TRACKED_TARGETS {
        if !crate_selected(options, target.upstream) {
            continue;
        }
        let path = ctx.cache.impl_report_artifact(target.upstream);
        if !artifact_exists(&path) {
            continue;
        }
        reports.push((target.upstream.to_string(), read_json(&path)?));
    }

    Ok((reports, impl_gaps, wrapper_coverage))
}

fn load_shadow_assessment(
    ctx: &PipelineContext,
    options: &StageOptions,
) -> ElicitDocResult<ShadowPipelineResult> {
    let shadow_gaps: Vec<ShadowGapEntry> = if should_write_shadow_gaps(options) {
        read_json(&ctx.cache.shadow_gaps_artifact())?
    } else {
        Vec::new()
    };
    let skipped: Vec<ShadowSkippedPair> =
        if artifact_exists(&ctx.cache.skipped_shadow_pairs_artifact()) {
            read_json(&ctx.cache.skipped_shadow_pairs_artifact())?
        } else {
            Vec::new()
        };

    let mut reports = Vec::new();
    for target in TRACKED_TARGETS {
        if shadow_pair_selected(options, target.upstream, target.shadow) {
            let path = ctx.cache.shadow_report_artifact(target.upstream);
            if artifact_exists(&path) {
                reports.push((
                    target.upstream.to_string(),
                    target.shadow.to_string(),
                    read_json(&path)?,
                ));
            }
        }
    }

    Ok((reports, shadow_gaps, skipped))
}

#[instrument(skip(ctx, ui))]
fn stage_build_impl(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let impl_targets: Vec<_> = TRACKED_TARGETS
        .iter()
        .filter(|target| crate_selected(options, target.upstream) && target.elicitation_impl)
        .collect();
    let include_elicitation = crate_selected(options, "elicitation");
    let total = impl_targets.len() + usize::from(include_elicitation);
    let mut index = 0;

    if include_elicitation {
        index += 1;
        ui.begin_target("build", index, total, "elicitation");
        let elicitation_key = CacheKey::member("elicitation");
        build_member(ctx, &elicitation_key, "elicitation", &["full"], options, ui)?;
    }

    for target in impl_targets {
        index += 1;
        ui.begin_target("build", index, total, target.upstream);
        let key = CacheKey::impl_dep(target.upstream);
        let dep_config = resolve_dep_build_config(
            &ctx.workspace,
            "elicitation",
            target.upstream,
            target.impl_dep_features,
        );
        build_member_dep(
            ctx,
            &key,
            "elicitation",
            target.upstream,
            &dep_config,
            options,
            ui,
        )?;
    }
    Ok(())
}

#[instrument(skip(ctx, ui))]
fn stage_build_shadow(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let shadow_targets: Vec<_> = TRACKED_TARGETS
        .iter()
        .filter(|target| shadow_pair_selected(options, target.upstream, target.shadow))
        .collect();
    let total = shadow_targets.len();
    let mut index = 0;

    for target in shadow_targets {
        index += 1;
        ui.begin_target("build", index, total, target.upstream);
        let shadow_key = CacheKey::member(target.shadow);
        if let Err(error) = build_member(ctx, &shadow_key, target.shadow, &[], options, ui) {
            let message = format!("{} → {}: {error}", target.upstream, target.shadow);
            ui.skipped(&message);
            ctx.manifest.record_skip(
                target.upstream,
                target.shadow,
                &shadow_key,
                error.to_string(),
            );
            continue;
        }

        let target_key = CacheKey::shadow_dep(target.shadow, target.upstream);
        let dep_config =
            resolve_dep_build_config(&ctx.workspace, target.shadow, target.upstream, &[]);
        if let Err(error) = build_member_dep(
            ctx,
            &target_key,
            target.shadow,
            target.upstream,
            &dep_config,
            options,
            ui,
        ) {
            let message = format!("{} upstream {}: {error}", target.shadow, target.upstream);
            ui.skipped(&message);
            ctx.manifest.record_skip(
                target.upstream,
                target.shadow,
                &target_key,
                error.to_string(),
            );
        }
    }
    Ok(())
}

fn build_member(
    ctx: &mut PipelineContext,
    key: &CacheKey,
    crate_name: &str,
    features: &[&str],
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let artifact_path = ctx.cache.build_artifact(key);
    let inputs = resolve_member_build_inputs(&ctx.workspace, &key.stem(), crate_name, features)?;

    if !options.force
        && let Ok(existing) = read_json::<BuildArtifact>(&artifact_path)
    {
        let rustdoc_path = resolve_rustdoc_json_path(&ctx.cache, key, &existing.rustdoc_json);
        if let CacheStatus::Valid(fingerprint) =
            validate_build_cache(&inputs, &rustdoc_path, existing.fingerprint.as_ref())
        {
            ui.cache_hit(&artifact_path, &short_hash(&fingerprint.rustdoc_sha256));
            upsert_build_from_artifact(ctx, key, &existing);
            return Ok(());
        }
    }

    let spinner = ui.spinner(format!("building docs: {crate_name}…"));
    let (_inventory, json_path) =
        collect_inventory_with_json_path(&ctx.workspace, crate_name, features)?;
    spinner.finish_with_message(format!("✓ {crate_name} docs built"));

    let cached_rustdoc = persist_rustdoc_to_cache(&ctx.cache, key, &json_path)?;
    let fingerprint = fingerprint_rustdoc_json(&inputs, &cached_rustdoc)?;
    let rustdoc_record = ctx.cache.rustdoc_relative_path(key);
    let built_at = RunManifest::new(ctx.workspace.clone()).generated_at;
    let artifact = BuildArtifact {
        cache_key: key.stem(),
        crate_name: crate_name.to_string(),
        build_kind: BuildKind::WorkspaceMember,
        reference_member: None,
        features: features.iter().map(|f| (*f).to_string()).collect(),
        uses_default_features: true,
        rustdoc_json: rustdoc_record.clone(),
        built_at: built_at.clone(),
        fingerprint: Some(fingerprint.clone()),
    };
    write_json(&artifact_path, &artifact)?;
    ctx.manifest.upsert_build(BuildRecord {
        cache_key: key.stem(),
        crate_name: crate_name.to_string(),
        build_kind: BuildKind::WorkspaceMember,
        reference_member: None,
        features: artifact.features.clone(),
        uses_default_features: true,
        rustdoc_json: rustdoc_record,
        inventory_path: None,
        built_at,
        fingerprint: Some(fingerprint),
    });
    ui.cached(format!("build {}", artifact_path.display()));
    Ok(())
}

fn build_member_dep(
    ctx: &mut PipelineContext,
    key: &CacheKey,
    member_crate: &str,
    dep_crate: &str,
    dep_config: &DepBuildConfig,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let artifact_path = ctx.cache.build_artifact(key);
    let inputs = resolve_dep_build_inputs(
        &ctx.workspace,
        &key.stem(),
        member_crate,
        dep_crate,
        dep_config,
    )?;

    if !options.force
        && let Ok(existing) = read_json::<BuildArtifact>(&artifact_path)
    {
        let rustdoc_path = resolve_rustdoc_json_path(&ctx.cache, key, &existing.rustdoc_json);
        if let CacheStatus::Valid(fingerprint) =
            validate_build_cache(&inputs, &rustdoc_path, existing.fingerprint.as_ref())
        {
            ui.cache_hit(&artifact_path, &short_hash(&fingerprint.rustdoc_sha256));
            upsert_build_from_artifact(ctx, key, &existing);
            return Ok(());
        }
    }

    let activated_refs: Vec<&str> = dep_config
        .activated_features
        .iter()
        .map(String::as_str)
        .collect();
    let spinner = ui.spinner(format!("building docs: {dep_crate}…"));
    let (_inventory, json_path) = collect_member_dep_inventory_with_json_path(
        &ctx.workspace,
        member_crate,
        dep_crate,
        &activated_refs,
        dep_config.uses_default_features,
    )?;
    spinner.finish_with_message(format!("✓ {dep_crate} docs built"));

    let cached_rustdoc = persist_rustdoc_to_cache(&ctx.cache, key, &json_path)?;
    let fingerprint = fingerprint_rustdoc_json(&inputs, &cached_rustdoc)?;
    let rustdoc_record = ctx.cache.rustdoc_relative_path(key);
    let built_at = RunManifest::new(ctx.workspace.clone()).generated_at;
    let build_kind = BuildKind::MemberDependency;
    let artifact = BuildArtifact {
        cache_key: key.stem(),
        crate_name: dep_crate.to_string(),
        build_kind: build_kind.clone(),
        reference_member: Some(member_crate.to_string()),
        features: dep_config.activated_features.clone(),
        uses_default_features: dep_config.uses_default_features,
        rustdoc_json: rustdoc_record.clone(),
        built_at: built_at.clone(),
        fingerprint: Some(fingerprint.clone()),
    };
    write_json(&artifact_path, &artifact)?;
    ctx.manifest.upsert_build(BuildRecord {
        cache_key: key.stem(),
        crate_name: dep_crate.to_string(),
        build_kind,
        reference_member: Some(member_crate.to_string()),
        features: dep_config.activated_features.clone(),
        uses_default_features: dep_config.uses_default_features,
        rustdoc_json: rustdoc_record,
        inventory_path: None,
        built_at,
        fingerprint: Some(fingerprint),
    });
    ui.cached(format!("build {}", artifact_path.display()));
    Ok(())
}

fn stage_inventory_impl(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    inventory_from_build(ctx, &CacheKey::member("elicitation"), options, ui)?;

    for target in TRACKED_TARGETS {
        if !crate_selected(options, target.upstream) {
            continue;
        }
        let key = CacheKey::impl_dep(target.upstream);
        if ctx.manifest.find_build(&key).is_some() {
            inventory_from_build(ctx, &key, options, ui)?;
        }
    }
    Ok(())
}

fn stage_inventory_shadow(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    for target in TRACKED_TARGETS {
        if shadow_pair_selected(options, target.upstream, target.shadow) {
            let shadow_key = CacheKey::member(target.shadow);
            if ctx.manifest.find_build(&shadow_key).is_some() {
                inventory_from_build(ctx, &shadow_key, options, ui)?;
            }
            let target_key = CacheKey::shadow_dep(target.shadow, target.upstream);
            if ctx.manifest.find_build(&target_key).is_some() {
                inventory_from_build(ctx, &target_key, options, ui)?;
            }
        }
    }
    Ok(())
}

fn inventory_from_build(
    ctx: &mut PipelineContext,
    key: &CacheKey,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let inventory_path = ctx.cache.inventory_artifact(key);
    let build: BuildArtifact = read_json(&ctx.cache.build_artifact(key))?;
    let rustdoc_path = resolve_rustdoc_json_path(&ctx.cache, key, &build.rustdoc_json);
    let inputs = resolve_build_inputs(
        &ctx.workspace,
        &build.cache_key,
        &build.crate_name,
        &build.build_kind,
        build.reference_member.as_deref(),
        &build.features,
        build.uses_default_features,
    )?;

    if !options.force
        && inventory_path.is_file()
        && let Ok(cached) = read_inventory_cache(&inventory_path)
        && let CacheStatus::Valid(fingerprint) =
            validate_inventory_cache(&inputs, &rustdoc_path, Some(&cached.fingerprint))
    {
        let matches_build = build
            .fingerprint
            .as_ref()
            .is_none_or(|build_fp| build_fp == &cached.fingerprint);
        if matches_build {
            if let Some(record) = ctx
                .manifest
                .builds
                .iter_mut()
                .find(|b| b.cache_key == key.stem())
            {
                record.inventory_path = Some(ctx.cache.inventory_relative_path(key));
            }
            ensure_inventory_digest(ctx, key, &build)?;
            ui.cache_hit(&inventory_path, &short_hash(&fingerprint.rustdoc_sha256));
            return Ok(());
        }
    }

    let prefix_match = matches!(build.build_kind, BuildKind::MemberDependency);
    let inventory =
        crate::collect::parse_rustdoc_json(&rustdoc_path, &build.crate_name, prefix_match)?;

    let fingerprint = if let Some(fingerprint) = build.fingerprint.clone() {
        fingerprint
    } else {
        fingerprint_rustdoc_json(&inputs, &rustdoc_path)?
    };

    write_inventory_cache(
        &inventory_path,
        &InventoryCache {
            fingerprint,
            inventory: inventory.clone(),
        },
    )?;
    if let Some(record) = ctx
        .manifest
        .builds
        .iter_mut()
        .find(|b| b.cache_key == key.stem())
    {
        record.inventory_path = Some(ctx.cache.inventory_relative_path(key));
    }

    crate::digest::write_inventory_digest(&ctx.cache, &ctx.snapshots, key, &build, &inventory)?;
    ui.cached(format!(
        "inventory {}  ({} items)",
        inventory_path.display(),
        inventory.items.len()
    ));
    Ok(())
}

fn ensure_inventory_digest(
    ctx: &PipelineContext,
    key: &CacheKey,
    build: &BuildArtifact,
) -> ElicitDocResult<()> {
    let digest_md = ctx.snapshots.inventory_digest_md(&key.stem());
    if digest_md.is_file() {
        return Ok(());
    }
    let inventory = load_cached_inventory(&ctx.cache.inventory_artifact(key))?;
    crate::digest::write_inventory_digest(&ctx.cache, &ctx.snapshots, key, build, &inventory)?;
    Ok(())
}

fn finalize_cache_digests(
    ctx: &PipelineContext,
    options: &StageOptions,
    include_trenchcoat_overlays: bool,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    crate::digest::finalize_cache_digests(ctx, options, include_trenchcoat_overlays)?;
    ui.cached(format!(
        "pipeline snapshots and {}",
        ctx.snapshots.index_md().display()
    ));
    Ok(())
}

#[instrument(skip(ctx, ui))]
fn stage_extract_impl(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let elicitation_key = CacheKey::member("elicitation");
    let elicitation_build: BuildArtifact = read_json(&ctx.cache.build_artifact(&elicitation_key))?;
    let elicitation_rustdoc = resolve_rustdoc_json_path(
        &ctx.cache,
        &elicitation_key,
        &elicitation_build.rustdoc_json,
    );

    if !artifact_exists(&ctx.cache.proof_harness_artifact()) || options.force {
        let harness = load_proof_harness(&ctx.workspace)?;
        write_json(&ctx.cache.proof_harness_artifact(), &harness)?;
        ui.cached(format!(
            "proof harness {}",
            ctx.cache.proof_harness_artifact().display()
        ));
    }

    extract_member_traits(
        ctx,
        &elicitation_key,
        &elicitation_build,
        false,
        options,
        ui,
    )?;

    if !artifact_exists(&ctx.cache.trenchcoats_artifact()) || options.force {
        let pairs = collect_trenchcoat_pairs(&elicitation_rustdoc)?;
        write_json(&ctx.cache.trenchcoats_artifact(), &pairs)?;
        ui.cached(format!(
            "trenchcoats {}",
            ctx.cache.trenchcoats_artifact().display()
        ));
    }

    if !artifact_exists(&ctx.cache.wrapper_coverage_artifact()) || options.force {
        let complete = read_json(&ctx.cache.complete_artifact(&elicitation_key))?;
        let wrapper_prereqs: HashMap<String, crate::collect::TraitPrereqs> =
            read_json(&ctx.cache.prereqs_artifact(&elicitation_key))?;
        let pairs: Vec<(String, String)> = read_json(&ctx.cache.trenchcoats_artifact())?;
        let wrapper_coverage = build_wrapper_coverage_map(&pairs, &complete, &wrapper_prereqs);
        write_json(&ctx.cache.wrapper_coverage_artifact(), &wrapper_coverage)?;
        ui.cached(format!(
            "wrapper coverage {}",
            ctx.cache.wrapper_coverage_artifact().display()
        ));
    }

    for target in TRACKED_TARGETS {
        if !crate_selected(options, target.upstream) {
            continue;
        }
        if !target.elicitation_impl {
            continue;
        }
        let key = CacheKey::impl_dep(target.upstream);
        if ctx.manifest.find_build(&key).is_none() {
            continue;
        }

        let dep_build: BuildArtifact = read_json(&ctx.cache.build_artifact(&key))?;
        let dep_rustdoc = resolve_rustdoc_json_path(&ctx.cache, &key, &dep_build.rustdoc_json);
        let dep_config = resolve_dep_build_config(
            &ctx.workspace,
            "elicitation",
            target.upstream,
            target.impl_dep_features,
        );
        let config_path = ctx.cache.build_config_artifact(&key);
        if !artifact_exists(&config_path) || options.force {
            write_json(&config_path, &dep_config)?;
        }

        let source = load_cached_inventory(&ctx.cache.inventory_artifact(&key))?;
        let mut prereqs = collect_trait_prereqs_for_inventory(&dep_rustdoc, &source)?;
        let elicit_prereqs = collect_trait_prereqs_for_inventory(&elicitation_rustdoc, &source)?;
        for (path, p) in elicit_prereqs {
            prereqs.entry(path).or_default().merge(&p);
        }
        write_json(&ctx.cache.prereqs_artifact(&key), &prereqs)?;

        let probes_path = ctx.cache.feature_probes_artifact(target.upstream);
        if !artifact_exists(&probes_path) || options.force {
            let activated_owned = dep_config.activated_features.clone();
            let activated_refs: Vec<&str> = activated_owned.iter().map(String::as_str).collect();
            let row_feature_probes = match collect_dep_serde_features(
                &ctx.workspace,
                target.upstream,
                &activated_refs,
                dep_config.uses_default_features,
            ) {
                Ok((available_features, expanded_activated_features)) => {
                    let expanded_activated: BTreeSet<&str> = expanded_activated_features
                        .iter()
                        .map(String::as_str)
                        .collect();
                    let candidate_unlock_features: Vec<String> = available_features
                        .into_iter()
                        .filter(|feature| !expanded_activated.contains(feature.as_str()))
                        .collect();
                    build_type_feature_probes(
                        &ctx.workspace,
                        target.upstream,
                        &source,
                        &activated_owned,
                        &candidate_unlock_features,
                        dep_config.uses_default_features,
                    )
                }
                Err(error) => {
                    tracing::warn!(
                        crate_name = target.upstream,
                        error = %error,
                        "could not collect target-crate feature unlock hints"
                    );
                    HashMap::new()
                }
            };
            write_json(&probes_path, &row_feature_probes)?;
        }

        ui.cached(format!(
            "extracts for {} (prereqs + feature probes)",
            target.upstream
        ));
    }

    Ok(())
}

fn stage_extract_shadow(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    for target in TRACKED_TARGETS {
        if !shadow_pair_selected(options, target.upstream, target.shadow) {
            continue;
        }
        let shadow_key = CacheKey::member(target.shadow);
        if ctx.manifest.find_build(&shadow_key).is_some() {
            let shadow_build: BuildArtifact = read_json(&ctx.cache.build_artifact(&shadow_key))?;
            extract_member_traits(ctx, &shadow_key, &shadow_build, false, options, ui)?;
        }
    }
    Ok(())
}

fn extract_member_traits(
    ctx: &PipelineContext,
    key: &CacheKey,
    build: &BuildArtifact,
    prefix_match: bool,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let rustdoc_path = resolve_rustdoc_json_path(&ctx.cache, key, &build.rustdoc_json);
    let complete_path = ctx.cache.complete_artifact(key);
    if !artifact_exists(&complete_path) || options.force {
        let complete = collect_elicit_complete_paths(&rustdoc_path, &build.crate_name)?;
        write_json(&complete_path, &complete)?;
    }

    let prereqs_path = ctx.cache.prereqs_artifact(key);
    if !artifact_exists(&prereqs_path) || options.force {
        let prereqs = collect_trait_prereqs(&rustdoc_path, &build.crate_name, prefix_match)?;
        write_json(&prereqs_path, &prereqs)?;
    }

    ui.cached(format!(
        "extracts for {} (complete + prereqs)",
        build.crate_name
    ));
    Ok(())
}

fn stage_assess_impl(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let elicitation_key = CacheKey::member("elicitation");
    let complete: crate::collect::ElicitCompleteSet =
        read_json(&ctx.cache.complete_artifact(&elicitation_key))?;
    let harness: ProofHarness = read_json(&ctx.cache.proof_harness_artifact())?;
    let wrapper_coverage: WrapperCoverageMap = read_json(&ctx.cache.wrapper_coverage_artifact())?;

    let mut all_reports: Vec<(String, ImplCoverageReport)> = Vec::new();
    let mut combined_foreign_prereqs: HashMap<String, crate::collect::TraitPrereqs> =
        HashMap::new();
    let mut type_feature_probes: HashMap<String, HashMap<String, TypeFeatureProbe>> =
        HashMap::new();

    for target in TRACKED_TARGETS {
        if !crate_selected(options, target.upstream) {
            continue;
        }
        if !target.elicitation_impl {
            continue;
        }
        let key = CacheKey::impl_dep(target.upstream);
        if ctx.manifest.find_build(&key).is_none() {
            continue;
        }

        let source = load_cached_inventory(&ctx.cache.inventory_artifact(&key))?;
        let prereqs: HashMap<String, crate::collect::TraitPrereqs> =
            read_json(&ctx.cache.prereqs_artifact(&key))?;
        for (path, p) in &prereqs {
            combined_foreign_prereqs
                .entry(path.clone())
                .or_default()
                .merge(p);
        }

        let probes_path = ctx.cache.feature_probes_artifact(target.upstream);
        if artifact_exists(&probes_path) {
            type_feature_probes.insert(target.upstream.to_string(), read_json(&probes_path)?);
        }

        let report = build_impl_coverage_report(&source, &complete, &harness, &prereqs);
        write_json(&ctx.cache.impl_report_artifact(target.upstream), &report)?;
        all_reports.push((target.upstream.to_string(), report));
        ui.cached(format!("impl coverage for {}", target.upstream));
    }

    if crate_selected(options, "elicitation") {
        let source = load_cached_inventory(&ctx.cache.inventory_artifact(&elicitation_key))?;
        let prereqs: HashMap<String, crate::collect::TraitPrereqs> =
            read_json(&ctx.cache.prereqs_artifact(&elicitation_key))?;
        let report = build_impl_coverage_report(&source, &complete, &harness, &prereqs);
        write_json(&ctx.cache.impl_report_artifact("elicitation"), &report)?;
        all_reports.push(("elicitation".to_string(), report));
        ui.cached("impl coverage for elicitation");
    }

    if should_write_impl_gaps(options) {
        let pairs: Vec<(&str, &ImplCoverageReport)> =
            all_reports.iter().map(|(n, r)| (n.as_str(), r)).collect();
        let gaps = build_impl_gaps(&pairs, &type_feature_probes, &wrapper_coverage);
        write_json(&ctx.cache.impl_gaps_artifact(), &gaps)?;

        if full_run(options) {
            let pairs: Vec<(String, String)> = read_json(&ctx.cache.trenchcoats_artifact())?;
            let wrapper_prereqs: HashMap<String, crate::collect::TraitPrereqs> =
                read_json(&ctx.cache.prereqs_artifact(&elicitation_key))?;
            let trenchcoats = build_trenchcoat_report(
                &pairs,
                &complete,
                &wrapper_prereqs,
                &combined_foreign_prereqs,
            );
            write_json(&ctx.cache.trenchcoat_report_artifact(), &trenchcoats)?;
        }
    }

    Ok(())
}

fn stage_assess_shadow(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let mut all_shadow: Vec<(String, String, ShadowReport)> = Vec::new();
    let mut skipped: Vec<ShadowSkippedPair> = Vec::new();

    for target in TRACKED_TARGETS {
        if !shadow_pair_selected(options, target.upstream, target.shadow) {
            continue;
        }
        let target_key = CacheKey::shadow_dep(target.shadow, target.upstream);
        let shadow_key = CacheKey::member(target.shadow);

        if ctx.manifest.find_build(&target_key).is_none()
            || ctx.manifest.find_build(&shadow_key).is_none()
        {
            if let Some(skip) = ctx
                .manifest
                .skipped
                .iter()
                .find(|s| s.upstream_crate == target.upstream)
            {
                skipped.push(ShadowSkippedPair {
                    upstream_crate: skip.upstream_crate.clone(),
                    shadow_crate: skip.shadow_crate.clone(),
                    error: skip.error.clone(),
                });
            }
            continue;
        }

        let target_inv = load_cached_inventory(&ctx.cache.inventory_artifact(&target_key))?;
        let shadow_inv = load_cached_inventory(&ctx.cache.inventory_artifact(&shadow_key))?;
        let shadow_complete: crate::collect::ElicitCompleteSet =
            read_json(&ctx.cache.complete_artifact(&shadow_key))?;
        let shadow_prereqs: HashMap<String, crate::collect::TraitPrereqs> =
            read_json(&ctx.cache.prereqs_artifact(&shadow_key))?;

        let target_build: BuildArtifact = read_json(&ctx.cache.build_artifact(&target_key))?;
        let shadow_build: BuildArtifact = read_json(&ctx.cache.build_artifact(&shadow_key))?;
        let target_rustdoc =
            resolve_rustdoc_json_path(&ctx.cache, &target_key, &target_build.rustdoc_json);
        let shadow_rustdoc =
            resolve_rustdoc_json_path(&ctx.cache, &shadow_key, &shadow_build.rustdoc_json);
        let target_methods = collect_type_methods(&target_rustdoc).unwrap_or_default();
        let shadow_methods = collect_type_methods(&shadow_rustdoc).unwrap_or_default();
        let target_trait_impls = collect_trait_impl_map(&target_rustdoc).unwrap_or_default();
        let shadow_trait_impls = collect_trait_impl_map(&shadow_rustdoc).unwrap_or_default();

        let report = build_shadow_report(
            &target_inv,
            &shadow_inv,
            &shadow_complete,
            &shadow_prereqs,
            &crate::shadow::ShadowBuildMaps {
                target_methods: &target_methods,
                shadow_methods: &shadow_methods,
                target_trait_impls: &target_trait_impls,
                shadow_trait_impls: &shadow_trait_impls,
            },
        );
        write_json(&ctx.cache.shadow_report_artifact(target.upstream), &report)?;
        all_shadow.push((
            target.upstream.to_string(),
            target.shadow.to_string(),
            report,
        ));
        ui.cached(format!("shadow coverage for {}", target.upstream));
    }

    write_json(&ctx.cache.skipped_shadow_pairs_artifact(), &skipped)?;

    if should_write_shadow_gaps(options) {
        let pairs: Vec<(&str, &str, &ShadowReport)> = all_shadow
            .iter()
            .map(|(t, s, r)| (t.as_str(), s.as_str(), r))
            .collect();
        let gaps = build_shadow_gaps(&pairs)?;
        write_json(&ctx.cache.shadow_gaps_artifact(), &gaps)?;
    }

    Ok(())
}

fn stage_report_impl(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let wrapper_coverage: WrapperCoverageMap =
        read_json(&ctx.cache.wrapper_coverage_artifact()).unwrap_or_default();

    for target in TRACKED_TARGETS {
        if !crate_selected(options, target.upstream) {
            continue;
        }
        let report_path = ctx.cache.impl_report_artifact(target.upstream);
        if !artifact_exists(&report_path) {
            continue;
        }
        let report: ImplCoverageReport = read_json(&report_path)?;
        let probes_path = ctx.cache.feature_probes_artifact(target.upstream);
        let probes = if artifact_exists(&probes_path) {
            Some(read_json(&probes_path)?)
        } else {
            None
        };
        let safe_name = target.upstream.replace('-', "_");
        let path = ctx.output_dir.join(format!("{safe_name}.csv"));
        write_impl_coverage_csv(&report, probes.as_ref(), Some(&wrapper_coverage), &path)?;
        let checklist_path = ctx.output_dir.join(format!("{safe_name}.checklist.md"));
        let patches_dir = ctx
            .output_dir
            .parent()
            .unwrap_or(&ctx.output_dir)
            .join("patches");
        let skip = load_skip_map(&patches_dir, target.upstream);
        write_impl_checklist_md(
            &report,
            Some(&wrapper_coverage),
            Some(&skip),
            &checklist_path,
        )?;
        let covered = wrapper_aware_covered_count(&report, Some(&wrapper_coverage));
        ui.wrote(&path, Some(&report.summary(Some(covered))));
    }

    if crate_selected(options, "elicitation") {
        let report_path = ctx.cache.impl_report_artifact("elicitation");
        if artifact_exists(&report_path) {
            let report: ImplCoverageReport = read_json(&report_path)?;
            let path = ctx.output_dir.join("internal.csv");
            write_impl_coverage_csv(&report, None, Some(&wrapper_coverage), &path)?;
            let covered = wrapper_aware_covered_count(&report, Some(&wrapper_coverage));
            ui.wrote(&path, Some(&report.summary(Some(covered))));
        }
    }

    if should_write_impl_gaps(options) && artifact_exists(&ctx.cache.impl_gaps_artifact()) {
        let gaps: Vec<ImplGapEntry> = read_json(&ctx.cache.impl_gaps_artifact())?;
        let gaps_path = ctx.output_dir.join("gaps-impl.csv");
        write_impl_gaps_csv(&gaps, &gaps_path)?;
        ui.wrote(&gaps_path, None);

        if full_run(options) && artifact_exists(&ctx.cache.trenchcoat_report_artifact()) {
            let trenchcoats: Vec<TrenchcoatEntry> =
                read_json(&ctx.cache.trenchcoat_report_artifact())?;
            let tc_path = ctx.output_dir.join("trenchcoats.csv");
            write_trenchcoats_csv(&trenchcoats, &tc_path)?;
            ui.wrote(&tc_path, None);
        }
    }

    Ok(())
}

fn stage_report_shadow(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    for target in TRACKED_TARGETS {
        if !shadow_pair_selected(options, target.upstream, target.shadow) {
            continue;
        }
        let report_path = ctx.cache.shadow_report_artifact(target.upstream);
        if !artifact_exists(&report_path) {
            continue;
        }
        let report: ShadowReport = read_json(&report_path)?;
        let path = ctx
            .output_dir
            .join(format!("shadow-{}.csv", target.upstream));
        write_shadow_csv(&report, &path)?;
        ui.wrote(&path, Some(&report.summary()));
        let has_method_coverage = !report.method_coverage.is_empty();
        let has_missing_types = report.rows.iter().any(|r| {
            r.status == crate::shadow::ShadowStatus::Missing
                && matches!(
                    r.item_kind,
                    crate::inventory::ItemKind::Struct | crate::inventory::ItemKind::Enum
                )
        });
        if has_method_coverage || has_missing_types {
            let checklist_path = ctx
                .output_dir
                .join(format!("shadow-{}.checklist.md", target.upstream));
            let patches_dir = ctx
                .output_dir
                .parent()
                .unwrap_or(&ctx.output_dir)
                .join("patches");
            let type_skip = load_skip_map(&patches_dir, target.upstream);
            let method_skip = load_method_skip_map(&patches_dir, target.upstream);
            write_shadow_checklist_md(
                &report,
                Some(&type_skip).filter(|m| !m.is_empty()),
                Some(&method_skip).filter(|m| !m.is_empty()),
                &checklist_path,
            )?;
            ui.wrote(&checklist_path, None);
        }
    }

    if should_write_shadow_gaps(options) && artifact_exists(&ctx.cache.shadow_gaps_artifact()) {
        let gaps: Vec<ShadowGapEntry> = read_json(&ctx.cache.shadow_gaps_artifact())?;
        let gaps_path = ctx.output_dir.join("gaps-shadow.csv");
        write_shadow_gaps_csv(&gaps, &gaps_path)?;
        ui.wrote(&gaps_path, None);
    }

    Ok(())
}

/// Inputs for the summarize stage.
pub struct SummarizeInputs<'a> {
    pub impl_reports: &'a [(String, ImplCoverageReport)],
    pub impl_gaps: &'a [ImplGapEntry],
    pub wrapper_coverage: Option<&'a WrapperCoverageMap>,
    pub shadow_reports: &'a [(String, String, ShadowReport)],
    pub shadow_gaps: &'a [ShadowGapEntry],
    pub skipped_shadow_pairs: &'a [ShadowSkippedPair],
}

pub fn summarize_from_cache(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let impl_data = load_impl_assessment(ctx, options)?;
    let shadow_data = load_shadow_assessment(ctx, options)?;
    stage_summarize(
        ctx,
        &SummarizeInputs {
            impl_reports: &impl_data.0,
            impl_gaps: &impl_data.1,
            wrapper_coverage: Some(&impl_data.2),
            shadow_reports: &shadow_data.0,
            shadow_gaps: &shadow_data.1,
            skipped_shadow_pairs: &shadow_data.2,
        },
        ui,
    )
}

pub fn stage_summarize(
    ctx: &PipelineContext,
    inputs: &SummarizeInputs<'_>,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let shadow_core_support = crate::digest::load_or_build_shadow_core_support_digest(ctx)?;

    let summary_path = ctx.output_dir.join("summary.md");
    write_summary_md(
        &crate::summary::SummaryInputs {
            impl_reports: inputs.impl_reports,
            impl_gaps: inputs.impl_gaps,
            wrapper_coverage: inputs.wrapper_coverage,
            shadow_reports: inputs.shadow_reports,
            shadow_gaps: inputs.shadow_gaps,
            skipped_shadow_pairs: inputs.skipped_shadow_pairs,
            shadow_core_support: shadow_core_support.as_ref(),
        },
        &summary_path,
    )?;
    ui.wrote(&summary_path, None);
    Ok(())
}

fn should_write_impl_gaps(options: &StageOptions) -> bool {
    full_run(options)
}

fn should_write_shadow_gaps(options: &StageOptions) -> bool {
    full_run(options)
}

fn load_proof_harness(workspace: &Path) -> ElicitDocResult<ProofHarness> {
    let harness_non_empty = workspace.join("crates/elicitation/tests/proof_non_empty_test.rs");
    let harness_composition = workspace.join("crates/elicitation/tests/proof_composition_test.rs");

    let mut harness = collect_proof_harness(&harness_non_empty)?;
    if harness_composition.exists() {
        let comp = collect_proof_harness(&harness_composition)?;
        harness.non_empty_types.extend(comp.non_empty_types);
        harness.composition_pairs.extend(comp.composition_pairs);
    }
    Ok(harness)
}

fn resolve_dep_build_config(
    workspace: &Path,
    member_crate_name: &str,
    crate_name: &str,
    fallback_features: &[&str],
) -> DepBuildConfig {
    match collect_member_dep_build_config(workspace, member_crate_name, crate_name) {
        Ok(config) => config,
        Err(e) => {
            tracing::warn!(
                member_crate_name,
                crate_name,
                error = %e,
                "falling back to baked-in dependency feature hints"
            );
            DepBuildConfig {
                activated_features: fallback_features.iter().map(|f| (*f).to_string()).collect(),
                uses_default_features: true,
            }
        }
    }
}

fn build_type_feature_probes(
    workspace: &Path,
    report_crate_name: &str,
    inventory: &Inventory,
    activated_features: &[String],
    candidate_unlock_features: &[String],
    uses_default_features: bool,
) -> HashMap<String, TypeFeatureProbe> {
    if candidate_unlock_features.is_empty() {
        return HashMap::new();
    }

    let mut probe_features: BTreeSet<String> = activated_features
        .iter()
        .filter(|feature| feature.as_str() != "default")
        .cloned()
        .collect();
    probe_features.extend(candidate_unlock_features.iter().cloned());
    let probe_owned: Vec<String> = probe_features.into_iter().collect();
    let probe_refs: Vec<&str> = probe_owned.iter().map(String::as_str).collect();

    let probed_map = match collect_member_dep_inventory_with_json_path(
        workspace,
        "elicitation",
        report_crate_name,
        &probe_refs,
        uses_default_features,
    ) {
        Ok((_probe_inventory, probe_json)) => {
            match collect_trait_prereqs_for_inventory(&probe_json, inventory) {
                Ok(prereqs) => Some(prereqs),
                Err(error) => {
                    tracing::warn!(
                        source_crate = inventory.crate_name,
                        feature_crate = report_crate_name,
                        error = %error,
                        "could not collect probed trait prereqs for surfaced API types"
                    );
                    None
                }
            }
        }
        Err(error) => {
            tracing::warn!(
                source_crate = inventory.crate_name,
                feature_crate = report_crate_name,
                error = %error,
                "could not probe report-crate features for surfaced API types"
            );
            None
        }
    };

    let mut probes = HashMap::new();
    for item in inventory.type_items() {
        let type_path = item.path_str();
        let probed_prereqs = probed_map
            .as_ref()
            .and_then(|map| map.get(&type_path).cloned());

        probes.insert(
            type_path,
            TypeFeatureProbe {
                feature_crate: report_crate_name.to_string(),
                candidate_unlock_features: candidate_unlock_features.to_vec(),
                probed_prereqs,
            },
        );
    }

    probes
}

fn upsert_build_from_artifact(ctx: &mut PipelineContext, key: &CacheKey, artifact: &BuildArtifact) {
    ctx.manifest.upsert_build(BuildRecord {
        cache_key: key.stem(),
        crate_name: artifact.crate_name.clone(),
        build_kind: artifact.build_kind.clone(),
        reference_member: artifact.reference_member.clone(),
        features: artifact.features.clone(),
        uses_default_features: artifact.uses_default_features,
        rustdoc_json: artifact.rustdoc_json.clone(),
        inventory_path: ctx
            .manifest
            .find_build(key)
            .and_then(|record| record.inventory_path.clone())
            .filter(|path| ctx.cache.resolve_cache_path(path).is_file())
            .or_else(|| {
                let inventory_path = ctx.cache.inventory_artifact(key);
                inventory_path
                    .is_file()
                    .then(|| ctx.cache.inventory_relative_path(key))
            }),
        built_at: artifact.built_at.clone(),
        fingerprint: artifact.fingerprint.clone(),
    });
}

fn rehydrate_manifest_builds(ctx: &mut PipelineContext) -> ElicitDocResult<()> {
    let builds_dir = ctx.cache.builds_dir();
    if !builds_dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(&builds_dir)
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?
    {
        let entry = entry.map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let artifact: BuildArtifact = read_json(&path)?;
        let key = CacheKey::from_stem(&artifact.cache_key);
        if ctx.manifest.find_build(&key).is_none() {
            upsert_build_from_artifact(ctx, &key, &artifact);
        }
    }
    Ok(())
}
