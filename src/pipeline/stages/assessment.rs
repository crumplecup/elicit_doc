use super::context::{PipelineContext, StageOptions};
use super::options::{
    crate_selected, shadow_pair_selected, should_write_impl_gaps, should_write_shadow_gaps,
};
use tracing::instrument;
use crate::error::ElicitDocResult;
use crate::gaps::{ImplGapEntry, ShadowGapEntry};
use crate::impl_coverage::ImplCoverageReport;
use crate::pipeline::{artifact_exists, read_json};
use crate::shadow::ShadowReport;
use crate::summary::ShadowSkippedPair;
use crate::trenchcoat::WrapperCoverageMap;

pub type ImplPipelineResult = (
    Vec<(String, ImplCoverageReport)>,
    Vec<ImplGapEntry>,
    WrapperCoverageMap,
);

pub type ShadowPipelineResult = (
    Vec<(String, String, ShadowReport)>,
    Vec<ShadowGapEntry>,
    Vec<ShadowSkippedPair>,
);

#[instrument]
pub(crate) fn load_impl_assessment(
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
    if let Some(hub) = ctx.workspace_config.hub_crate() {
        if crate_selected(options, hub) {
            let path = ctx.cache.impl_report_artifact(hub);
            if artifact_exists(&path) {
                reports.push((hub.to_string(), read_json(&path)?));
            }
        }
    }
    for target in ctx.workspace_config.active_impl_targets() {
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

#[instrument]
pub(crate) fn load_shadow_assessment(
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
    for target in ctx.workspace_config.active_tracked_targets() {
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
