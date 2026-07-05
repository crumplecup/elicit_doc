# Tracing instrument checklist

_Generated: 2026-07-05_

**Open gaps:** 249

Add `#[instrument]` (or `#[tracing::instrument]`) to each item below.

## `elicit_doc`

### `collect::dep`

- [ ] `collect::dep::run_dep_cargo_rustdoc` — `src/collect/dep.rs:134` (private)
- [ ] `collect::dep::resolve_resolved_dependency_package` — `src/collect/dep.rs:206` (private)
- [ ] `collect::dep::dep_probe_dir` — `src/collect/dep.rs:233` (private)
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:249` (private)
- [ ] `collect::dep::probe_inputs_stamp` — `src/collect/dep.rs:308` (private)
- [ ] `collect::dep::render_dep_probe_manifest` — `src/collect/dep.rs:328` (private)
- [ ] `collect::dep::format_dep_probe_dependency` — `src/collect/dep.rs:352` (pub)
- [ ] `collect::dep::resolve_probe_package_spec` — `src/collect/dep.rs:374` (private)
- [ ] `collect::dep::feature_reaches_external_support` — `src/collect/dep.rs:563` (private)
- [ ] `collect::dep::dependency_matches_requested_crate` — `src/collect/dep.rs:689` (private)
- [ ] `collect::dep::package_matches_crate_name` — `src/collect/dep.rs:700` (private)
- [ ] `collect::dep::dependency_edge_name` — `src/collect/dep.rs:704` (private)

### `collect::prereqs`

- [ ] `collect::prereqs::scan_krate_for_prereqs` — `src/collect/prereqs.rs:77` (private)
- [ ] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:144` (private)
- [ ] `collect::prereqs::build_canonical_to_inventory_map` — `src/collect/prereqs.rs:158` (private)
- [ ] `collect::prereqs::inventory_trait_match_paths` — `src/collect/prereqs.rs:213` (private)

### `collect::trenchcoat`

- [ ] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:8` (pub)
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs_from_crate` — `src/collect/trenchcoat.rs:17` (pub)
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs_from_from_impl` — `src/collect/trenchcoat.rs:40` (private)
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs_from_wrapper_methods` — `src/collect/trenchcoat.rs:87` (private)
- [ ] `collect::trenchcoat::impl_target_path` — `src/collect/trenchcoat.rs:134` (private)
- [ ] `collect::trenchcoat::is_elicitation_wrapper_path` — `src/collect/trenchcoat.rs:149` (private)
- [ ] `collect::trenchcoat::is_foreign_trenchcoat_target` — `src/collect/trenchcoat.rs:153` (private)
- [ ] `collect::trenchcoat::record_trenchcoat_pair` — `src/collect/trenchcoat.rs:160` (private)
- [ ] `collect::trenchcoat::collect_foreign_paths_from_type` — `src/collect/trenchcoat.rs:176` (private)
- [ ] `collect::trenchcoat::collect_foreign_paths_from_path` — `src/collect/trenchcoat.rs:247` (private)
- [ ] `collect::trenchcoat::collect_foreign_paths_from_generic_args` — `src/collect/trenchcoat.rs:263` (private)
- [ ] `collect::trenchcoat::collect_foreign_paths_from_term` — `src/collect/trenchcoat.rs:305` (private)

### `digest`

- [ ] `digest::resolved_inventory_path` — `src/digest/mod.rs:120` (private)
- [ ] `digest::refresh_inventory_digests` — `src/digest/mod.rs:129` (pub)
- [ ] `digest::refresh_shadow_compare_digests` — `src/digest/mod.rs:151` (pub)
- [ ] `digest::render_single_shadow_core_support_md` — `src/digest/mod.rs:268` (private)
- [ ] `digest::refresh_trenchcoat_overlay_digests` — `src/digest/mod.rs:311` (pub)
- [ ] `digest::write_snapshot_index` — `src/digest/mod.rs:414` (pub)
- [ ] `digest::path_for_index` — `src/digest/mod.rs:512` (private)

### `digest::shadow_compare`

- [ ] `digest::shadow_compare::build_shadow_mirror_compare` — `src/digest/shadow_compare.rs:28` (pub)
- [ ] `digest::shadow_compare::assessable_items` — `src/digest/shadow_compare.rs:82` (private)
- [ ] `digest::shadow_compare::index_assessable_by_name` — `src/digest/shadow_compare.rs:89` (private)
- [ ] `digest::shadow_compare::find_mirror_match` — `src/digest/shadow_compare.rs:97` (private)
- [ ] `digest::shadow_compare::count_bare_name_kind_mismatches` — `src/digest/shadow_compare.rs:109` (private)
- [ ] `digest::shadow_compare::bare_name_kind_sets` — `src/digest/shadow_compare.rs:126` (private)
- [ ] `digest::shadow_compare::render_shadow_mirror_compare_markdown` — `src/digest/shadow_compare.rs:134` (pub)
- [ ] `digest::shadow_compare::write_kind_row` — `src/digest/shadow_compare.rs:273` (private)

### `digest::shadow_core_support`

- [ ] `digest::shadow_core_support::build_tracked_target_roster_digest` — `src/digest/shadow_core_support.rs:103` (pub)
- [ ] `digest::shadow_core_support::build_shadow_core_support_summary` — `src/digest/shadow_core_support.rs:120` (pub)
- [ ] `digest::shadow_core_support::build_shadow_core_support_digest` — `src/digest/shadow_core_support.rs:241` (pub)
- [ ] `digest::shadow_core_support::render_tracked_target_roster_markdown` — `src/digest/shadow_core_support.rs:269` (pub)
- [ ] `digest::shadow_core_support::render_shadow_target_roster_markdown` — `src/digest/shadow_core_support.rs:319` (pub)
- [ ] `digest::shadow_core_support::write_gap_list` — `src/digest/shadow_core_support.rs:323` (private)
- [ ] `digest::shadow_core_support::render_shadow_core_support_markdown` — `src/digest/shadow_core_support.rs:336` (pub)
- [ ] `digest::shadow_core_support::display_metric` — `src/digest/shadow_core_support.rs:406` (private)
- [ ] `digest::shadow_core_support::yes_no` — `src/digest/shadow_core_support.rs:414` (private)

### `digest::shadow_core_support::Display`

- [ ] `digest::shadow_core_support::Display::fmt` — `src/digest/shadow_core_support.rs:66` (private)

### `digest::stats`

- [ ] `digest::stats::inventory_surface_stats` — `src/digest/stats.rs:89` (pub)
- [ ] `digest::stats::classify_functions` — `src/digest/stats.rs:149` (private)
- [ ] `digest::stats::classify_one_function` — `src/digest/stats.rs:173` (private)
- [ ] `digest::stats::paradigm_for_cache_key` — `src/digest/stats.rs:194` (pub)

### `digest::stats::Display`

- [ ] `digest::stats::Display::fmt` — `src/digest/stats.rs:22` (private)

### `digest::stats::KindCounts`

- [ ] `digest::stats::KindCounts::types_total` — `src/digest/stats.rs:46` (pub)
- [ ] `digest::stats::KindCounts::assessable_total` — `src/digest/stats.rs:50` (pub)

### `digest::trenchcoat_overlay`

- [ ] `digest::trenchcoat_overlay::build_trenchcoat_overlay_digest` — `src/digest/trenchcoat_overlay.rs:62` (pub)
- [ ] `digest::trenchcoat_overlay::classify_path` — `src/digest/trenchcoat_overlay.rs:172` (private)
- [ ] `digest::trenchcoat_overlay::render_trenchcoat_overlay_markdown` — `src/digest/trenchcoat_overlay.rs:191` (pub)

### `digest::trenchcoat_overlay::Display`

- [ ] `digest::trenchcoat_overlay::Display::fmt` — `src/digest/trenchcoat_overlay.rs:38` (private)

### `digest::trenchcoat_overlay::EffectiveCoveragePath`

- [ ] `digest::trenchcoat_overlay::EffectiveCoveragePath::priority` — `src/digest/trenchcoat_overlay.rs:161` (private)

### `gaps::impl`

- [ ] `gaps::impl::covered_row_assessment` — `src/gaps/impl.rs:274` (private)
- [ ] `gaps::impl::compute_impl_context` — `src/gaps/impl.rs:297` (private)
- [ ] `gaps::impl::classify_impl_row_kind` — `src/gaps/impl.rs:359` (private)
- [ ] `gaps::impl::join_wrapper_paths` — `src/gaps/impl.rs:382` (private)
- [ ] `gaps::impl::classify_impl_gap` — `src/gaps/impl.rs:391` (private)
- [ ] `gaps::impl::gap_kind_order` — `src/gaps/impl.rs:421` (private)
- [ ] `gaps::impl::merge_wrapper_prereqs` — `src/gaps/impl.rs:429` (private)
- [ ] `gaps::impl::effective_missing_our_traits` — `src/gaps/impl.rs:437` (private)
- [ ] `gaps::impl::determine_coverage_provider` — `src/gaps/impl.rs:456` (private)
- [ ] `gaps::impl::missing_external_traits` — `src/gaps/impl.rs:477` (private)
- [ ] `gaps::impl::build_missing_our_traits_action` — `src/gaps/impl.rs:504` (private)
- [ ] `gaps::impl::build_impl_action` — `src/gaps/impl.rs:562` (private)
- [ ] `gaps::impl::build_impl_blocked_reason` — `src/gaps/impl.rs:585` (private)

### `gaps::impl::Display`

- [ ] `gaps::impl::Display::fmt` — `src/gaps/impl.rs:29` (private)
- [ ] `gaps::impl::Display::fmt` — `src/gaps/impl.rs:52` (private)

### `gaps::impl::ImplAssessmentContext`

- [ ] `gaps::impl::ImplAssessmentContext::to_messaging` — `src/gaps/impl.rs:253` (private)

### `gaps::shadow`

- [ ] `gaps::shadow::is_shadow_infrastructure_name` — `src/gaps/shadow.rs:106` (pub)
- [ ] `gaps::shadow::is_infrastructure_name` — `src/gaps/shadow.rs:112` (private)
- [ ] `gaps::shadow::classify_shadow_coverage_kind` — `src/gaps/shadow.rs:243` (private)
- [ ] `gaps::shadow::primary_gap_for_coverage` — `src/gaps/shadow.rs:259` (private)
- [ ] `gaps::shadow::shadow_coverage_action` — `src/gaps/shadow.rs:269` (private)
- [ ] `gaps::shadow::shadow_gap_order` — `src/gaps/shadow.rs:303` (private)
- [ ] `gaps::shadow::is_shadow_verification_gap` — `src/gaps/shadow.rs:313` (private)
- [ ] `gaps::shadow::build_shadow_verification_action` — `src/gaps/shadow.rs:324` (private)

### `gaps::shadow::Display`

- [ ] `gaps::shadow::Display::fmt` — `src/gaps/shadow.rs:41` (private)
- [ ] `gaps::shadow::Display::fmt` — `src/gaps/shadow.rs:63` (private)

### `impl_coverage`

- [ ] `impl_coverage::collect_unique_type_names` — `src/impl_coverage.rs:269` (private)
- [ ] `impl_coverage::lookup_trait_prereqs` — `src/impl_coverage.rs:279` (private)
- [ ] `impl_coverage::root_reexport_alias` — `src/impl_coverage.rs:312` (private)
- [ ] `impl_coverage::determine_impl_status` — `src/impl_coverage.rs:330` (private)
- [ ] `impl_coverage::determine_test_status` — `src/impl_coverage.rs:392` (private)
- [ ] `impl_coverage::check_composition_test` — `src/impl_coverage.rs:529` (private)

### `impl_coverage::Display`

- [ ] `impl_coverage::Display::fmt` — `src/impl_coverage.rs:39` (private)
- [ ] `impl_coverage::Display::fmt` — `src/impl_coverage.rs:62` (private)

### `impl_coverage::ImplCoverageEntry`

- [ ] `impl_coverage::ImplCoverageEntry::lifetime_blocks_elicitation` — `src/impl_coverage.rs:91` (pub)
- [ ] `impl_coverage::ImplCoverageEntry::effective_missing_our_traits` — `src/impl_coverage.rs:97` (pub)
- [ ] `impl_coverage::ImplCoverageEntry::effective_our_traits_complete` — `src/impl_coverage.rs:109` (pub)
- [ ] `impl_coverage::ImplCoverageEntry::can_be_direct` — `src/impl_coverage.rs:114` (pub)

### `pipeline::artifacts`

- [ ] `pipeline::artifacts::write_manifest` — `src/pipeline/artifacts.rs:48` (pub)
- [ ] `pipeline::artifacts::read_manifest` — `src/pipeline/artifacts.rs:52` (pub)
- [ ] `pipeline::artifacts::artifact_exists` — `src/pipeline/artifacts.rs:56` (pub)

### `pipeline::config`

- [ ] `pipeline::config::is_interface_shadow_crate` — `src/pipeline/config.rs:283` (pub)
- [ ] `pipeline::config::tracked_target_for_upstream` — `src/pipeline/config.rs:288` (pub)
- [ ] `pipeline::config::tracked_target_for_shadow` — `src/pipeline/config.rs:295` (pub)
- [ ] `pipeline::config::tracked_upstream_crates` — `src/pipeline/config.rs:302` (pub)
- [ ] `pipeline::config::list_elicit_workspace_members` — `src/pipeline/config.rs:310` (pub)
- [ ] `pipeline::config::compare_tracked_target_roster` — `src/pipeline/config.rs:333` (pub)

### `pipeline::fingerprint`

- [ ] `pipeline::fingerprint::validate_build_cache` — `src/pipeline/fingerprint.rs:159` (pub)
- [ ] `pipeline::fingerprint::validate_inventory_cache` — `src/pipeline/fingerprint.rs:211` (pub)
- [ ] `pipeline::fingerprint::resolve_build_inputs` — `src/pipeline/fingerprint.rs:219` (pub)
- [ ] `pipeline::fingerprint::load_cached_inventory` — `src/pipeline/fingerprint.rs:249` (pub)
- [ ] `pipeline::fingerprint::short_hash` — `src/pipeline/fingerprint.rs:254` (pub)
- [ ] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:263` (pub)
- [ ] `pipeline::fingerprint::write_inventory_cache` — `src/pipeline/fingerprint.rs:277` (pub)
- [ ] `pipeline::fingerprint::resolve_rustdoc_json_path` — `src/pipeline/fingerprint.rs:296` (pub)
- [ ] `pipeline::fingerprint::resolve_workspace_package_identity` — `src/pipeline/fingerprint.rs:320` (private)
- [ ] `pipeline::fingerprint::resolve_dependency_identity` — `src/pipeline/fingerprint.rs:335` (private)
- [ ] `pipeline::fingerprint::identity_from_package` — `src/pipeline/fingerprint.rs:362` (private)
- [ ] `pipeline::fingerprint::workspace_metadata` — `src/pipeline/fingerprint.rs:379` (private)
- [ ] `pipeline::fingerprint::workspace_identity` — `src/pipeline/fingerprint.rs:386` (pub)
- [ ] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:407` (private)
- [ ] `pipeline::fingerprint::hash_file_sha256` — `src/pipeline/fingerprint.rs:415` (private)
- [ ] `pipeline::fingerprint::hash_bytes` — `src/pipeline/fingerprint.rs:420` (private)
- [ ] `pipeline::fingerprint::hash_json_value` — `src/pipeline/fingerprint.rs:426` (private)
- [ ] `pipeline::fingerprint::hex_encode` — `src/pipeline/fingerprint.rs:470` (private)

### `pipeline::fingerprint::BuildInputs`

- [ ] `pipeline::fingerprint::BuildInputs::fingerprint_hash` — `src/pipeline/fingerprint.rs:68` (pub)

### `pipeline::fingerprint::DocFingerprint`

- [ ] `pipeline::fingerprint::DocFingerprint::matches_inputs_and_doc` — `src/pipeline/fingerprint.rs:74` (pub)

### `pipeline::manifest`

- [ ] `pipeline::manifest::today_string` — `src/pipeline/manifest.rs:104` (private)

### `pipeline::manifest::RunManifest`

- [ ] `pipeline::manifest::RunManifest::new` — `src/pipeline/manifest.rs:56` (pub)
- [ ] `pipeline::manifest::RunManifest::upsert_build` — `src/pipeline/manifest.rs:66` (pub)
- [ ] `pipeline::manifest::RunManifest::find_build` — `src/pipeline/manifest.rs:78` (pub)
- [ ] `pipeline::manifest::RunManifest::record_skip` — `src/pipeline/manifest.rs:83` (pub)

### `pipeline::snapshot`

- [ ] `pipeline::snapshot::write_fingerprint_snapshot` — `src/pipeline/snapshot.rs:98` (pub)

### `pipeline::snapshot::SnapshotLayout`

- [ ] `pipeline::snapshot::SnapshotLayout::new` — `src/pipeline/snapshot.rs:45` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::root` — `src/pipeline/snapshot.rs:49` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::digests_dir` — `src/pipeline/snapshot.rs:53` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::index_md` — `src/pipeline/snapshot.rs:57` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::fingerprints_json` — `src/pipeline/snapshot.rs:61` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::inventory_digest_md` — `src/pipeline/snapshot.rs:65` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::shadow_compare_md` — `src/pipeline/snapshot.rs:70` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::shadow_core_support_md` — `src/pipeline/snapshot.rs:75` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::shadow_target_roster_md` — `src/pipeline/snapshot.rs:79` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::shadow_core_support_target_md` — `src/pipeline/snapshot.rs:83` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::trenchcoat_overlay_md` — `src/pipeline/snapshot.rs:88` (pub)
- [ ] `pipeline::snapshot::SnapshotLayout::ensure_dirs` — `src/pipeline/snapshot.rs:93` (pub)

### `pipeline::stages::assessment`

- [ ] `pipeline::stages::assessment::load_impl_assessment` — `src/pipeline/stages/assessment.rs:25` (pub(crate))
- [ ] `pipeline::stages::assessment::load_shadow_assessment` — `src/pipeline/stages/assessment.rs:57` (pub(crate))

### `pipeline::stages::build`

- [ ] `pipeline::stages::build::build_member` — `src/pipeline/stages/build.rs:14` (pub(super))
- [ ] `pipeline::stages::build::build_member_dep` — `src/pipeline/stages/build.rs:75` (pub(super))
- [ ] `pipeline::stages::build::upsert_build_from_artifact` — `src/pipeline/stages/build.rs:154` (private)
- [ ] `pipeline::stages::build::rehydrate_manifest_builds` — `src/pipeline/stages/build.rs:179` (pub(crate))

### `pipeline::stages::extract_stage`

- [ ] `pipeline::stages::extract_stage::extract_member_traits` — `src/pipeline/stages/extract_stage.rs:18` (pub(super))
- [ ] `pipeline::stages::extract_stage::load_proof_harness` — `src/pipeline/stages/extract_stage.rs:46` (pub(super))
- [ ] `pipeline::stages::extract_stage::resolve_dep_build_config` — `src/pipeline/stages/extract_stage.rs:59` (pub(super))
- [ ] `pipeline::stages::extract_stage::build_type_feature_probes` — `src/pipeline/stages/extract_stage.rs:82` (pub(super))

### `pipeline::stages::impl_stages`

- [ ] `pipeline::stages::impl_stages::stage_build_impl` — `src/pipeline/stages/impl_stages.rs:35` (pub(crate))
- [ ] `pipeline::stages::impl_stages::stage_extract_impl` — `src/pipeline/stages/impl_stages.rs:98` (pub(crate))
- [ ] `pipeline::stages::impl_stages::stage_assess_impl` — `src/pipeline/stages/impl_stages.rs:233` (pub(crate))
- [ ] `pipeline::stages::impl_stages::stage_report_impl` — `src/pipeline/stages/impl_stages.rs:316` (pub(crate))

### `pipeline::stages::inventory_stage`

- [ ] `pipeline::stages::inventory_stage::inventory_from_build` — `src/pipeline/stages/inventory_stage.rs:11` (pub(super))
- [ ] `pipeline::stages::inventory_stage::ensure_inventory_digest` — `src/pipeline/stages/inventory_stage.rs:90` (pub(super))
- [ ] `pipeline::stages::inventory_stage::finalize_cache_digests` — `src/pipeline/stages/inventory_stage.rs:104` (pub(crate))

### `pipeline::stages::orchestration`

- [ ] `pipeline::stages::orchestration::run_all` — `src/pipeline/stages/orchestration.rs:23` (pub)
- [ ] `pipeline::stages::orchestration::stage_build` — `src/pipeline/stages/orchestration.rs:76` (pub)
- [ ] `pipeline::stages::orchestration::stage_inventory` — `src/pipeline/stages/orchestration.rs:95` (pub)
- [ ] `pipeline::stages::orchestration::stage_extract` — `src/pipeline/stages/orchestration.rs:114` (pub)
- [ ] `pipeline::stages::orchestration::stage_assess` — `src/pipeline/stages/orchestration.rs:134` (pub)
- [ ] `pipeline::stages::orchestration::stage_report` — `src/pipeline/stages/orchestration.rs:151` (pub)
- [ ] `pipeline::stages::orchestration::run_impl_pipeline` — `src/pipeline/stages/orchestration.rs:168` (private)
- [ ] `pipeline::stages::orchestration::run_shadow_pipeline` — `src/pipeline/stages/orchestration.rs:187` (private)

### `pipeline::stages::shadow_stages`

- [ ] `pipeline::stages::shadow_stages::stage_build_shadow` — `src/pipeline/stages/shadow_stages.rs:23` (pub(crate))
- [ ] `pipeline::stages::shadow_stages::stage_inventory_shadow` — `src/pipeline/stages/shadow_stages.rs:76` (pub(crate))
- [ ] `pipeline::stages::shadow_stages::stage_extract_shadow` — `src/pipeline/stages/shadow_stages.rs:96` (pub(crate))
- [ ] `pipeline::stages::shadow_stages::stage_assess_shadow` — `src/pipeline/stages/shadow_stages.rs:114` (pub(crate))
- [ ] `pipeline::stages::shadow_stages::stage_report_shadow` — `src/pipeline/stages/shadow_stages.rs:200` (pub(crate))

### `pipeline::stages::summarize`

- [ ] `pipeline::stages::summarize::summarize_from_cache` — `src/pipeline/stages/summarize.rs:20` (pub)
- [ ] `pipeline::stages::summarize::stage_summarize` — `src/pipeline/stages/summarize.rs:41` (pub)

### `pipeline::ui::Default`

- [ ] `pipeline::ui::Default::default` — `src/pipeline/ui.rs:14` (private)

### `pipeline::ui::PipelineUi`

- [ ] `pipeline::ui::PipelineUi::new` — `src/pipeline/ui.rs:20` (pub)
- [ ] `pipeline::ui::PipelineUi::hidden` — `src/pipeline/ui.rs:27` (pub)
- [ ] `pipeline::ui::PipelineUi::begin_run` — `src/pipeline/ui.rs:34` (pub)
- [ ] `pipeline::ui::PipelineUi::begin_stage` — `src/pipeline/ui.rs:39` (pub)
- [ ] `pipeline::ui::PipelineUi::begin_target` — `src/pipeline/ui.rs:44` (pub)
- [ ] `pipeline::ui::PipelineUi::cache_hit` — `src/pipeline/ui.rs:52` (pub)
- [ ] `pipeline::ui::PipelineUi::cached` — `src/pipeline/ui.rs:61` (pub)
- [ ] `pipeline::ui::PipelineUi::wrote` — `src/pipeline/ui.rs:66` (pub)
- [ ] `pipeline::ui::PipelineUi::skipped` — `src/pipeline/ui.rs:74` (pub)
- [ ] `pipeline::ui::PipelineUi::spinner` — `src/pipeline/ui.rs:79` (pub)
- [ ] `pipeline::ui::PipelineUi::println` — `src/pipeline/ui.rs:91` (private)

### `report::checklist`

- [ ] `report::checklist::checklist_tier` — `src/report/checklist.rs:31` (private)
- [ ] `report::checklist::fmt_type_label` — `src/report/checklist.rs:62` (private)
- [ ] `report::checklist::our_trait_status` — `src/report/checklist.rs:81` (private)
- [ ] `report::checklist::write_section` — `src/report/checklist.rs:96` (private)

### `report::csv`

- [ ] `report::csv::trait_avail` — `src/report/csv.rs:44` (private)
- [ ] `report::csv::api_family` — `src/report/csv.rs:265` (private)
- [ ] `report::csv::impl_row_kind_order` — `src/report/csv.rs:278` (private)
- [ ] `report::csv::shadow_row_kind_order` — `src/report/csv.rs:288` (private)

### `shadow::matching`

- [ ] `shadow::matching::trait_impls_for_path` — `src/shadow/matching.rs:7` (pub(super))
- [ ] `shadow::matching::methods_for_path` — `src/shadow/matching.rs:38` (pub(super))
- [ ] `shadow::matching::counts_toward_shadow_coverage` — `src/shadow/matching.rs:82` (pub(super))
- [ ] `shadow::matching::normalize_name` — `src/shadow/matching.rs:86` (pub(super))
- [ ] `shadow::matching::to_snake_case` — `src/shadow/matching.rs:97` (private)
- [ ] `shadow::matching::find_drift_match` — `src/shadow/matching.rs:109` (pub(super))
- [ ] `shadow::matching::edit_distance` — `src/shadow/matching.rs:141` (private)

### `shadow::types::Display`

- [ ] `shadow::types::Display::fmt` — `src/shadow/types.rs:21` (private)

### `shadow::types::ShadowReport`

- [ ] `shadow::types::ShadowReport::summary` — `src/shadow/types.rs:121` (pub)

### `shadow::types::TypeMethodCoverage`

- [ ] `shadow::types::TypeMethodCoverage::upstream_count` — `src/shadow/types.rs:87` (pub)

### `shadow::verification`

- [ ] `shadow::verification::shadow_impl_status` — `src/shadow/verification.rs:11` (pub(super))
- [ ] `shadow::verification::shadow_can_be_direct` — `src/shadow/verification.rs:26` (pub(super))
- [ ] `shadow::verification::shadow_missing_external_traits` — `src/shadow/verification.rs:36` (pub(super))
- [ ] `shadow::verification::shadow_missing_our_traits` — `src/shadow/verification.rs:49` (pub(super))
- [ ] `shadow::verification::shadow_verification_gap` — `src/shadow/verification.rs:71` (pub(super))

### `summary`

- [ ] `summary::format_crate_list` — `src/summary.rs:397` (private)

### `testing::assertions`

- [ ] `testing::assertions::assert_stage_artifacts_exist` — `src/testing/assertions.rs:13` (pub)
- [ ] `testing::assertions::assert_build_artifact` — `src/testing/assertions.rs:87` (pub)
- [ ] `testing::assertions::assert_inventory_cache` — `src/testing/assertions.rs:105` (pub)
- [ ] `testing::assertions::assert_assessed_impl_report` — `src/testing/assertions.rs:125` (pub)
- [ ] `testing::assertions::assert_fingerprints_valid` — `src/testing/assertions.rs:137` (pub)

### `testing::collect_fixtures`

- [ ] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:14` (pub)
- [ ] `testing::collect_fixtures::foreign_reexport_rustdoc_crate` — `src/testing/collect_fixtures.rs:22` (pub)
- [ ] `testing::collect_fixtures::foreign_where_predicate_rustdoc_crate` — `src/testing/collect_fixtures.rs:127` (pub)
- [ ] `testing::collect_fixtures::same_crate_reexport_alias_rustdoc_crate` — `src/testing/collect_fixtures.rs:261` (pub)
- [ ] `testing::collect_fixtures::sealed_non_reachable_rustdoc_crate` — `src/testing/collect_fixtures.rs:395` (pub)
- [ ] `testing::collect_fixtures::trenchcoat_build_raw_rustdoc_crate` — `src/testing/collect_fixtures.rs:480` (pub)

### `testing::fixtures`

- [ ] `testing::fixtures::url_only_options` — `src/testing/fixtures.rs:232` (pub)
- [ ] `testing::fixtures::full_impl_fixture_options` — `src/testing/fixtures.rs:241` (pub)
- [ ] `testing::fixtures::fixture_root` — `src/testing/fixtures.rs:250` (private)
- [ ] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:254` (private)
- [ ] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:340` (private)

### `testing::fixtures::PipelineFixture`

- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:53` (pub)
- [ ] `testing::fixtures::PipelineFixture::workspace` — `src/testing/fixtures.rs:82` (pub)
- [ ] `testing::fixtures::PipelineFixture::cache_root` — `src/testing/fixtures.rs:86` (pub)
- [ ] `testing::fixtures::PipelineFixture::output_dir` — `src/testing/fixtures.rs:90` (pub)
- [ ] `testing::fixtures::PipelineFixture::ctx` — `src/testing/fixtures.rs:94` (pub)
- [ ] `testing::fixtures::PipelineFixture::cache` — `src/testing/fixtures.rs:98` (pub)
- [ ] `testing::fixtures::PipelineFixture::snapshots` — `src/testing/fixtures.rs:102` (pub)
- [ ] `testing::fixtures::PipelineFixture::ui` — `src/testing/fixtures.rs:106` (pub)
- [ ] `testing::fixtures::PipelineFixture::write_rustdoc` — `src/testing/fixtures.rs:110` (pub)
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:120` (pub)
- [ ] `testing::fixtures::PipelineFixture::seed_build` — `src/testing/fixtures.rs:146` (private)
- [ ] `testing::fixtures::PipelineFixture::prepare` — `src/testing/fixtures.rs:191` (pub)
- [ ] `testing::fixtures::PipelineFixture::build_inputs` — `src/testing/fixtures.rs:218` (pub)

### `trenchcoat`

- [ ] `trenchcoat::lookup_wrapper_coverage` — `src/trenchcoat.rs:34` (pub)
- [ ] `trenchcoat::missing_our_traits` — `src/trenchcoat.rs:69` (private)

