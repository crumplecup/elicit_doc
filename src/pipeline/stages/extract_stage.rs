use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use tracing::instrument;

use super::context::{PipelineContext, StageOptions};
use crate::collect::{
    DepBuildConfig, TypeFeatureProbe, collect_elicit_complete_paths,
    collect_member_dep_build_config, collect_member_dep_inventory_with_json_path,
    collect_proof_harness, collect_trait_prereqs, collect_trait_prereqs_for_inventory,
};
use crate::error::ElicitDocResult;
use crate::impl_coverage::ProofHarness;
use crate::inventory::Inventory;
use crate::pipeline::ui::PipelineUi;
use crate::pipeline::{
    BuildArtifact, CacheKey, artifact_exists, resolve_rustdoc_json_path, write_json,
};

#[instrument]
pub(super) fn extract_member_traits(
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

#[instrument(skip(workspace))]
pub(super) fn load_proof_harness(workspace: &Path) -> ElicitDocResult<ProofHarness> {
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

#[instrument(skip(workspace))]
pub(super) fn resolve_dep_build_config(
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

#[instrument]
pub(super) fn build_type_feature_probes(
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
