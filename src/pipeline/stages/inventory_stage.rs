use super::context::{PipelineContext, StageOptions};
use crate::error::ElicitDocResult;
use crate::pipeline::manifest::BuildKind;
use crate::pipeline::ui::PipelineUi;
use crate::pipeline::{
    BuildArtifact, CacheKey, CacheStatus, InventoryCache, fingerprint_rustdoc_json,
    load_cached_inventory, read_inventory_cache, read_json, resolve_build_inputs,
    resolve_rustdoc_json_path, short_hash, validate_inventory_cache, write_inventory_cache,
};
use tracing::instrument;

#[instrument]
pub(super) fn inventory_from_build(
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

    let prefix_match = matches!(
        build.build_kind,
        BuildKind::MemberDependency | BuildKind::SysrootLibrary
    );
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

#[instrument]
pub(super) fn ensure_inventory_digest(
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

#[instrument(skip(ctx, options, ui))]
pub(crate) fn finalize_cache_digests(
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
