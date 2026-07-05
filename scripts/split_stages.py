#!/usr/bin/env python3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
lines = (ROOT / "src/pipeline/stages.rs").read_text().splitlines(keepends=True)

SECTIONS = [
    ("options.rs", 42, 62),
    ("options.rs", 1307, 1314),
    ("context.rs", 64, 124),
    ("orchestration.rs", 126, 385),
    ("impl_stages.rs", 387, 430),
    ("shadow_stages.rs", 431, 483),
    ("build.rs", 484, 623),
    ("impl_stages.rs", 624, 642),
    ("shadow_stages.rs", 643, 662),
    ("inventory_stage.rs", 663, 770),
    ("impl_stages.rs", 771, 905),
    ("shadow_stages.rs", 906, 923),
    ("extract_stage.rs", 924, 951),
    ("impl_stages.rs", 952, 1034),
    ("shadow_stages.rs", 1035, 1120),
    ("impl_stages.rs", 1121, 1192),
    ("shadow_stages.rs", 1193, 1251),
    ("summarize.rs", 1252, 1305),
    ("extract_stage.rs", 1316, 1424),
    ("build.rs", 1425, len(lines)),
]

STAGE_DIR = ROOT / "src/pipeline/stages"
STAGE_DIR.mkdir(exist_ok=True)

merged: dict[str, list[str]] = {}
for name, start, end in SECTIONS:
    merged.setdefault(name, []).append("".join(lines[start - 1 : end]))

COMMON = """use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use tracing::instrument;

use super::context::{PipelineContext, StageOptions};
use super::options::{crate_selected, full_run, shadow_pair_selected, should_write_impl_gaps, should_write_shadow_gaps};
use crate::collect::{
    DepBuildConfig, TypeFeatureProbe, collect_dep_serde_features, collect_elicit_complete_paths,
    collect_inventory_with_json_path, collect_member_dep_build_config,
    collect_member_dep_inventory_with_json_path, collect_proof_harness, collect_trait_impl_map,
    collect_trait_prereqs, collect_trait_prereqs_for_inventory, collect_trenchcoat_pairs,
    collect_type_methods,
};
use crate::error::ElicitDocResult;
use crate::gaps::{ImplGapEntry, ShadowGapEntry, build_impl_gaps, build_shadow_gaps};
use crate::impl_coverage::{ImplCoverageReport, ProofHarness, build_impl_coverage_report};
use crate::inventory::Inventory;
use crate::pipeline::manifest::{BuildKind, BuildRecord};
use crate::pipeline::{
    BuildArtifact, CacheKey, CacheLayout, CacheStatus, InventoryCache, RunManifest, SnapshotLayout,
    TRACKED_TARGETS, artifact_exists, fingerprint_rustdoc_json, load_cached_inventory,
    persist_rustdoc_to_cache, read_inventory_cache, read_json, resolve_build_inputs,
    resolve_dep_build_inputs, resolve_member_build_inputs, resolve_rustdoc_json_path, short_hash,
    validate_build_cache, validate_inventory_cache, write_inventory_cache, write_json,
    write_manifest,
};
use crate::report::{
    wrapper_aware_covered_count, write_impl_checklist_md, write_impl_coverage_csv,
    write_impl_gaps_csv, write_shadow_checklist_md, write_shadow_csv, write_shadow_gaps_csv,
    write_trenchcoats_csv,
};
use crate::shadow::{ShadowReport, build_shadow_report};
use crate::skip_list::{load_method_skip_map, load_skip_map};
use crate::summary::{ShadowSkippedPair, write_summary_md};
use crate::trenchcoat::{
    TrenchcoatEntry, WrapperCoverageMap, build_trenchcoat_report, build_wrapper_coverage_map,
};

use crate::pipeline::ui::PipelineUi;

"""

HEADERS = {
    "options.rs": "use super::context::StageOptions;\n\n",
    "context.rs": "use std::path::PathBuf;\n\nuse crate::error::ElicitDocResult;\nuse crate::pipeline::{CacheLayout, RunManifest, SnapshotLayout, artifact_exists, write_manifest};\n\n",
    "orchestration.rs": COMMON
    + "use super::build::rehydrate_manifest_builds;\n"
    + "use super::context::ReportKind;\n"
    + "use super::impl_stages::{\n"
    + "    load_impl_assessment, run_impl_pipeline, stage_assess_impl, stage_build_impl,\n"
    + "    stage_extract_impl, stage_inventory_impl, stage_report_impl,\n"
    + "};\n"
    + "use super::inventory_stage::finalize_cache_digests;\n"
    + "use super::shadow_stages::{\n"
    + "    load_shadow_assessment, run_shadow_pipeline, stage_assess_shadow, stage_build_shadow,\n"
    + "    stage_extract_shadow, stage_inventory_shadow, stage_report_shadow,\n"
    + "};\n"
    + "use super::summarize::{SummarizeInputs, stage_summarize};\n\n",
    "impl_stages.rs": COMMON
    + "use super::build::{build_member, build_member_dep};\n"
    + "use super::extract_stage::{build_type_feature_probes, extract_member_traits, load_proof_harness, resolve_dep_build_config};\n"
    + "use super::inventory_stage::{ensure_inventory_digest, inventory_from_build};\n\n",
    "shadow_stages.rs": COMMON
    + "use super::build::build_member;\n"
    + "use super::inventory_stage::inventory_from_build;\n\n",
    "build.rs": "use std::path::Path;\n\nuse tracing::instrument;\n\nuse super::context::{PipelineContext, StageOptions};\nuse super::options::crate_selected;\nuse crate::error::ElicitDocResult;\nuse crate::pipeline::{\n    BuildArtifact, BuildKind, BuildRecord, CacheKey, CacheStatus, artifact_exists,\n    fingerprint_rustdoc_json, persist_rustdoc_to_cache, read_json, resolve_build_inputs,\n    resolve_dep_build_inputs, resolve_member_build_inputs, resolve_rustdoc_json_path,\n    validate_build_cache, write_json,\n};\nuse crate::pipeline::ui::PipelineUi;\n\n",
    "inventory_stage.rs": "use std::path::Path;\n\nuse tracing::instrument;\n\nuse super::context::{PipelineContext, StageOptions};\nuse super::options::{crate_selected, full_run};\nuse crate::error::ElicitDocResult;\nuse crate::inventory::Inventory;\nuse crate::pipeline::{\n    BuildArtifact, CacheKey, CacheStatus, InventoryCache, artifact_exists, fingerprint_rustdoc_json,\n    load_cached_inventory, read_inventory_cache, resolve_rustdoc_json_path, validate_build_cache,\n    validate_inventory_cache, write_inventory_cache,\n};\nuse crate::pipeline::snapshot::write_fingerprint_snapshot;\nuse crate::pipeline::ui::PipelineUi;\n\n",
    "extract_stage.rs": "use std::collections::{BTreeSet, HashMap};\nuse std::path::Path;\n\nuse tracing::instrument;\n\nuse crate::collect::{\n    DepBuildConfig, TypeFeatureProbe, collect_member_dep_build_config,\n    collect_member_dep_inventory_with_json_path, collect_proof_harness, collect_trait_prereqs,\n    collect_trait_prereqs_for_inventory,\n};\nuse crate::error::ElicitDocResult;\nuse crate::impl_coverage::ProofHarness;\nuse crate::inventory::Inventory;\nuse crate::pipeline::{CacheKey, artifact_exists, read_json, write_json};\n\n",
    "summarize.rs": "use tracing::instrument;\n\nuse super::context::{PipelineContext, StageOptions};\nuse super::impl_stages::load_impl_assessment;\nuse super::shadow_stages::load_shadow_assessment;\nuse crate::error::ElicitDocResult;\nuse crate::gaps::{ImplGapEntry, ShadowGapEntry};\nuse crate::impl_coverage::ImplCoverageReport;\nuse crate::shadow::ShadowReport;\nuse crate::summary::{ShadowSkippedPair, write_summary_md};\nuse crate::trenchcoat::WrapperCoverageMap;\nuse crate::pipeline::ui::PipelineUi;\n\n",
}

for name, parts in merged.items():
    body = "".join(parts)
    if body.startswith("//!"):
        idx = body.find("\n\n")
        if idx != -1:
            body = body[idx + 2 :]
    (STAGE_DIR / name).write_text(HEADERS[name] + body)

# Fix orchestration - run_impl_pipeline and run_shadow_pipeline should be pub(crate) in impl/shadow modules
for path, replacements in [
    (STAGE_DIR / "impl_stages.rs", [("fn run_impl_pipeline", "pub(crate) fn run_impl_pipeline"), ("fn load_impl_assessment", "pub(crate) fn load_impl_assessment")]),
    (STAGE_DIR / "shadow_stages.rs", [("fn run_shadow_pipeline", "pub(crate) fn run_shadow_pipeline"), ("fn load_shadow_assessment", "pub(crate) fn load_shadow_assessment")]),
    (STAGE_DIR / "build.rs", [("fn rehydrate_manifest_builds", "pub(crate) fn rehydrate_manifest_builds"), ("fn build_member", "pub(super) fn build_member"), ("fn build_member_dep", "pub(super) fn build_member_dep")]),
    (STAGE_DIR / "inventory_stage.rs", [("fn finalize_cache_digests", "pub(crate) fn finalize_cache_digests"), ("fn inventory_from_build", "pub(super) fn inventory_from_build"), ("fn ensure_inventory_digest", "pub(super) fn ensure_inventory_digest")]),
    (STAGE_DIR / "extract_stage.rs", [("fn load_proof_harness", "pub(super) fn load_proof_harness"), ("fn extract_member_traits", "pub(super) fn extract_member_traits"), ("fn build_type_feature_probes", "pub(super) fn build_type_feature_probes"), ("fn resolve_dep_build_config", "pub(super) fn resolve_dep_build_config")]),
]:
    text = path.read_text()
    for old, new in replacements:
        text = text.replace(old, new)
    path.write_text(text)

mod_rs = '''//! Pipeline stage implementations.

mod build;
mod context;
mod extract_stage;
mod impl_stages;
mod inventory_stage;
mod options;
mod orchestration;
mod shadow_stages;
mod summarize;

pub use context::{PipelineContext, ReportKind, StageOptions};
pub use options::{
    crate_selected, full_run, shadow_pair_selected, should_write_impl_gaps,
    should_write_shadow_gaps,
};
pub use orchestration::{
    run_all, stage_assess, stage_build, stage_extract, stage_inventory, stage_report,
};
pub use summarize::{SummarizeInputs, stage_summarize, summarize_from_cache};
'''

(STAGE_DIR / "mod.rs").write_text(mod_rs)
(ROOT / "src/pipeline/stages.rs").unlink()
print("split complete")
