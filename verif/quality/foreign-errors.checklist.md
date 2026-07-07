# Foreign error candidates checklist

_Generated: 2026-07-07_

**Open items:** 541

Derived from Phase 2 partition of error sites. Rows classified **other** (std / third-party before conversion) or **edge** (unresolved callee) form the pool for foreign-error typing. Resolution strategies are out of scope.

## `elicit_doc`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `collect::cargo::run_cargo_rustdoc` — `src/collect/cargo.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `cmd.status(…)`
- [ ] `collect::dep::run_dep_cargo_rustdoc` — `src/collect/dep.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `cmd.status(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `update_cmd.status(…)`
- [ ] `collect::inventory::build_inventory_item_with_path` — `src/collect/inventory.rs:358` — `ERROR-SITE-MAP-ERR` — source `builder.build(…)`
- [ ] `collect::inventory::collect_public_module_paths` — `src/collect/inventory.rs:392` — `ERROR-SITE-QUESTION-MARK` — source `krate.index.get(…)`
- [ ] `collect::proof_harness::extract_turbofish_arg` — `src/collect/proof_harness.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `line.find(…)`
- [ ] `collect::proof_harness::extract_kani_contains` — `src/collect/proof_harness.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `line.find(…)`
- [ ] `digest::write_inventory_digest` — `src/digest/mod.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::write_shadow_mirror_compare_digest` — `src/digest/mod.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::write_trenchcoat_overlay_digest` — `src/digest/mod.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:235` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::write_snapshot_index` — `src/digest/mod.rs:409` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::shadow_compare::find_mirror_match` — `src/digest/shadow_compare.rs:103` — `ERROR-SITE-QUESTION-MARK` — source `shadow_by_name.get(…)`
- [ ] `digest::shadow_compare::count_bare_name_kind_mismatches` — `src/digest/shadow_compare.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `shadow_kinds.get(…)`
- [ ] `gaps::impl::classify_impl_gap` — `src/gaps/impl.rs:401` — `ERROR-SITE-QUESTION-MARK` — source `assessment.primary_gap_kind(…).clone(…)`
- [ ] `pipeline::fingerprint::DocFingerprint::matches_inputs_and_doc` — `src/pipeline/fingerprint.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `inputs.fingerprint_hash(…)`
- [ ] `pipeline::fingerprint::fingerprint_rustdoc_json` — `src/pipeline/fingerprint.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `inputs.fingerprint_hash(…)`
- [ ] `pipeline::fingerprint::validate_build_cache` — `src/pipeline/fingerprint.rs:172` — `ERROR-SITE-MATCH-ERR` — source `inputs.fingerprint_hash(…)`
- [ ] `pipeline::snapshot::write_fingerprint_snapshot` — `src/pipeline/snapshot.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `pipeline::stages::build::build_record` — `src/pipeline/stages/build.rs:193` — `ERROR-SITE-MAP-ERR` — source `builder.build(…)`
- [ ] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `cache.ensure_dirs(…)`
- [ ] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `pipeline::stages::orchestration::stage_build` — `src/pipeline/stages/orchestration.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `ctx.persist_manifest(…)`
- [ ] `pipeline::stages::orchestration::stage_inventory` — `src/pipeline/stages/orchestration.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `ctx.persist_manifest(…)`
- [ ] `pipeline::stages::orchestration::run_impl_pipeline` — `src/pipeline/stages/orchestration.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `ctx.persist_manifest(…)`
- [ ] `pipeline::stages::orchestration::run_shadow_pipeline` — `src/pipeline/stages/orchestration.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `ctx.persist_manifest(…)`
- [ ] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::antipatterns::scan::box_dyn_error_trait_object` — `src/quality/antipatterns/scan.rs:216` — `ERROR-SITE-QUESTION-MARK` — source `path.segments.last(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_chain::scan::preserved_map_err_conversion` — `src/quality/error_chain/scan.rs:407` — `ERROR-SITE-QUESTION-MARK` — source `call.args.first(…)`
- [ ] `quality::error_chain::scan::extract_from_source_type` — `src/quality/error_chain/scan.rs:421` — `ERROR-SITE-QUESTION-MARK` — source `trait_path.segments.last(…)`
- [ ] `quality::error_chain::scan::extract_from_source_type` — `src/quality/error_chain/scan.rs:428` — `ERROR-SITE-QUESTION-MARK` — source `args.args.first(…)`
- [ ] `quality::error_sites::partition::extract_path_root` — `src/quality/error_sites/partition.rs:240` — `ERROR-SITE-QUESTION-MARK` — source `source.split(…).next(…)`
- [ ] `quality::error_sites::partition::extract_path_root` — `src/quality/error_sites/partition.rs:241` — `ERROR-SITE-QUESTION-MARK` — source `before_paren.split(…).next(…)`
- [ ] `quality::error_sites::partition::extract_path_root` — `src/quality/error_sites/partition.rs:242` — `ERROR-SITE-QUESTION-MARK` — source `path_prefix.find(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:234` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:407` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:423` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:439` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::internal_error_chain::type_graph::extract_source_return_type` — `src/quality/internal_error_chain/type_graph.rs:402` — `ERROR-SITE-QUESTION-MARK` — source `method.block.stmts.first(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::panics::scan::macro_panic_kind` — `src/quality/panics/scan.rs:256` — `ERROR-SITE-QUESTION-MARK` — source `path.segments.last(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:174` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:230` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:254` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:305` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:326` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:347` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:364` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:381` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:398` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:415` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:425` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:435` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `shadow::matching::trait_impls_for_path` — `src/shadow/matching.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `key.split(…).last(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `self.write_rustdoc(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `self.write_rustdoc(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `self.seed_build(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `self.seed_build(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_build` — `src/testing/fixtures.rs:172` — `ERROR-SITE-MAP-ERR` — source `artifact_builder.build(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_build` — `src/testing/fixtures.rs:189` — `ERROR-SITE-MAP-ERR` — source `record_builder.build(…)`
- [ ] `testing::fixtures::PipelineFixture::prepare` — `src/testing/fixtures.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `self.seed_url_impl_builds(…)`

#### `opaque`

- [ ] `cli::run` — `src/cli.rs:445` — `ERROR-SITE-IF-LET-ERR` — source `…`

#### `unknown-return`

- [ ] `quality::scan::scan_rust_source` — `src/quality/scan.rs:84` — `ERROR-SITE-RETURN-ERR` — source `error`

### ERROR-ORIGIN-OTHER

#### `ArtifactJsonSource`

- [ ] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `ArtifactJsonSource::to_pretty_string(…)`
- [ ] `pipeline::artifacts::read_json` — `src/pipeline/artifacts.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `ArtifactJsonSource::from_json_str(…)`
- [ ] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:281` — `ERROR-SITE-QUESTION-MARK` — source `ArtifactJsonSource::from_json_str(…)`

#### `BuildArtifactBuilder`

- [ ] `pipeline::stages::build::build_member` — `src/pipeline/stages/build.rs:49` — `ERROR-SITE-MAP-ERR` — source `BuildArtifactBuilder::default(…).cache_key(…).crate_name(…).build_kind(……`
- [ ] `pipeline::stages::build::build_member` — `src/pipeline/stages/build.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `BuildArtifactBuilder::default(…).cache_key(…).crate_name(…).build_kind(……`
- [ ] `pipeline::stages::build::build_member_dep` — `src/pipeline/stages/build.rs:131` — `ERROR-SITE-MAP-ERR` — source `BuildArtifactBuilder::default(…).cache_key(…).crate_name(…).build_kind(……`
- [ ] `pipeline::stages::build::build_member_dep` — `src/pipeline/stages/build.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `BuildArtifactBuilder::default(…).cache_key(…).crate_name(…).build_kind(……`

#### `FunctionRecordBuilder`

- [ ] `quality::scan::FileScanVisitor::record_fn` — `src/quality/scan.rs:166` — `ERROR-SITE-MATCH-ERR` — source `FunctionRecordBuilder::default(…).crate_name(…).qualified_name(…).kind(……`

#### `PipelineContext`

- [ ] `cli::run` — `src/cli.rs:261` — `ERROR-SITE-QUESTION-MARK` — source `PipelineContext::new(…)`
- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `PipelineContext::new(…)`

#### `RustdocParseSource`

- [ ] `collect::elicit_complete::collect_elicit_complete_paths` — `src/collect/elicit_complete.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `RustdocParseSource::parse_crate_json(…)`
- [ ] `collect::inventory::parse_rustdoc_json` — `src/collect/inventory.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `RustdocParseSource::parse_crate_json(…)`
- [ ] `collect::methods::collect_type_methods` — `src/collect/methods.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `RustdocParseSource::parse_crate_json(…)`
- [ ] `collect::methods::collect_trait_impl_map` — `src/collect/methods.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `RustdocParseSource::parse_crate_json(…)`
- [ ] `collect::prereqs::collect_trait_prereqs_for_inventory` — `src/collect/prereqs.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `RustdocParseSource::parse_crate_json(…)`
- [ ] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `RustdocParseSource::parse_crate_json(…)`
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:10` — `ERROR-SITE-QUESTION-MARK` — source `RustdocParseSource::parse_crate_json(…)`
- [ ] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:419` — `ERROR-SITE-QUESTION-MARK` — source `RustdocParseSource::parse_crate_json(…)`

#### `TypeFeatureProbeBuilder`

- [ ] `pipeline::stages::extract_stage::build_type_feature_probes` — `src/pipeline/stages/extract_stage.rs:142` — `ERROR-SITE-MAP-ERR` — source `TypeFeatureProbeBuilder::default(…).feature_crate(…).candidate_unlock_fe…`
- [ ] `pipeline::stages::extract_stage::build_type_feature_probes` — `src/pipeline/stages/extract_stage.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `TypeFeatureProbeBuilder::default(…).feature_crate(…).candidate_unlock_fe…`
- [ ] `pipeline::stages::extract_stage::build_type_feature_probes` — `src/pipeline/stages/extract_stage.rs:150` — `ERROR-SITE-MAP-ERR` — source `TypeFeatureProbeBuilder::default(…).feature_crate(…).candidate_unlock_fe…`
- [ ] `pipeline::stages::extract_stage::build_type_feature_probes` — `src/pipeline/stages/extract_stage.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `TypeFeatureProbeBuilder::default(…).feature_crate(…).candidate_unlock_fe…`

#### `boundary`

- [ ] `main` — `src/main.rs:6` — `ERROR-SITE-IF-LET-ERR` — source `boundary::run(…)`

#### `cargo_metadata`

- [ ] `cli::own_root` — `src/cli.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).exec(…)`
- [ ] `collect::dep::resolve_resolved_dependency_package` — `src/collect/dep.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `collect::dep::resolve_probe_package_spec` — `src/collect/dep.rs:366` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `collect::dep::collect_member_dep_build_config` — `src/collect/dep.rs:402` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `collect::dep::collect_dep_serde_features` — `src/collect/dep.rs:473` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).features(…).exe…`
- [ ] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:608` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `pipeline::config::list_elicit_workspace_members` — `src/pipeline/config.rs:315` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).current_dir(…).exec(…)`
- [ ] `pipeline::fingerprint::workspace_metadata` — `src/pipeline/fingerprint.rs:393` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `quality::targets::workspace_metadata` — `src/quality/targets.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).current_dir(…).exec(…)`

#### `csv`

- [ ] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:19` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:406` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:19` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:186` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:303` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:362` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:413` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`

#### `fs`

- [ ] `digest::write_inventory_digest` — `src/digest/mod.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::write_shadow_mirror_compare_digest` — `src/digest/mod.rs:88` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::write_trenchcoat_overlay_digest` — `src/digest/mod.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:238` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:241` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:245` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::write_snapshot_index` — `src/digest/mod.rs:493` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `fs::create_dir_all(…)`
- [ ] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `pipeline::artifacts::read_json` — `src/pipeline/artifacts.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…)`
- [ ] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:277` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…)`
- [ ] `pipeline::fingerprint::persist_rustdoc_to_cache` — `src/pipeline/fingerprint.rs:302` — `ERROR-SITE-QUESTION-MARK` — source `fs::create_dir_all(…)`
- [ ] `pipeline::fingerprint::persist_rustdoc_to_cache` — `src/pipeline/fingerprint.rs:304` — `ERROR-SITE-QUESTION-MARK` — source `fs::copy(…)`
- [ ] `pipeline::fingerprint::resolve_dependency_identity` — `src/pipeline/fingerprint.rs:356` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…)`
- [ ] `pipeline::fingerprint::workspace_identity` — `src/pipeline/fingerprint.rs:405` — `ERROR-SITE-QUESTION-MARK` — source `fs::read(…)`
- [ ] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:418` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…)`
- [ ] `pipeline::fingerprint::hash_file_sha256` — `src/pipeline/fingerprint.rs:424` — `ERROR-SITE-QUESTION-MARK` — source `fs::read(…)`
- [ ] `pipeline::fingerprint::hash_src_tree` — `src/pipeline/fingerprint.rs:455` — `ERROR-SITE-QUESTION-MARK` — source `fs::read(…).ok(…)`
- [ ] `pipeline::fingerprint::collect_rs_files` — `src/pipeline/fingerprint.rs:466` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_dir(…)`
- [ ] `testing::fixtures::PipelineFixture::write_rustdoc` — `src/testing/fixtures.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `fs::create_dir_all(…)`
- [ ] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:338` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:349` — `ERROR-SITE-QUESTION-MARK` — source `fs::create_dir_all(…)`
- [ ] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:350` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_dir(…)`
- [ ] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:356` — `ERROR-SITE-QUESTION-MARK` — source `fs::copy(…)`

#### `serde_json`

- [ ] `error::sources::RustdocParseSource::parse_crate_json` — `src/error/sources.rs:123` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_str(…)`
- [ ] `error::sources::ArtifactJsonSource::to_pretty_string` — `src/error/sources.rs:157` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `error::sources::ArtifactJsonSource::from_json_str` — `src/error/sources.rs:166` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_str(…)`
- [ ] `pipeline::fingerprint::hash_json_value` — `src/pipeline/fingerprint.rs:435` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string(…)`
- [ ] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:352` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:666` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:687` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:431` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:444` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::exceptions::load_quality_exceptions` — `src/quality/exceptions.rs:101` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_slice(…)`
- [ ] `quality::exceptions::load_derive_exceptions` — `src/quality/exceptions.rs:128` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_slice(…)`
- [ ] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:507` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:321` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::targets::write_scan_cache` — `src/quality/targets.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `skip_list::load_skip_map` — `src/skip_list.rs:45` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_slice(…)`
- [ ] `skip_list::load_method_skip_map` — `src/skip_list.rs:103` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_slice(…)`
- [ ] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`
- [ ] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:337` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::to_string_pretty(…)`

#### `std`

- [ ] `collect::cargo::resolve_nightly_cargo_binary` — `src/collect/cargo.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `std::env::var_os(…).map(…).or_else(…)`
- [ ] `collect::cargo::resolve_nightly_cargo_binary` — `src/collect/cargo.rs:39` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_dir(…).ok(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:275` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:276` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:283` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::copy(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:295` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `collect::elicit_complete::collect_elicit_complete_paths` — `src/collect/elicit_complete.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::inventory::parse_rustdoc_json` — `src/collect/inventory.rs:15` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::methods::collect_type_methods` — `src/collect/methods.rs:47` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::methods::collect_trait_impl_map` — `src/collect/methods.rs:127` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::prereqs::collect_trait_prereqs_for_inventory` — `src/collect/prereqs.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::proof_harness::collect_proof_harness` — `src/collect/proof_harness.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:9` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `logging::init_file_logging` — `src/logging.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `pipeline::layout::CacheLayout::ensure_dirs` — `src/pipeline/layout.rs:267` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `pipeline::stages::build::rehydrate_manifest_builds` — `src/pipeline/stages/build.rs:237` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_dir(…)`
- [ ] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:114` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:115` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::allows::scan::scan_rust_file` — `src/quality/allows/scan.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:350` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:353` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:124` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:130` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::antipatterns::scan::scan_rust_file` — `src/quality/antipatterns/scan.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:314` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:317` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:173` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:174` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:179` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:180` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:189` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:193` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:207` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:211` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:212` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:213` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:18` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:112` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:127` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_exception_sections` — `src/quality/derives/report.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_exception_sections` — `src/quality/derives/report.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_exception_sections` — `src/quality/derives/report.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:164` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:170` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:171` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:187` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:189` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:213` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::derives::scan::scan_rust_file` — `src/quality/derives/scan.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:664` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:667` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:156` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:168` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:170` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:172` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:185` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:189` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:190` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:211` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:220` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:229` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:235` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:248` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:18` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:93` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:148` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:158` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:170` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:178` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_chain::scan::scan_rust_file` — `src/quality/error_chain/scan.rs:92` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:682` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:688` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:134` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:175` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:176` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:246` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:261` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:262` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:267` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:268` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:284` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:328` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:341` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:345` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:346` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:351` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:352` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:363` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:367` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:369` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:380` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:381` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:391` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:403` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:451` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:461` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:462` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:467` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:468` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:486` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:489` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:499` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:502` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:514` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:518` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:519` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:525` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:532` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:536` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:538` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:546` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:547` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:554` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::scan::scan_rust_file` — `src/quality/error_sites/scan.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:429` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:432` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:442` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:445` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::exceptions::load_quality_exceptions` — `src/quality/exceptions.rs:93` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read(…)`
- [ ] `quality::exceptions::load_derive_exceptions` — `src/quality/exceptions.rs:120` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read(…)`
- [ ] `quality::internal_error_chain::compliance::scan_compliance_rust_file` — `src/quality/internal_error_chain/compliance.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:124` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:145` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:154` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:172` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:182` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:213` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:229` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:230` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:235` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:236` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:249` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:253` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:255` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:268` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:270` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::internal_error_chain::type_graph::scan_error_rust_file_raw` — `src/quality/internal_error_chain/type_graph.rs:92` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:502` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:508` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:18` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_exception_sections` — `src/quality/panics/report.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_exception_sections` — `src/quality/panics/report.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_exception_sections` — `src/quality/panics/report.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:148` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:154` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:167` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:171` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:173` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:186` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:187` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:199` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::panics::scan::scan_rust_file` — `src/quality/panics/scan.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:322` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::report::write_gap_sections` — `src/quality/report.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_gap_sections` — `src/quality/report.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_gap_sections` — `src/quality/report.rs:103` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_gap_sections` — `src/quality/report.rs:111` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:135` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:155` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:167` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:168` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::scan::scan_rust_file` — `src/quality/scan.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::targets::write_scan_cache` — `src/quality/targets.rs:148` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::targets::write_scan_cache` — `src/quality/targets.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `report::checklist::write_impl_checklist_md` — `src/report/checklist.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::checklist::write_impl_checklist_md` — `src/report/checklist.rs:301` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:337` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:777` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:300` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:359` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:410` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `skip_list::load_skip_map` — `src/skip_list.rs:38` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read(…)`
- [ ] `skip_list::load_method_skip_map` — `src/skip_list.rs:96` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read(…)`
- [ ] `summary::write_summary_md` — `src/summary.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`

#### `super`

- [ ] `quality::internal_error_chain::type_graph::scan_crate_internal_error_chain` — `src/quality/internal_error_chain/type_graph.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `super::compliance::scan_crate_internal_error_compliance(…)`

#### `syn`

- [ ] `quality::allows::scan::scan_rust_source` — `src/quality/allows/scan.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::antipatterns::scan::scan_rust_source` — `src/quality/antipatterns/scan.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::derives::scan::scan_rust_source` — `src/quality/derives/scan.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::error_chain::scan::scan_rust_source` — `src/quality/error_chain/scan.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::error_sites::scan::scan_rust_source` — `src/quality/error_sites/scan.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::internal_error_chain::compliance::scan_compliance_rust_source` — `src/quality/internal_error_chain/compliance.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::internal_error_chain::type_graph::scan_error_rust_source` — `src/quality/internal_error_chain/type_graph.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::internal_error_chain::type_graph::scan_error_rust_file_raw` — `src/quality/internal_error_chain/type_graph.rs:93` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::panics::scan::scan_rust_source` — `src/quality/panics/scan.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::scan::scan_rust_source` — `src/quality/scan.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`

#### `tempfile`

- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `tempfile::tempdir(…)`
- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `tempfile::tempdir(…)`
- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `tempfile::tempdir(…)`
- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `tempfile::tempdir(…)`

