use std::collections::{BTreeSet, HashMap};

use tracing::instrument;

use super::context::{PipelineContext, StageOptions};
use super::options::{crate_selected, full_run, should_write_impl_gaps};
use crate::collect::{
    TypeFeatureProbe, collect_dep_serde_features, collect_trait_prereqs_for_inventory,
    collect_trenchcoat_pairs,
};
use crate::error::ElicitDocResult;
use crate::gaps::{ImplGapEntry, build_impl_gaps};
use crate::impl_coverage::{ImplCoverageReport, ProofHarness, build_impl_coverage_report};
use crate::pipeline::{
    BuildArtifact, CacheKey, TRACKED_TARGETS, artifact_exists, load_cached_inventory, read_json,
    resolve_rustdoc_json_path, write_json,
};
use crate::report::{
    wrapper_aware_covered_count, write_impl_checklist_md, write_impl_coverage_csv,
    write_impl_gaps_csv, write_trenchcoats_csv,
};
use crate::skip_list::load_skip_map;
use crate::trenchcoat::{
    TrenchcoatEntry, WrapperCoverageMap, build_trenchcoat_report, build_wrapper_coverage_map,
};

use crate::pipeline::ui::PipelineUi;

use super::build::{build_member, build_member_dep};
use super::extract_stage::{
    build_type_feature_probes, extract_member_traits, load_proof_harness, resolve_dep_build_config,
};
use super::inventory_stage::inventory_from_build;

#[instrument]
pub(crate) fn stage_build_impl(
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

#[instrument]
pub(crate) fn stage_inventory_impl(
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

#[instrument]
pub(crate) fn stage_extract_impl(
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

    // Invalidate elicitation extract artifacts (prereqs, complete, trenchcoats,
    // wrapper-coverage) when the elicitation rustdoc JSON has been rebuilt.
    let current_rustdoc_sha = elicitation_build
        .fingerprint
        .as_ref()
        .map(|f| f.rustdoc_sha256.as_str())
        .unwrap_or("");
    let fp_path = ctx.cache.extract_fingerprint_artifact();
    let stored_sha = std::fs::read_to_string(&fp_path).unwrap_or_default();
    let extracts_stale = stored_sha.trim() != current_rustdoc_sha;
    if extracts_stale && !current_rustdoc_sha.is_empty() {
        tracing::info!(
            stored_sha = %stored_sha.trim(),
            current_sha = %current_rustdoc_sha,
            "elicitation rustdoc changed — invalidating extract artifacts"
        );
        for path in [
            ctx.cache.trenchcoats_artifact(),
            ctx.cache.wrapper_coverage_artifact(),
            ctx.cache.complete_artifact(&elicitation_key),
            ctx.cache.prereqs_artifact(&elicitation_key),
        ] {
            if path.exists() {
                std::fs::remove_file(&path)?;
                tracing::debug!(path = %path.display(), "removed stale extract artifact");
            }
        }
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

    // Persist the fingerprint so subsequent runs know the extracts are current.
    if !current_rustdoc_sha.is_empty() && (extracts_stale || !fp_path.exists()) {
        std::fs::write(&fp_path, current_rustdoc_sha)?;
        tracing::debug!(sha = %current_rustdoc_sha, "wrote extract fingerprint");
    }

    Ok(())
}

#[instrument]
pub(crate) fn stage_assess_impl(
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

#[instrument]
pub(crate) fn stage_report_impl(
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
