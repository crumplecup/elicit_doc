//! Pipeline stages for framework std trait coverage (homecoming `Code`, etc.).

use std::collections::HashSet;

use tracing::instrument;

use super::build::{build_member, build_sysroot};
use super::context::{PipelineContext, StageOptions};
use super::inventory_stage::inventory_from_build;
use super::options::{crate_selected, full_run, should_write_impl_gaps};
use crate::collect::collect_trait_impl_paths;
use crate::error::{ElicitDocError, ElicitDocResult};
use crate::framework_std::{
    FrameworkTraitReport, build_framework_gaps, build_framework_trait_report, merge_std_inventories,
    write_framework_checklist_md, write_framework_coverage_csv, write_framework_gaps_csv,
    write_framework_summary_md,
};
use crate::pipeline::{
    BuildArtifact, CacheKey, CoverageProfile, artifact_exists, load_cached_inventory, read_json,
    resolve_rustdoc_json_path, write_json,
};
use crate::pipeline::ui::PipelineUi;
use crate::skip_list::load_skip_map;

const MERGED_STD_STEM: &str = "merged-std";

#[instrument]
pub(crate) fn is_framework_std_pipeline(ctx: &PipelineContext) -> bool {
    ctx.workspace_config.is_framework_std()
}

#[instrument(skip(ctx, options, ui))]
pub(crate) fn stage_build_framework(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let Some(impl_crate) = ctx.workspace_config.framework_impl_crate() else {
        return Ok(());
    };
    let sources: Vec<_> = ctx
        .workspace_config
        .framework_std_sources()
        .iter()
        .filter(|source| crate_selected(options, **source))
        .copied()
        .collect();
    let total = sources.len() + 1;
    let mut index = 0;

    index += 1;
    ui.begin_target("build", index, total, impl_crate);
    build_member(ctx, &CacheKey::member(impl_crate), impl_crate, &[], options, ui)?;

    for source in sources {
        index += 1;
        ui.begin_target("build", index, total, source);
        let key = CacheKey::impl_dep(source);
        build_sysroot(ctx, &key, source, options, ui)?;
    }
    Ok(())
}

#[instrument(skip(ctx, options, ui))]
pub(crate) fn stage_inventory_framework(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let Some(impl_crate) = ctx.workspace_config.framework_impl_crate() else {
        return Ok(());
    };

    if crate_selected(options, impl_crate) {
        inventory_from_build(ctx, &CacheKey::member(impl_crate), options, ui)?;
    }

    for source in ctx.workspace_config.framework_std_sources() {
        if !crate_selected(options, *source) {
            continue;
        }
        let key = CacheKey::impl_dep(*source);
        if ctx.manifest.find_build(&key).is_some() {
            inventory_from_build(ctx, &key, options, ui)?;
        }
    }
    Ok(())
}

#[instrument(skip(ctx, options, ui))]
pub(crate) fn stage_extract_framework(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let trait_name = ctx
        .workspace_config
        .framework_primary_trait()
        .ok_or_else(|| {
            ElicitDocError::invariant(
                "framework std extract requires a primary trait (homecoming Code); amenable registry coverage is phase 2",
            )
        })?;
    let Some(impl_crate) = ctx.workspace_config.framework_impl_crate() else {
        return Ok(());
    };

    let impl_key = CacheKey::member(impl_crate);
    let impl_build: BuildArtifact = read_json(&ctx.cache.build_artifact(&impl_key))?;
    let impl_rustdoc = resolve_rustdoc_json_path(&ctx.cache, &impl_key, &impl_build.rustdoc_json);
    let impls_path = framework_trait_impls_artifact(&ctx.cache);

    if !artifact_exists(&impls_path) || options.force {
        let impl_paths = collect_trait_impl_paths(&impl_rustdoc, trait_name)?;
        write_json(&impls_path, &impl_paths)?;
        ui.cached(format!("framework trait impls {}", impls_path.display()));
    }

    let merged_path = merged_std_inventory_artifact(&ctx.cache);
    if !artifact_exists(&merged_path) || options.force {
        let mut inventories = Vec::new();
        for source in ctx.workspace_config.framework_std_sources() {
            let key = CacheKey::impl_dep(*source);
            if ctx.manifest.find_build(&key).is_none() {
                continue;
            }
            inventories.push(load_cached_inventory(&ctx.cache.inventory_artifact(&key))?);
        }
        let merged = merge_std_inventories(&inventories);
        write_json(&merged_path, &merged)?;
        ui.cached(format!("merged std inventory {}", merged_path.display()));
    }

    Ok(())
}

#[instrument(skip(ctx, options, ui))]
pub(crate) fn stage_assess_framework(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let trait_name = ctx.workspace_config.framework_primary_trait().ok_or_else(|| {
        ElicitDocError::invariant(
            "framework std assess requires a primary trait (homecoming Code); amenable registry coverage is phase 2",
        )
    })?;
    let Some(impl_crate) = ctx.workspace_config.framework_impl_crate() else {
        return Ok(());
    };
    let Some(patch_set) = ctx.workspace_config.framework_patch_set() else {
        return Ok(());
    };

    let merged: crate::inventory::Inventory = read_json(&merged_std_inventory_artifact(&ctx.cache))?;
    let impl_paths: HashSet<String> = read_json(&framework_trait_impls_artifact(&ctx.cache))?;
    let patches_dir = ctx
        .output_dir
        .parent()
        .unwrap_or(&ctx.output_dir)
        .join("patches");
    let skip = load_skip_map(&patches_dir, patch_set);

    let report = build_framework_trait_report(
        &merged,
        trait_name,
        impl_crate,
        &impl_paths,
        &skip,
        options.include_nightly,
    );
    write_json(&framework_report_artifact(&ctx.cache), &report)?;
    ui.cached(format!(
        "framework trait coverage ({})",
        report.summary()
    ));

    if should_write_impl_gaps(options) {
        let gaps = build_framework_gaps(&report);
        write_json(&framework_gaps_artifact(&ctx.cache), &gaps)?;
    }

    Ok(())
}

#[instrument(skip(ctx, options, ui))]
pub(crate) fn stage_report_framework(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    let report_path = framework_report_artifact(&ctx.cache);
    if !artifact_exists(&report_path) {
        return Ok(());
    }
    let mut report: FrameworkTraitReport = read_json(&report_path)?;
    if report.include_nightly != options.include_nightly {
        stage_assess_framework(ctx, options, ui)?;
        report = read_json(&report_path)?;
    }
    let patch_set = ctx
        .workspace_config
        .framework_patch_set()
        .unwrap_or("std");
    let patches_dir = ctx
        .output_dir
        .parent()
        .unwrap_or(&ctx.output_dir)
        .join("patches");
    let skip = load_skip_map(&patches_dir, patch_set);

    let csv_path = ctx.output_dir.join("std.csv");
    write_framework_coverage_csv(&report, &csv_path)?;
    ui.wrote(&csv_path, Some(&report.summary()));

    let checklist_path = ctx.output_dir.join("std.checklist.md");
    write_framework_checklist_md(&report, &skip, &checklist_path)?;
    ui.wrote(&checklist_path, None);

    if should_write_impl_gaps(options) && artifact_exists(&framework_gaps_artifact(&ctx.cache)) {
        let gaps: Vec<crate::framework_std::FrameworkGapEntry> =
            read_json(&framework_gaps_artifact(&ctx.cache))?;
        let gaps_path = ctx.output_dir.join("gaps-impl.csv");
        write_framework_gaps_csv(&gaps, &gaps_path)?;
        ui.wrote(&gaps_path, None);
    }

    if full_run(options) {
        let summary_path = ctx.output_dir.join("summary.md");
        write_framework_summary_md(&report, &summary_path)?;
        ui.wrote(&summary_path, None);
    }

    Ok(())
}

#[instrument(skip(ctx, options))]
pub(crate) fn run_framework_std_pipeline(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    if ctx.workspace_config.coverage_profile() == CoverageProfile::AmenableStd {
        return Err(ElicitDocError::invariant(
            "amenable Provenance/Witness std coverage (registry + dump-registry) is phase 2; \
             homecoming Code coverage is available now",
        ));
    }

    ui.begin_stage("Framework std pipeline");
    ui.begin_stage("Build");
    stage_build_framework(ctx, options, ui)?;
    ui.begin_stage("Inventory");
    stage_inventory_framework(ctx, options, ui)?;
    ctx.persist_manifest()?;
    ui.begin_stage("Extract");
    stage_extract_framework(ctx, options, ui)?;
    ui.begin_stage("Assess");
    stage_assess_framework(ctx, options, ui)?;
    ui.begin_stage("Report");
    stage_report_framework(ctx, options, ui)?;
    Ok(())
}

fn merged_std_inventory_artifact(cache: &crate::pipeline::CacheLayout) -> std::path::PathBuf {
    cache
        .inventories_dir()
        .join(format!("{MERGED_STD_STEM}.inventory.json"))
}

fn framework_trait_impls_artifact(cache: &crate::pipeline::CacheLayout) -> std::path::PathBuf {
    cache.extracts_dir().join("framework-trait-impls.json")
}

fn framework_report_artifact(cache: &crate::pipeline::CacheLayout) -> std::path::PathBuf {
    cache.assessed_dir().join("framework-std.report.json")
}

fn framework_gaps_artifact(cache: &crate::pipeline::CacheLayout) -> std::path::PathBuf {
    cache.assessed_dir().join("framework-std.gaps.json")
}
