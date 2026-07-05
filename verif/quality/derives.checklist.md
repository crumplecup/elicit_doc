# Derive patterns checklist

_Generated: 2026-07-05_

**Open items:** 71

Replace manual builders, getters, setters, simple `new()`, and public struct fields with `derive_builder`, `derive_getters`, `derive_setters`, or `derive_new`.

## `elicit_doc`

### DERIVE-GETTER-001

- [ ] `logging::LogGuard::path` `path` — `src/logging.rs:18` — Use #[derive(derive_getters::Getters)] and delete manual getter
  - _`fn path(&self)` returns private field `path`_
- [ ] `pipeline::layout::CacheLayout::root` `root` — `src/pipeline/layout.rs:80` — Use #[derive(derive_getters::Getters)] and delete manual getter
  - _`fn root(&self)` returns private field `root`_
- [ ] `pipeline::snapshot::SnapshotLayout::root` `root` — `src/pipeline/snapshot.rs:49` — Use #[derive(derive_getters::Getters)] and delete manual getter
  - _`fn root(&self)` returns private field `root`_

### DERIVE-NEW-001

- [ ] `error::ElicitDocError::new` `new` — `src/error.rs:58` — Consider #[derive(derive_new::new)] if no validation logic is required
  - _`fn new(…)` fills `ElicitDocError` via struct literal (≤4 params)_
- [ ] `pipeline::layout::CacheLayout::new` `new` — `src/pipeline/layout.rs:75` — Consider #[derive(derive_new::new)] if no validation logic is required
  - _`fn new(…)` fills `CacheLayout` via struct literal (≤4 params)_
- [ ] `pipeline::manifest::RunManifest::new` `new` — `src/pipeline/manifest.rs:56` — Consider #[derive(derive_new::new)] if no validation logic is required
  - _`fn new(…)` fills `RunManifest` via struct literal (≤4 params)_
- [ ] `pipeline::snapshot::SnapshotLayout::new` `new` — `src/pipeline/snapshot.rs:45` — Consider #[derive(derive_new::new)] if no validation logic is required
  - _`fn new(…)` fills `SnapshotLayout` via struct literal (≤4 params)_
- [ ] `pipeline::ui::PipelineUi::new` `new` — `src/pipeline/ui.rs:20` — Consider #[derive(derive_new::new)] if no validation logic is required
  - _`fn new(…)` fills `PipelineUi` via struct literal (≤4 params)_

### DERIVE-PUB-FIELD-001

- [ ] `collect::elicit_complete::ElicitCompleteSet` — `src/collect/elicit_complete.rs:8` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `concrete`, `factory`_
- [ ] `collect::types::TraitPrereqs` — `src/collect/types.rs:14` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `serialize`, `deserialize`, `json_schema`, `elicitation_trait`, `elicit_introspect`, `elicit_spec`, `elicit_prompt_tree`, `to_code_literal`_
- [ ] `collect::types::DepBuildConfig` — `src/collect/types.rs:118` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `activated_features`, `uses_default_features`_
- [ ] `collect::types::TypeFeatureProbe` — `src/collect/types.rs:127` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `feature_crate`, `candidate_unlock_features`, `probed_prereqs`_
- [ ] `digest::shadow_compare::ShadowMirrorCompare` — `src/digest/shadow_compare.rs:11` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `target_cache_key`, `shadow_cache_key`, `target_crate`, `shadow_crate`, `target`, `shadow`, `matched_mirror_slots`, `upstream_not_mirrored`, `shadow_only_total`, `shadow_only_infrastructure`, `shadow_only_possibly_stale`, `same_bare_name_diff_kind`_
- [ ] `digest::shadow_core_support::TrackedTargetRosterDigest` — `src/digest/shadow_core_support.rs:18` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `workspace_elicit_members`, `interface_crates`, `gaps`_
- [ ] `digest::shadow_core_support::TrackedTargetRosterGapRecord` — `src/digest/shadow_core_support.rs:26` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `members_without_tracked_target`_
- [ ] `digest::shadow_core_support::ShadowCoreSupportSummary` — `src/digest/shadow_core_support.rs:32` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `target_crate`, `shadow_crate`, `elicitation_impl`, `target_types`, `target_inventory_available`, `impl_report_available`, `our_traits_done`, `missing_our_traits`, `direct_elicit_complete`, `wrapper_covered_types`, `coverage_pct`, `status`_
- [ ] `digest::shadow_core_support::ShadowCoreSupportDigest` — `src/digest/shadow_core_support.rs:76` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `roster`, `summaries`_
- [ ] `digest::stats::KindCounts` — `src/digest/stats.rs:31` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `structs`, `enums`, `type_aliases`, `traits`, `functions`, `macros`, `constants`, `modules`, `other`_
- [ ] `digest::stats::FunctionBreakdown` — `src/digest/stats.rs:62` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `free_functions`, `inherent_methods`, `trait_methods`_
- [ ] `digest::stats::InventorySurfaceStats` — `src/digest/stats.rs:70` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `cache_key`, `paradigm`, `crate_name`, `crate_version`, `kinds`, `functions`, `generic_types`, `lifetime_bound_types`, `unique_bare_names`, `bare_name_kind_collisions`, `doc_fingerprint`_
- [ ] `digest::trenchcoat_overlay::TrenchcoatOverlayRow` — `src/digest/trenchcoat_overlay.rs:11` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `foreign_type`, `orphan_blocked`, `wrapper_count`, `complete_wrapper_count`, `wrapper_paths`, `effective_path`_
- [ ] `digest::trenchcoat_overlay::TrenchcoatOverlayDigest` — `src/digest/trenchcoat_overlay.rs:49` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `report_crate`, `foreign_types_in_inventory`, `orphan_blocked_types`, `direct_eligible_types`, `with_trenchcoat_wrapper`, `with_complete_trenchcoat`, `unwrapped_orphan_blocked`, `rows`_
- [ ] `error::ElicitDocError` — `src/error.rs:48` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `kind`, `line`, `file`_
- [ ] `gaps::impl::ImplGapEntry` — `src/gaps/impl.rs:61` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `source_crate`, `type_path`, `type_kind`, `is_generic`, `gap_kind`, `missing_external_traits`, `missing_our_traits`, `our_traits_complete`, `coverage_provider`, `wrapper_paths`, `can_be_direct`, `elicit_complete_gap`, `feature_gated_external`, `blocked_by_orphan_rule`, `feature_owner_crate`, `candidate_unlock_features`, `action`_
- [ ] `gaps::impl::ImplRowAssessment` — `src/gaps/impl.rs:102` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `row_kind`, `primary_gap_kind`, `missing_external_traits`, `missing_our_traits`, `direct_missing_our_traits`, `our_traits_complete`, `direct_our_traits_complete`, `covered_indirectly`, `coverage_provider`, `wrapper_paths`, `can_be_direct`, `elicit_complete_gap`, `feature_gated_external`, `blocked_by_orphan_rule`, `blocked_reason`, `feature_owner_crate`, `candidate_unlock_features`, `action`_
- [ ] `gaps::shadow::ShadowRowAssessment` — `src/gaps/shadow.rs:52` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `coverage_kind`, `primary_gap_kind`, `verification_gap`, `verification_ready`, `action`_
- [ ] `gaps::shadow::ShadowGapEntry` — `src/gaps/shadow.rs:74` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `target_crate`, `shadow_crate`, `item_path`, `item_kind`, `gap_kind`, `matched_shadow_item`, `drift_confidence`, `shadow_elicit_impl`, `shadow_can_be_direct`, `shadow_missing_external_traits`, `shadow_missing_our_traits`, `action`, `notes`_
- [ ] `impl_coverage::ProofHarness` — `src/impl_coverage.rs:16` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `non_empty_types`, `composition_pairs`_
- [ ] `impl_coverage::ImplCoverageEntry` — `src/impl_coverage.rs:73` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `type_path`, `type_kind`, `is_generic`, `lifetime_params`, `type_params`, `elicit_impl`, `proof_test`, `composition_test`, `prereqs`, `notes`_
- [ ] `impl_coverage::ImplCoverageReport` — `src/impl_coverage.rs:120` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `source_crate`, `source_version`, `entries`, `complete_count`, `missing_impl_count`, `missing_test_count`, `flagged_concrete_count`_
- [ ] `inventory::Inventory` — `src/inventory.rs:9` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `crate_version`, `items`_
- [ ] `inventory::Item` — `src/inventory.rs:31` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `path`, `kind`, `name`, `is_generic`, `lifetime_params`, `type_params`, `alias_target`_
- [ ] `pipeline::artifacts::BuildArtifact` — `src/pipeline/artifacts.rs:13` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `cache_key`, `crate_name`, `build_kind`, `reference_member`, `features`, `uses_default_features`, `rustdoc_json`, `built_at`, `fingerprint`_
- [ ] `pipeline::config::TrackedTarget` — `src/pipeline/config.rs:19` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `upstream`, `shadow`, `elicitation_impl`, `elicitation_feature`, `impl_dep_features`_
- [ ] `pipeline::config::TrackedTargetRosterGap` — `src/pipeline/config.rs:327` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `members_without_tracked_target`_
- [ ] `pipeline::fingerprint::BuildInputs` — `src/pipeline/fingerprint.rs:15` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `workspace_identity`, `cache_key`, `crate_name`, `build_kind`, `reference_member`, `features`, `uses_default_features`, `resolved_version`, `package_checksum`, `manifest_sha256`, `src_tree_hash`_
- [ ] `pipeline::fingerprint::DocFingerprint` — `src/pipeline/fingerprint.rs:40` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `build_inputs_hash`, `rustdoc_sha256`, `crate_version`_
- [ ] `pipeline::fingerprint::InventoryCache` — `src/pipeline/fingerprint.rs:48` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `fingerprint`, `inventory`_
- [ ] `pipeline::manifest::BuildRecord` — `src/pipeline/manifest.rs:19` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `cache_key`, `crate_name`, `build_kind`, `reference_member`, `features`, `uses_default_features`, `rustdoc_json`, `inventory_path`, `built_at`, `fingerprint`_
- [ ] `pipeline::manifest::SkippedBuildRecord` — `src/pipeline/manifest.rs:36` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `upstream_crate`, `shadow_crate`, `cache_key`, `error`_
- [ ] `pipeline::manifest::RunManifest` — `src/pipeline/manifest.rs:45` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `version`, `generated_at`, `workspace`, `builds`, `skipped`_
- [ ] `pipeline::snapshot::FingerprintBuildRecord` — `src/pipeline/snapshot.rs:16` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `cache_key`, `crate_name`, `build_kind`, `reference_member`, `features`, `uses_default_features`, `fingerprint`_
- [ ] `pipeline::snapshot::FingerprintSnapshot` — `src/pipeline/snapshot.rs:28` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `version`, `generated_at`, `workspace_identity`, `builds`, `skipped_shadows`_
- [ ] `pipeline::stages::context::PipelineContext` — `src/pipeline/stages/context.rs:14` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `workspace`, `cache`, `snapshots`, `output_dir`, `manifest`_
- [ ] `pipeline::stages::context::StageOptions` — `src/pipeline/stages/context.rs:23` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `force`, `only_crate`, `kind`_
- [ ] `pipeline::stages::summarize::SummarizeInputs` — `src/pipeline/stages/summarize.rs:11` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `impl_reports`, `impl_gaps`, `wrapper_coverage`, `shadow_reports`, `shadow_gaps`, `skipped_shadow_pairs`_
- [ ] `quality::assess::GapReport` — `src/quality/assess.rs:7` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `gaps`, `total`, `instrumented`_
- [ ] `quality::assess::CrateTracingSummary` — `src/quality/assess.rs:16` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `total`, `instrumented`, `gaps`, `coverage_pct`_
- [ ] `quality::assess::WorkspaceTracingSummary` — `src/quality/assess.rs:26` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crates`, `total`, `instrumented`, `gaps`, `coverage_pct`_
- [ ] `quality::derives::inventory::DeriveFinding` — `src/quality/derives/inventory.rs:36` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `rule_id`, `struct_name`, `method_name`, `qualified_name`, `recommendation`, `file`, `line`, `evidence`_
- [ ] `quality::derives::inventory::DeriveScanReport` — `src/quality/derives/inventory.rs:50` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `findings`_
- [ ] `quality::derives::inventory::DeriveRuleCounts` — `src/quality/derives/inventory.rs:57` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `builder`, `getter`, `setter`, `new`, `pub_field`_
- [ ] `quality::derives::inventory::WorkspaceDerivesSummary` — `src/quality/derives/inventory.rs:85` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `total`, `builder`, `getter`, `setter`, `new`, `pub_field`, `crates`_
- [ ] `quality::derives::inventory::DeriveCrateSummary` — `src/quality/derives/inventory.rs:97` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `total`, `builder`, `getter`, `setter`, `new`, `pub_field`_
- [ ] `quality::inventory::FunctionRecord` — `src/quality/inventory.rs:54` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `qualified_name`, `kind`, `visibility`, `file`, `line`, `instrumented`, `instrument_args`_
- [ ] `quality::inventory::ScanOptions` — `src/quality/inventory.rs:68` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `exclude_main_in_binary_entry`_
- [ ] `quality::inventory::ScanReport` — `src/quality/inventory.rs:84` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `records`_
- [ ] `quality::targets::ScanTarget` — `src/quality/targets.rs:11` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `crate_name`, `crate_root`, `binary_entry_files`_
- [ ] `shadow::types::ShadowRow` — `src/shadow/types.rs:31` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `item_path`, `item_kind`, `status`, `shadow_item`, `drift_confidence`, `shadow_elicit_impl`, `shadow_can_be_direct`, `shadow_missing_external_traits`, `shadow_missing_our_traits`, `notes`_
- [ ] `shadow::types::DriftPair` — `src/shadow/types.rs:49` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `target_item`, `shadow_item`, `confidence`_
- [ ] `shadow::types::TraitImplCoverage` — `src/shadow/types.rs:57` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `trait_path`, `missing_on_shadow`, `covered_on_shadow`_
- [ ] `shadow::types::TypeMethodCoverage` — `src/shadow/types.rs:71` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `upstream_type`, `shadow_type`, `covered`, `missing`, `extra`_
- [ ] `shadow::types::ShadowReport` — `src/shadow/types.rs:93` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `target_crate`, `target_version`, `shadow_crate`, `shadow_version`, `rows`, `covered_count`, `missing_count`, `extra_count`, `drifted_count`, `coverage_pct`, `verification_gap_count`, `method_coverage`, `missing_type_methods`, `trait_coverage`_
- [ ] `shadow::types::ShadowBuildMaps` — `src/shadow/types.rs:136` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `target_methods`, `shadow_methods`, `target_trait_impls`, `shadow_trait_impls`_
- [ ] `skip_list::SkipEntry` — `src/skip_list.rs:17` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `path`, `reason`_
- [ ] `skip_list::MethodPatchEntry` — `src/skip_list.rs:57` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `type_path`, `methods`, `reason`_
- [ ] `skip_list::MethodSkipEntry` — `src/skip_list.rs:75` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `methods`, `reason`_
- [ ] `summary::ShadowSkippedPair` — `src/summary.rs:16` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `upstream_crate`, `shadow_crate`, `error`_
- [ ] `summary::SummaryInputs` — `src/summary.rs:24` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `impl_reports`, `impl_gaps`, `wrapper_coverage`, `shadow_reports`, `shadow_gaps`, `skipped_shadow_pairs`, `shadow_core_support`_
- [ ] `trenchcoat::WrapperCoverage` — `src/trenchcoat.rs:20` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `wrapper_path`, `wrapper_elicit_complete`, `wrapper_prereqs`_
- [ ] `trenchcoat::TrenchcoatEntry` — `src/trenchcoat.rs:88` — Make fields private; use derive_getters, derive_setters, derive_new, or derive_builder instead of struct literals
  - _non-private fields: `foreign_crate`, `foreign_type`, `wrapper_path`, `wrapper_elicit_complete`, `wrapper_missing_our_traits`, `foreign_missing_our_traits`_

