use super::assessment::{load_impl_assessment, load_shadow_assessment};
use super::context::{PipelineContext, StageOptions};
use crate::error::ElicitDocResult;
use crate::gaps::{ImplGapEntry, ShadowGapEntry};
use crate::impl_coverage::ImplCoverageReport;
use crate::pipeline::ui::PipelineUi;
use crate::shadow::ShadowReport;
use crate::summary::{ShadowSkippedPair, write_summary_md};
use crate::trenchcoat::WrapperCoverageMap;
use tracing::instrument;

#[derive(Debug)]
pub struct SummarizeInputs<'a> {
    pub impl_reports: &'a [(String, ImplCoverageReport)],
    pub impl_gaps: &'a [ImplGapEntry],
    pub wrapper_coverage: Option<&'a WrapperCoverageMap>,
    pub shadow_reports: &'a [(String, String, ShadowReport)],
    pub shadow_gaps: &'a [ShadowGapEntry],
    pub skipped_shadow_pairs: &'a [ShadowSkippedPair],
}

#[instrument(skip(ctx, options, ui))]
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

#[instrument(skip(ctx, inputs, ui))]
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
