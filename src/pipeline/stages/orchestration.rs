use super::context::{PipelineContext, StageOptions};
use super::options::full_run;
use crate::error::ElicitDocResult;
use tracing::instrument;

use crate::pipeline::ui::PipelineUi;

use super::assessment::{
    ImplPipelineResult, ShadowPipelineResult, load_impl_assessment, load_shadow_assessment,
};
use super::build::rehydrate_manifest_builds;
use super::context::ReportKind;
use super::framework_stages::{
    is_framework_std_pipeline, run_framework_std_pipeline, stage_assess_framework,
    stage_build_framework, stage_extract_framework, stage_inventory_framework,
    stage_report_framework,
};
use super::impl_stages::{
    stage_assess_impl, stage_build_impl, stage_extract_impl, stage_inventory_impl,
    stage_report_impl,
};
use super::inventory_stage::finalize_cache_digests;
use super::shadow_stages::{
    stage_assess_shadow, stage_build_shadow, stage_extract_shadow, stage_inventory_shadow,
    stage_report_shadow,
};
use super::summarize::{SummarizeInputs, stage_summarize};

#[instrument(skip(ctx, options, ui))]
pub fn run_all(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    if is_framework_std_pipeline(ctx) {
        return run_framework_std_pipeline(ctx, options, ui);
    }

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

#[instrument(skip(ctx, options, ui))]
pub fn stage_build(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    rehydrate_manifest_builds(ctx)?;
    if is_framework_std_pipeline(ctx) {
        stage_build_framework(ctx, options, ui)?;
        ctx.persist_manifest()?;
        return Ok(());
    }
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

#[instrument(skip(ctx, options, ui))]
pub fn stage_inventory(
    ctx: &mut PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    if is_framework_std_pipeline(ctx) {
        stage_inventory_framework(ctx, options, ui)?;
        ctx.persist_manifest()?;
        return Ok(());
    }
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

#[instrument(skip(ctx, options, ui))]
pub fn stage_extract(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    if is_framework_std_pipeline(ctx) {
        return stage_extract_framework(ctx, options, ui);
    }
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

#[instrument(skip(ctx, options, ui))]
pub fn stage_assess(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    if is_framework_std_pipeline(ctx) {
        return stage_assess_framework(ctx, options, ui);
    }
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

#[instrument(skip(ctx, options, ui))]
pub fn stage_report(
    ctx: &PipelineContext,
    options: &StageOptions,
    ui: &PipelineUi,
) -> ElicitDocResult<()> {
    if is_framework_std_pipeline(ctx) {
        return stage_report_framework(ctx, options, ui);
    }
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

#[instrument(skip(ctx, options, ui))]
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

#[instrument(skip(ctx, options, ui))]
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
