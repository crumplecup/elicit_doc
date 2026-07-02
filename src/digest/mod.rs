//! Human-readable digests for intermediate pipeline artifacts.

mod inventory_digest;
mod shadow_compare;
mod shadow_core_support;
mod stats;
mod trenchcoat_overlay;

use std::fs;
use std::path::{Path, PathBuf};

use tracing::instrument;

use crate::collect::TraitPrereqs;
use crate::digest::inventory_digest::render_inventory_digest_markdown;
use crate::digest::shadow_compare::{
    build_shadow_mirror_compare, render_shadow_mirror_compare_markdown,
};
use crate::digest::shadow_core_support::{
    build_shadow_core_support_digest, render_shadow_core_support_markdown,
    render_shadow_target_roster_markdown,
};
use crate::digest::stats::{inventory_surface_stats, paradigm_for_cache_key};
use crate::digest::trenchcoat_overlay::{
    build_trenchcoat_overlay_digest, render_trenchcoat_overlay_markdown,
};
use crate::error::ElicitDocResult;
use crate::inventory::Inventory;
use crate::pipeline::{
    BuildArtifact, CacheKey, CacheLayout, RunManifest, SnapshotLayout, TRACKED_TARGETS,
    artifact_exists, list_elicit_workspace_members, load_cached_inventory, read_json,
    write_fingerprint_snapshot, write_json,
};
use crate::trenchcoat::WrapperCoverageMap;

pub use shadow_compare::ShadowMirrorCompare;
pub use shadow_core_support::{
    ShadowCoreSupportDigest, ShadowCoreSupportPairInput, ShadowCoreSupportPairOwned,
    ShadowCoreSupportStatus, ShadowCoreSupportSummary, ShadowTargetRosterDigest,
    TrackedTargetRosterDigest,
};
pub use stats::InventorySurfaceStats;
pub use trenchcoat_overlay::TrenchcoatOverlayDigest;

#[instrument(skip(cache, snapshots, inventory, build))]
pub fn write_inventory_digest(
    cache: &CacheLayout,
    snapshots: &SnapshotLayout,
    cache_key: &CacheKey,
    build: &BuildArtifact,
    inventory: &Inventory,
) -> ElicitDocResult<InventorySurfaceStats> {
    let stem = cache_key.stem();
    let paradigm = paradigm_for_cache_key(&stem);
    let mut stats = inventory_surface_stats(inventory, &stem, paradigm);
    stats.doc_fingerprint = build.fingerprint.clone();

    write_json(&cache.inventory_digest_json(&stem), &stats)?;
    snapshots
        .ensure_dirs()
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
    let markdown = render_inventory_digest_markdown(&stats);
    fs::write(snapshots.inventory_digest_md(&stem), markdown)
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;

    let _ = build;
    Ok(stats)
}

#[instrument(skip(cache, snapshots, target, shadow))]
pub fn write_shadow_mirror_compare_digest(
    cache: &CacheLayout,
    snapshots: &SnapshotLayout,
    target: &str,
    shadow: &str,
    target_inventory: &Inventory,
    shadow_inventory: &Inventory,
) -> ElicitDocResult<ShadowMirrorCompare> {
    let target_key = CacheKey::shadow_dep(shadow, target);
    let shadow_key = CacheKey::member(shadow);
    let compare = build_shadow_mirror_compare(
        target_inventory,
        &target_key.stem(),
        shadow_inventory,
        &shadow_key.stem(),
    );

    write_json(&cache.shadow_compare_json(target), &compare)?;
    snapshots
        .ensure_dirs()
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
    let markdown = render_shadow_mirror_compare_markdown(&compare);
    fs::write(snapshots.shadow_compare_md(target), markdown)
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;

    Ok(compare)
}

#[instrument(skip(cache, snapshots, inventory, prereqs, wrapper_coverage))]
pub fn write_trenchcoat_overlay_digest(
    cache: &CacheLayout,
    snapshots: &SnapshotLayout,
    report_crate: &str,
    inventory: &Inventory,
    prereqs: &std::collections::HashMap<String, TraitPrereqs>,
    wrapper_coverage: &WrapperCoverageMap,
) -> ElicitDocResult<TrenchcoatOverlayDigest> {
    let digest =
        build_trenchcoat_overlay_digest(report_crate, inventory, prereqs, wrapper_coverage);
    write_json(&cache.trenchcoat_overlay_json(report_crate), &digest)?;
    snapshots
        .ensure_dirs()
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
    let markdown = render_trenchcoat_overlay_markdown(&digest);
    fs::write(snapshots.trenchcoat_overlay_md(report_crate), markdown)
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
    Ok(digest)
}

fn resolved_inventory_path(cache: &CacheLayout, record: &crate::pipeline::BuildRecord) -> PathBuf {
    record
        .inventory_path
        .as_ref()
        .map(|path| cache.resolve_cache_path(path))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| cache.inventory_artifact(&CacheKey::from_stem(&record.cache_key)))
}

/// Regenerate digests for all inventories present in cache.
pub fn refresh_inventory_digests(
    cache: &CacheLayout,
    snapshots: &SnapshotLayout,
    manifest: &RunManifest,
) -> ElicitDocResult<Vec<InventorySurfaceStats>> {
    let mut stats = Vec::new();
    for record in &manifest.builds {
        let key = CacheKey::from_stem(&record.cache_key);
        let inventory_path = resolved_inventory_path(cache, record);
        if !inventory_path.is_file() {
            continue;
        }
        let inventory = load_cached_inventory(&inventory_path)?;
        let build: BuildArtifact = read_json(&cache.build_artifact(&key))?;
        stats.push(write_inventory_digest(
            cache, snapshots, &key, &build, &inventory,
        )?);
    }
    Ok(stats)
}

pub fn refresh_shadow_compare_digests(
    cache: &CacheLayout,
    snapshots: &SnapshotLayout,
    manifest: &RunManifest,
) -> ElicitDocResult<Vec<ShadowMirrorCompare>> {
    let mut compares = Vec::new();
    for target in TRACKED_TARGETS {
        let target_key = CacheKey::shadow_dep(target.shadow, target.upstream);
        let shadow_key = CacheKey::member(target.shadow);
        if manifest.find_build(&target_key).is_none() || manifest.find_build(&shadow_key).is_none()
        {
            continue;
        }
        let target_inventory = load_cached_inventory(&cache.inventory_artifact(&target_key))?;
        let shadow_inventory = load_cached_inventory(&cache.inventory_artifact(&shadow_key))?;
        compares.push(write_shadow_mirror_compare_digest(
            cache,
            snapshots,
            target.upstream,
            target.shadow,
            &target_inventory,
            &shadow_inventory,
        )?);
    }
    Ok(compares)
}

#[instrument(skip(cache, snapshots, manifest, wrapper_coverage))]
pub fn refresh_shadow_core_support_digests(
    workspace: &Path,
    cache: &CacheLayout,
    snapshots: &SnapshotLayout,
    manifest: &RunManifest,
    wrapper_coverage: &WrapperCoverageMap,
) -> ElicitDocResult<ShadowCoreSupportDigest> {
    let workspace_members = list_elicit_workspace_members(workspace)?;

    let mut pair_inputs: Vec<ShadowCoreSupportPairOwned> = Vec::new();

    for target in TRACKED_TARGETS {
        let impl_key = CacheKey::impl_dep(target.upstream);
        let shadow_target_key = CacheKey::shadow_dep(target.shadow, target.upstream);

        let mut target_inventory = None;
        if target.elicitation_impl && manifest.find_build(&impl_key).is_some() {
            let path = cache.inventory_artifact(&impl_key);
            if path.is_file() {
                target_inventory = Some(load_cached_inventory(&path)?);
            }
        }
        if target_inventory.is_none() && manifest.find_build(&shadow_target_key).is_some() {
            let path = cache.inventory_artifact(&shadow_target_key);
            if path.is_file() {
                target_inventory = Some(load_cached_inventory(&path)?);
            }
        }

        let impl_report = if target.elicitation_impl && manifest.find_build(&impl_key).is_some() {
            let report_path = cache.impl_report_artifact(target.upstream);
            if report_path.is_file() {
                Some(read_json(&report_path)?)
            } else {
                None
            }
        } else {
            None
        };

        pair_inputs.push((
            target.upstream.to_string(),
            target.shadow.to_string(),
            target.elicitation_impl,
            target_inventory,
            impl_report,
        ));
    }

    let pair_refs: Vec<ShadowCoreSupportPairInput<'_>> = pair_inputs
        .iter()
        .map(|(target, shadow, elicitation_impl, inv, report)| {
            (
                target.as_str(),
                shadow.as_str(),
                *elicitation_impl,
                inv.as_ref(),
                report.as_ref(),
            )
        })
        .collect();

    let digest = build_shadow_core_support_digest(&workspace_members, &pair_refs, wrapper_coverage);

    write_json(&cache.shadow_core_support_json(), &digest)?;
    snapshots
        .ensure_dirs()
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;

    let combined_md = render_shadow_core_support_markdown(&digest);
    fs::write(snapshots.shadow_core_support_md(), combined_md)
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;

    let roster_md = render_shadow_target_roster_markdown(&digest.roster);
    fs::write(snapshots.shadow_target_roster_md(), roster_md)
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;

    for summary in &digest.summaries {
        let md = render_single_shadow_core_support_md(summary);
        fs::write(
            snapshots.shadow_core_support_target_md(&summary.target_crate),
            md,
        )
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
    }

    Ok(digest)
}

fn render_single_shadow_core_support_md(summary: &ShadowCoreSupportSummary) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Core support for `{}` (via `{}`)\n\n",
        summary.target_crate, summary.shadow_crate
    ));
    out.push_str(&format!("- Status: **{}**\n", summary.status));
    out.push_str(&format!(
        "- Core impl configured: {}\n",
        if summary.elicitation_impl {
            "yes"
        } else {
            "no"
        }
    ));
    out.push_str(&format!("- Target types: {}\n", summary.target_types));
    if summary.impl_report_available {
        out.push_str(&format!(
            "- OurTraitsDone: {} (missing: {})\n",
            summary.our_traits_done, summary.missing_our_traits
        ));
        out.push_str(&format!(
            "- Direct ElicitComplete: {}\n",
            summary.direct_elicit_complete
        ));
    }
    out.push_str(&format!(
        "- Wrapper-covered (trenchcoat): {}\n",
        summary.wrapper_covered_types
    ));
    out.push_str(&format!("- Coverage: {:.1}%\n", summary.coverage_pct));
    if summary.status == ShadowCoreSupportStatus::CorePending {
        out.push_str(
            "\n_Impl coverage report missing — re-run impl build/assess for this target._\n",
        );
    } else if summary.status == ShadowCoreSupportStatus::ShadowOnly {
        out.push_str(
            "\n_Shadow-only target — set `elicitation_impl: true` in `TRACKED_TARGETS` and wire the dep in elicitation for full core metrics._\n",
        );
    }
    out
}

pub fn refresh_trenchcoat_overlay_digests(
    cache: &CacheLayout,
    snapshots: &SnapshotLayout,
    wrapper_coverage: &WrapperCoverageMap,
) -> ElicitDocResult<Vec<TrenchcoatOverlayDigest>> {
    let mut digests = Vec::new();
    for target in TRACKED_TARGETS {
        if !target.elicitation_impl {
            continue;
        }
        let key = CacheKey::impl_dep(target.upstream);
        let inventory_path = cache.inventory_artifact(&key);
        let prereqs_path = cache.prereqs_artifact(&key);
        if !inventory_path.is_file() || !prereqs_path.is_file() {
            continue;
        }
        let inventory = load_cached_inventory(&inventory_path)?;
        let prereqs: std::collections::HashMap<String, TraitPrereqs> = read_json(&prereqs_path)?;
        digests.push(write_trenchcoat_overlay_digest(
            cache,
            snapshots,
            target.upstream,
            &inventory,
            &prereqs,
            wrapper_coverage,
        )?);
    }
    Ok(digests)
}

/// Regenerate VCS snapshots and refresh local digest JSON.
#[instrument(skip(ctx))]
pub fn finalize_cache_digests(
    ctx: &crate::pipeline::PipelineContext,
    options: &crate::pipeline::StageOptions,
    include_trenchcoat_overlays: bool,
) -> ElicitDocResult<()> {
    let run_shadows = matches!(
        options.kind,
        None | Some(crate::pipeline::ReportKind::Shadows)
    );
    let inventory_stats = refresh_inventory_digests(&ctx.cache, &ctx.snapshots, &ctx.manifest)?;
    let shadow_compares = if run_shadows {
        refresh_shadow_compare_digests(&ctx.cache, &ctx.snapshots, &ctx.manifest)?
    } else {
        Vec::new()
    };
    let shadow_core_support =
        if run_shadows && artifact_exists(&ctx.cache.wrapper_coverage_artifact()) {
            let wrapper_coverage: WrapperCoverageMap =
                read_json(&ctx.cache.wrapper_coverage_artifact())?;
            Some(refresh_shadow_core_support_digests(
                &ctx.workspace,
                &ctx.cache,
                &ctx.snapshots,
                &ctx.manifest,
                &wrapper_coverage,
            )?)
        } else {
            None
        };
    let trenchcoat_overlays =
        if include_trenchcoat_overlays && artifact_exists(&ctx.cache.wrapper_coverage_artifact()) {
            let wrapper_coverage: WrapperCoverageMap =
                read_json(&ctx.cache.wrapper_coverage_artifact())?;
            refresh_trenchcoat_overlay_digests(&ctx.cache, &ctx.snapshots, &wrapper_coverage)?
        } else {
            Vec::new()
        };
    write_snapshot_index(
        &ctx.snapshots,
        &inventory_stats,
        &shadow_compares,
        shadow_core_support.as_ref(),
        &trenchcoat_overlays,
    )?;
    write_fingerprint_snapshot(&ctx.workspace, &ctx.snapshots, &ctx.cache, &ctx.manifest)
}

/// Load cached shadow-core-support digest, or build it when prerequisites exist.
#[instrument(skip(ctx))]
pub fn load_or_build_shadow_core_support_digest(
    ctx: &crate::pipeline::PipelineContext,
) -> ElicitDocResult<Option<ShadowCoreSupportDigest>> {
    let json_path = ctx.cache.shadow_core_support_json();
    if json_path.is_file() {
        return Ok(Some(read_json(&json_path)?));
    }

    if !artifact_exists(&ctx.cache.wrapper_coverage_artifact()) {
        return Ok(None);
    }

    let wrapper_coverage: WrapperCoverageMap = read_json(&ctx.cache.wrapper_coverage_artifact())?;
    Ok(Some(refresh_shadow_core_support_digests(
        &ctx.workspace,
        &ctx.cache,
        &ctx.snapshots,
        &ctx.manifest,
        &wrapper_coverage,
    )?))
}

pub fn write_snapshot_index(
    snapshots: &SnapshotLayout,
    inventory_stats: &[InventorySurfaceStats],
    shadow_compares: &[ShadowMirrorCompare],
    shadow_core_support: Option<&ShadowCoreSupportDigest>,
    trenchcoat_overlays: &[TrenchcoatOverlayDigest],
) -> ElicitDocResult<()> {
    snapshots
        .ensure_dirs()
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;

    let mut out = String::from("# Pipeline snapshot index\n\n");
    out.push_str("_Human-readable digests and links to committed fingerprint baselines._\n\n");
    out.push_str("Bulk artifacts (rustdoc JSON, inventories, extracts) live in ");
    out.push_str("`verif/cache/` and are local-only.\n\n");

    out.push_str("## Inventories\n\n");
    out.push_str("| Cache key | Crate | Types | Assessable | Digest |\n");
    out.push_str("|-----------|-------|------:|-----------:|--------|\n");
    for stats in inventory_stats {
        let md = snapshots.inventory_digest_md(&stats.cache_key);
        out.push_str(&format!(
            "| `{}` | {} | {} | {} | [view]({}) |\n",
            stats.cache_key,
            stats.crate_name,
            stats.kinds.types_total(),
            stats.kinds.assessable_total(),
            path_for_index(snapshots.root(), &md)
        ));
    }

    out.push_str("\n## Shadow mirror compares\n\n");
    out.push_str("| Upstream | Shadow | Matched | Not mirrored | Potential | Digest |\n");
    out.push_str("|----------|--------|--------:|-------------:|----------:|--------|\n");
    for compare in shadow_compares {
        let potential = if compare.target.kinds.assessable_total() == 0 {
            0.0
        } else {
            100.0 * compare.matched_mirror_slots as f32
                / compare.target.kinds.assessable_total() as f32
        };
        let md = snapshots.shadow_compare_md(&compare.target_crate);
        out.push_str(&format!(
            "| {} | {} | {} | {} | {:.1}% | [view]({}) |\n",
            compare.target_crate,
            compare.shadow_crate,
            compare.matched_mirror_slots,
            compare.upstream_not_mirrored,
            potential,
            path_for_index(snapshots.root(), &md)
        ));
    }

    if let Some(core_support) = shadow_core_support {
        out.push_str("\n## Shadow core support (upstream types in elicitation core)\n\n");
        out.push_str("| Upstream | Shadow | Types | Status | Coverage | Digest |\n");
        out.push_str("|----------|--------|------:|--------|----------:|--------|\n");
        for summary in &core_support.summaries {
            let md = snapshots.shadow_core_support_target_md(&summary.target_crate);
            out.push_str(&format!(
                "| {} | {} | {} | {} | {:.1}% | [view]({}) |\n",
                summary.target_crate,
                summary.shadow_crate,
                summary.target_types,
                summary.status,
                summary.coverage_pct,
                path_for_index(snapshots.root(), &md)
            ));
        }
        let roster_md = snapshots.shadow_target_roster_md();
        let combined_md = snapshots.shadow_core_support_md();
        out.push_str(&format!(
            "\nRoster gaps: [view]({}) · Combined report: [view]({})\n",
            path_for_index(snapshots.root(), &roster_md),
            path_for_index(snapshots.root(), &combined_md)
        ));
    }

    out.push_str("\n## Trenchcoat overlays\n\n");
    out.push_str("| Crate | Orphan-blocked | Unwrapped | Complete trenchcoats | Digest |\n");
    out.push_str("|-------|---------------:|----------:|-------------------:|--------|\n");
    for overlay in trenchcoat_overlays {
        let md = snapshots.trenchcoat_overlay_md(&overlay.report_crate);
        out.push_str(&format!(
            "| {} | {} | {} | {} | [view]({}) |\n",
            overlay.report_crate,
            overlay.orphan_blocked_types,
            overlay.unwrapped_orphan_blocked,
            overlay.with_complete_trenchcoat,
            path_for_index(snapshots.root(), &md)
        ));
    }

    fs::write(snapshots.index_md(), out)
        .map_err(|e| crate::error::ElicitDocError::io(e.to_string()))?;
    Ok(())
}

fn path_for_index(snapshot_root: &Path, path: &Path) -> String {
    path.strip_prefix(snapshot_root)
        .unwrap_or(path)
        .display()
        .to_string()
}
