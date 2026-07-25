use std::collections::HashMap;
use tracing::instrument;

use super::context::{PipelineContext, StageOptions};
use super::options::{shadow_pair_selected, should_write_shadow_gaps};
use crate::collect::{collect_trait_impl_map, collect_type_methods};
use crate::error::ElicitDocResult;
use crate::gaps::{ShadowGapEntry, build_shadow_gaps};
use crate::pipeline::{
    BuildArtifact, CacheKey, artifact_exists, load_cached_inventory, read_json,
    resolve_rustdoc_json_path, write_json,
};
use crate::report::{write_shadow_checklist_md, write_shadow_csv, write_shadow_gaps_csv};
use crate::shadow::{ShadowReport, build_shadow_report};
use crate::skip_list::{load_method_skip_map, load_skip_map};
use crate::summary::ShadowSkippedPair;

use crate::pipeline::ui::PipelineUi;

use super::build::{build_member, build_member_dep};
use super::extract_stage::{extract_member_traits, resolve_dep_build_config};
use super::inventory_stage::inventory_from_build;

#[instrument]
pub(crate) fn stage_build_shadow(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let shadow_targets: Vec<_> = ctx
        .workspace_config
        .active_tracked_targets()
        .into_iter()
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

#[instrument]
pub(crate) fn stage_inventory_shadow(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    for target in ctx.workspace_config.active_tracked_targets() {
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

#[instrument]
pub(crate) fn stage_extract_shadow(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    for target in ctx.workspace_config.active_tracked_targets() {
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

#[instrument]
pub(crate) fn stage_assess_shadow(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let mut all_shadow: Vec<(String, String, ShadowReport)> = Vec::new();
    let mut skipped: Vec<ShadowSkippedPair> = Vec::new();

    for target in ctx.workspace_config.active_tracked_targets() {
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

#[instrument]
pub(crate) fn stage_report_shadow(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    for target in ctx.workspace_config.active_tracked_targets() {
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
