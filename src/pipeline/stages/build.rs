use super::context::{PipelineContext, StageOptions};
use crate::collect::{
    DepBuildConfig, collect_inventory_with_json_path, collect_member_dep_inventory_with_json_path,
    collect_sysroot_inventory_with_json_path,
};
use tracing::instrument;
use crate::error::ElicitDocResult;
use crate::pipeline::manifest::RunManifest;
use crate::pipeline::ui::PipelineUi;
use crate::pipeline::{
    BuildArtifact, BuildKind, BuildRecord, CacheKey, CacheStatus, fingerprint_rustdoc_json,
    persist_rustdoc_to_cache, read_json, resolve_dep_build_inputs, resolve_member_build_inputs,
    resolve_rustdoc_json_path, short_hash, validate_build_cache, write_json,
};

#[instrument(skip(ctx, key, options, ui))]
pub(super) fn build_member(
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

#[instrument(skip(ctx, key, options, ui))]
pub(super) fn build_member_dep(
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

#[instrument(skip(ctx, key, options, ui))]
pub(super) fn build_sysroot(
    ctx: &mut PipelineContext,
    key: &CacheKey,
    crate_name: &str,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let artifact_path = ctx.cache.build_artifact(key);
    let inputs = crate::pipeline::resolve_sysroot_build_inputs(&key.stem(), crate_name)?;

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

    let spinner = ui.spinner(format!("building docs: {crate_name} (sysroot)…"));
    let (_inventory, json_path) =
        collect_sysroot_inventory_with_json_path(&ctx.workspace, crate_name)?;
    spinner.finish_with_message(format!("✓ {crate_name} docs built"));

    let cached_rustdoc = persist_rustdoc_to_cache(&ctx.cache, key, &json_path)?;
    let fingerprint = fingerprint_rustdoc_json(&inputs, &cached_rustdoc)?;
    let rustdoc_record = ctx.cache.rustdoc_relative_path(key);
    let built_at = RunManifest::new(ctx.workspace.clone()).generated_at;
    let build_kind = BuildKind::SysrootLibrary;
    let artifact = BuildArtifact {
        cache_key: key.stem(),
        crate_name: crate_name.to_string(),
        build_kind: build_kind.clone(),
        reference_member: None,
        features: Vec::new(),
        uses_default_features: true,
        rustdoc_json: rustdoc_record.clone(),
        built_at: built_at.clone(),
        fingerprint: Some(fingerprint.clone()),
    };
    write_json(&artifact_path, &artifact)?;
    ctx.manifest.upsert_build(BuildRecord {
        cache_key: key.stem(),
        crate_name: crate_name.to_string(),
        build_kind,
        reference_member: None,
        features: Vec::new(),
        uses_default_features: true,
        rustdoc_json: rustdoc_record,
        inventory_path: None,
        built_at,
        fingerprint: Some(fingerprint),
    });
    ui.cached(format!("build {}", artifact_path.display()));
    Ok(())
}

#[instrument(skip(ctx, key, artifact))]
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

#[instrument(skip(ctx))]
pub(crate) fn rehydrate_manifest_builds(ctx: &mut PipelineContext) -> ElicitDocResult<()> {
    let builds_dir = ctx.cache.builds_dir();
    if !builds_dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(&builds_dir)? {
        let entry = entry?;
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
