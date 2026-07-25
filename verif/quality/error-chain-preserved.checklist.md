# Error chain preserved checklist

_Generated: 2026-07-09_

**Items:** 682 (**565** propagation sites via `?`)

Foreign errors wrapped in a `source`-bearing type, carried by an umbrella `ErrorKind` payload, and propagated with `?` (directly or after chain-preserving `map_err`). These are **reference patterns** for error-chain preservation. Contrast with `foreign-error-types.checklist.md` (chain breaks).

## `elicit_doc`

### ERROR-CHAIN-FROM-BRIDGE-001

- [x] `error::sources` — `src/error/sources.rs:14` — foreign `std::io::Error` — `impl From<std::io::Error> for IoSource`
- [x] `error::sources` — `src/error/sources.rs:28` — foreign `std::fmt::Error` — `impl From<std::fmt::Error> for FmtSource`
- [x] `error::sources` — `src/error/sources.rs:42` — foreign `csv::Error` — `impl From<csv::Error> for CsvSource`
- [x] `error::sources` — `src/error/sources.rs:56` — foreign `serde_json::Error` — `impl From<serde_json::Error> for SerdeSource`
- [x] `error::sources` — `src/error/sources.rs:70` — foreign `serde_json::Error` — `impl From<serde_json::Error> for JsonSource`
- [x] `error::sources` — `src/error/sources.rs:93` — foreign `serde_json::Error` — `impl From<serde_json::Error> for RustdocParseSource`
- [x] `error::sources` — `src/error/sources.rs:127` — foreign `serde_json::Error` — `impl From<serde_json::Error> for ArtifactJsonSource`
- [x] `error::sources` — `src/error/sources.rs:170` — foreign `cargo_metadata::Error` — `impl From<cargo_metadata::Error> for CargoMetadataSource`
- [x] `error::sources` — `src/error/sources.rs:184` — foreign `syn::Error` — `impl From<syn::Error> for SynSource`
- [x] `error::wrapper` — `src/error/wrapper.rs:92` — foreign `std::io::Error` — `impl From<std::io::Error> for ElicitDocErrorKind`
- [x] `error::wrapper` — `src/error/wrapper.rs:108` — foreign `std::fmt::Error` — `impl From<std::fmt::Error> for ElicitDocErrorKind`
- [x] `error::wrapper` — `src/error/wrapper.rs:124` — foreign `csv::Error` — `impl From<csv::Error> for ElicitDocErrorKind`
- [x] `error::wrapper` — `src/error/wrapper.rs:140` — foreign `serde_json::Error` — `impl From<serde_json::Error> for ElicitDocErrorKind`
- [x] `error::wrapper` — `src/error/wrapper.rs:172` — foreign `cargo_metadata::Error` — `impl From<cargo_metadata::Error> for ElicitDocErrorKind`
- [x] `error::wrapper` — `src/error/wrapper.rs:188` — foreign `syn::Error` — `impl From<syn::Error> for ElicitDocErrorKind`
- [x] `error::wrapper` — `src/error/wrapper.rs:204` — foreign `std::io::Error` — `impl From<std::io::Error> for ElicitDocError`
- [x] `error::wrapper` — `src/error/wrapper.rs:220` — foreign `std::fmt::Error` — `impl From<std::fmt::Error> for ElicitDocError`
- [x] `error::wrapper` — `src/error/wrapper.rs:236` — foreign `csv::Error` — `impl From<csv::Error> for ElicitDocError`
- [x] `error::wrapper` — `src/error/wrapper.rs:252` — foreign `serde_json::Error` — `impl From<serde_json::Error> for ElicitDocError`
- [x] `error::wrapper` — `src/error/wrapper.rs:284` — foreign `cargo_metadata::Error` — `impl From<cargo_metadata::Error> for ElicitDocError`
- [x] `error::wrapper` — `src/error/wrapper.rs:300` — foreign `syn::Error` — `impl From<syn::Error> for ElicitDocError`

### ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001

- [x] `error::kind` — `src/error/kind.rs:39` — foreign `RustdocParseSource` — `enum ElicitDocErrorKind { RustdocParse(RustdocParseSource) }`
- [x] `error::kind` — `src/error/kind.rs:43` — foreign `CargoMetadataError` — `enum ElicitDocErrorKind { CargoMetadata(CargoMetadataError) }`
- [x] `error::kind` — `src/error/kind.rs:47` — foreign `IoSource` — `enum ElicitDocErrorKind { Io(IoSource) }`
- [x] `error::kind` — `src/error/kind.rs:51` — foreign `FmtSource` — `enum ElicitDocErrorKind { Fmt(FmtSource) }`
- [x] `error::kind` — `src/error/kind.rs:55` — foreign `CsvSource` — `enum ElicitDocErrorKind { Csv(CsvSource) }`
- [x] `error::kind` — `src/error/kind.rs:59` — foreign `SerdeSource` — `enum ElicitDocErrorKind { Serde(SerdeSource) }`
- [x] `error::kind` — `src/error/kind.rs:63` — foreign `SynSource` — `enum ElicitDocErrorKind { SynParse(SynSource) }`
- [x] `error::kind` — `src/error/kind.rs:75` — foreign `ArtifactError` — `enum ElicitDocErrorKind { Artifact(ArtifactError) }`

### ERROR-CHAIN-PRESERVED-QUESTION-MARK-001

- [x] `cli::own_root` — `src/cli.rs:24` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).exec(…)?`
- [x] `collect::cargo::run_cargo_rustdoc` — `src/collect/cargo.rs:86` — foreign `std::io::Error` — `cmd.status(…)?`
- [x] `collect::dep::run_dep_cargo_rustdoc` — `src/collect/dep.rs:178` — foreign `std::io::Error` — `cmd.status(…)?`
- [x] `collect::dep::resolve_resolved_dependency_package` — `src/collect/dep.rs:212` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:278` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:279` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:280` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:287` — foreign `std::io::Error` — `std::fs::copy(…)?`
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:292` — foreign `std::io::Error` — `update_cmd.status(…)?`
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:299` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `collect::dep::resolve_probe_package_spec` — `src/collect/dep.rs:374` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
- [x] `collect::dep::collect_member_dep_build_config` — `src/collect/dep.rs:410` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
- [x] `collect::dep::collect_dep_serde_features` — `src/collect/dep.rs:481` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).manifest_path(…).features(…).exec(…)?`
- [x] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:617` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
- [x] `collect::elicit_complete::collect_elicit_complete_paths` — `src/collect/elicit_complete.rs:36` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `collect::inventory::parse_rustdoc_json` — `src/collect/inventory.rs:15` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `collect::methods::collect_type_methods` — `src/collect/methods.rs:47` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `collect::methods::collect_trait_impl_map` — `src/collect/methods.rs:127` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `collect::prereqs::collect_trait_prereqs_for_inventory` — `src/collect/prereqs.rs:48` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:151` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `collect::proof_harness::collect_proof_harness` — `src/collect/proof_harness.rs:17` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:11` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `digest::write_inventory_digest` — `src/digest/mod.rs:59` — foreign `std::io::Error` — `snapshots.ensure_dirs(…)?`
- [x] `digest::write_inventory_digest` — `src/digest/mod.rs:61` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `digest::write_shadow_mirror_compare_digest` — `src/digest/mod.rs:86` — foreign `std::io::Error` — `snapshots.ensure_dirs(…)?`
- [x] `digest::write_shadow_mirror_compare_digest` — `src/digest/mod.rs:88` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `digest::write_trenchcoat_overlay_digest` — `src/digest/mod.rs:105` — foreign `std::io::Error` — `snapshots.ensure_dirs(…)?`
- [x] `digest::write_trenchcoat_overlay_digest` — `src/digest/mod.rs:107` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:238` — foreign `std::io::Error` — `snapshots.ensure_dirs(…)?`
- [x] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:241` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:244` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:248` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `digest::write_snapshot_index` — `src/digest/mod.rs:413` — foreign `std::io::Error` — `snapshots.ensure_dirs(…)?`
- [x] `digest::write_snapshot_index` — `src/digest/mod.rs:497` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `logging::init_file_logging` — `src/logging.rs:42` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:31` — foreign `std::io::Error` — `fs::create_dir_all(…)?`
- [x] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:34` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `pipeline::artifacts::read_json` — `src/pipeline/artifacts.rs:43` — foreign `std::io::Error` — `fs::read_to_string(…)?`
- [x] `pipeline::config::list_elicit_workspace_members` — `src/pipeline/config.rs:318` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).current_dir(…).exec(…)?`
- [x] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:272` — foreign `std::io::Error` — `fs::read_to_string(…)?`
- [x] `pipeline::fingerprint::persist_rustdoc_to_cache` — `src/pipeline/fingerprint.rs:298` — foreign `std::io::Error` — `fs::create_dir_all(…)?`
- [x] `pipeline::fingerprint::persist_rustdoc_to_cache` — `src/pipeline/fingerprint.rs:300` — foreign `std::io::Error` — `fs::copy(…)?`
- [x] `pipeline::fingerprint::resolve_dependency_identity` — `src/pipeline/fingerprint.rs:355` — foreign `std::io::Error` — `fs::read_to_string(…)?`
- [x] `pipeline::fingerprint::workspace_metadata` — `src/pipeline/fingerprint.rs:394` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
- [x] `pipeline::fingerprint::workspace_identity` — `src/pipeline/fingerprint.rs:407` — foreign `std::io::Error` — `fs::read(…)?`
- [x] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:421` — foreign `std::io::Error` — `fs::read_to_string(…)?`
- [x] `pipeline::fingerprint::hash_file_sha256` — `src/pipeline/fingerprint.rs:428` — foreign `std::io::Error` — `fs::read(…)?`
- [x] `pipeline::fingerprint::collect_rs_files` — `src/pipeline/fingerprint.rs:472` — foreign `std::io::Error` — `fs::read_dir(…)?`
- [x] `pipeline::layout::CacheLayout::ensure_dirs` — `src/pipeline/layout.rs:285` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `pipeline::snapshot::write_fingerprint_snapshot` — `src/pipeline/snapshot.rs:119` — foreign `std::io::Error` — `snapshots.ensure_dirs(…)?`
- [x] `pipeline::stages::build::rehydrate_manifest_builds` — `src/pipeline/stages/build.rs:189` — foreign `std::io::Error` — `std::fs::read_dir(…)?`
- [x] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:41` — foreign `std::io::Error` — `cache.ensure_dirs(…)?`
- [x] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:43` — foreign `std::io::Error` — `snapshots.ensure_dirs(…)?`
- [x] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:44` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `pipeline::stages::impl_stages::stage_extract_impl` — `src/pipeline/stages/impl_stages.rs:145` — foreign `std::io::Error` — `std::fs::remove_file(…)?`
- [x] `pipeline::stages::impl_stages::stage_extract_impl` — `src/pipeline/stages/impl_stages.rs:263` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:16` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:19` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:20` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:24` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:35` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:44` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:49` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:50` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:55` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:56` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:67` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:71` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:87` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:90` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:98` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:110` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:114` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:115` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:120` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:121` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:128` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:129` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:131` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:139` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:140` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:147` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::allows::scan::scan_rust_source` — `src/quality/allows/scan.rs:76` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::allows::scan::scan_rust_file` — `src/quality/allows/scan.rs:96` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:350` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:352` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:353` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:22` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:25` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:26` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:34` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::antipatterns::report::write_finding_row` — `src/quality/antipatterns/report.rs:44` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:62` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:75` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:76` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:81` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:83` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:85` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:97` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:106` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:125` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:128` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:134` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_documented_sections` — `src/quality/antipatterns/report.rs:144` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_documented_sections` — `src/quality/antipatterns/report.rs:148` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_documented_sections` — `src/quality/antipatterns/report.rs:154` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:165` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:169` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:170` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:175` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:176` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:182` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:186` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:188` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:194` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:195` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:201` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::antipatterns::scan::scan_rust_source` — `src/quality/antipatterns/scan.rs:73` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::antipatterns::scan::scan_rust_file` — `src/quality/antipatterns/scan.rs:94` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:411` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:413` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:414` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:168` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:172` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:173` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:178` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:179` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:187` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:188` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:192` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:194` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:206` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:209` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:210` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:211` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:212` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:222` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:234` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:238` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:239` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:244` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:245` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:252` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:253` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:257` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:259` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:272` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:274` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:16` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:19` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:20` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:34` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:48` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:57` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:62` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:63` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:68` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:69` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:80` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:84` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:100` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:108` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:113` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:115` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:127` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:131` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:132` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:137` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:138` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:150` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:154` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:156` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:162` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:163` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:174` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::derives::scan::scan_rust_source` — `src/quality/derives/scan.rs:75` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::derives::scan::scan_rust_file` — `src/quality/derives/scan.rs:94` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:671` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:673` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:674` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:22` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:25` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:26` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:46` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:66` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:78` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:82` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:83` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:91` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:113` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:142` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:153` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:156` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:165` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:168` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:170` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:172` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:185` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:189` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:190` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:195` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:201` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:211` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:218` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:220` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:222` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:224` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:225` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:229` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:235` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:248` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:18` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:21` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:22` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:34` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:46` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:58` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:68` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:69` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:74` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:78` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:90` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:94` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:110` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:114` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:120` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:132` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:136` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:137` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:142` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:143` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:150` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:151` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:153` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:159` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:160` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:166` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_chain::scan::scan_rust_source` — `src/quality/error_chain/scan.rs:73` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::error_chain::scan::scan_rust_file` — `src/quality/error_chain/scan.rs:94` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:684` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:686` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:687` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:21` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:24` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:25` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:37` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:49` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:61` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:66` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:67` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:72` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:73` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:85` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:89` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:105` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:108` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:117` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:129` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:133` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:134` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:139` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:140` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:153` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:157` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:162` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:175` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:176` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:188` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:200` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:203` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:204` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:219` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:234` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:246` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:261` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:262` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:267` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:268` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:284` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:288` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:307` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:316` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:319` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:328` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:341` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:345` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:346` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:351` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:352` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:359` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:363` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:365` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:371` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:372` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:378` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:390` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:393` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:394` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:410` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:426` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:438` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:448` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:449` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:454` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:455` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:473` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:476` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:486` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:489` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:501` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:505` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:506` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:511` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:512` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:518` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:522` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:524` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:530` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:531` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:537` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_sites::scan::scan_rust_source` — `src/quality/error_sites/scan.rs:75` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::error_sites::scan::scan_rust_file` — `src/quality/error_sites/scan.rs:95` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:435` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:437` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:438` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:448` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:450` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:451` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::instrument_apply::parse_tracing_instrument_checklist` — `src/quality/instrument_apply.rs:66` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::instrument_apply::run_quality_tracing_apply` — `src/quality/instrument_apply.rs:159` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::instrument_apply::run_quality_tracing_apply` — `src/quality/instrument_apply.rs:186` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::internal_error_chain::compliance::scan_compliance_rust_source` — `src/quality/internal_error_chain/compliance.rs:72` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::internal_error_chain::compliance::scan_compliance_rust_file` — `src/quality/internal_error_chain/compliance.rs:92` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:22` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:25` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:26` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:41` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:56` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:68` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:71` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:72` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:85` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:98` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:110` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:117` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:118` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:123` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:127` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:137` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:139` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:143` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:148` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:163` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:166` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:176` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:194` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:198` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:207` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:219` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:223` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:224` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:229` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:230` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:243` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:247` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:249` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:262` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:264` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::internal_error_chain::type_graph::scan_error_rust_source` — `src/quality/internal_error_chain/type_graph.rs:67` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::internal_error_chain::type_graph::scan_error_rust_file_raw` — `src/quality/internal_error_chain/type_graph.rs:95` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::internal_error_chain::type_graph::scan_error_rust_file_raw` — `src/quality/internal_error_chain/type_graph.rs:96` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:501` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:506` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:507` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:21` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:24` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:25` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:37` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:49` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:61` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:76` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:77` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:82` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:83` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:99` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:104` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:111` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::modularity::report::write_checklist_sections` — `src/quality/modularity/report.rs:130` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_checklist_sections` — `src/quality/modularity/report.rs:135` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_checklist_sections` — `src/quality/modularity/report.rs:138` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_checklist_sections` — `src/quality/modularity/report.rs:146` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:158` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:162` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:163` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:168` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:169` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:179` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:183` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:185` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:197` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:198` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:207` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::modularity::scan::scan_rust_source` — `src/quality/modularity/scan.rs:81` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::modularity::scan::scan_rust_file` — `src/quality/modularity/scan.rs:104` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::modularity::scan::write_modularity_scan_cache` — `src/quality/modularity/scan.rs:299` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::modularity::scan::write_modularity_scan_cache` — `src/quality/modularity/scan.rs:301` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::modularity::scan::write_modularity_scan_cache` — `src/quality/modularity/scan.rs:302` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:16` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:19` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:20` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:24` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:35` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:44` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:49` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:50` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:55` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:56` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:66` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:70` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:86` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:89` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:95` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:107` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:111` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:112` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:117` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:118` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:125` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:129` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:131` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:137` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:138` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:144` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::panics::scan::scan_rust_source` — `src/quality/panics/scan.rs:69` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::panics::scan::scan_rust_file` — `src/quality/panics/scan.rs:89` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:321` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:323` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:324` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:16` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:19` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:20` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:33` — foreign `csv::Error` — `writer.write_record(…)?`
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:45` — foreign `csv::Error` — `writer.flush(…)?`
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:57` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:62` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:63` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:68` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:69` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:78` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:82` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::report::write_gap_sections` — `src/quality/report.rs:97` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_gap_sections` — `src/quality/report.rs:99` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_gap_sections` — `src/quality/report.rs:103` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_gap_sections` — `src/quality/report.rs:109` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:129` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:133` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:134` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:139` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:140` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:146` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:150` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:152` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:158` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:159` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:165` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `quality::scan::scan_rust_source` — `src/quality/scan.rs:79` — foreign `syn::Error` — `syn::parse_file(…)?`
- [x] `quality::scan::scan_rust_file` — `src/quality/scan.rs:102` — foreign `std::io::Error` — `std::fs::read_to_string(…)?`
- [x] `quality::targets::workspace_metadata` — `src/quality/targets.rs:113` — foreign `cargo_metadata::Error` — `cargo_metadata::MetadataCommand::new(…).current_dir(…).exec(…)?`
- [x] `quality::targets::write_scan_cache` — `src/quality/targets.rs:165` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `quality::targets::write_scan_cache` — `src/quality/targets.rs:167` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `quality::targets::write_scan_cache` — `src/quality/targets.rs:168` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `report::checklist::write_impl_checklist_md` — `src/report/checklist.rs:137` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `report::checklist::write_impl_checklist_md` — `src/report/checklist.rs:304` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:340` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:780` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:62` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:65` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:67` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:133` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:175` — foreign `csv::Error` — `wtr.flush(…)?`
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:184` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:187` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:189` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:231` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:255` — foreign `csv::Error` — `wtr.flush(…)?`
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:304` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:307` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:309` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:330` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:351` — foreign `csv::Error` — `wtr.flush(…)?`
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:363` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:366` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:368` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:385` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:402` — foreign `csv::Error` — `wtr.flush(…)?`
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:414` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:417` — foreign `csv::Error` — `csv::Writer::from_path(…)?`
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:419` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:429` — foreign `csv::Error` — `wtr.write_record(…)?`
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:439` — foreign `csv::Error` — `wtr.flush(…)?`
- [x] `summary::write_summary_md` — `src/summary.rs:68` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:18` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:19` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `testing::fixtures::PipelineFixture::write_rustdoc` — `src/testing/fixtures.rs:120` — foreign `std::io::Error` — `fs::create_dir_all(…)?`
- [x] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:348` — foreign `serde_json::Error` — `serde_json::to_string_pretty(…)?`
- [x] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:349` — foreign `std::io::Error` — `fs::write(…)?`
- [x] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:361` — foreign `std::io::Error` — `fs::create_dir_all(…)?`
- [x] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:362` — foreign `std::io::Error` — `fs::read_dir(…)?`
- [x] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:368` — foreign `std::io::Error` — `fs::copy(…)?`

### ERROR-CHAIN-WRAPPER-SOURCE-001

- [x] `error::sources` — `src/error/sources.rs:11` — foreign `std::io::Error` — `struct IoSource { source: std::io::Error }`
- [x] `error::sources` — `src/error/sources.rs:25` — foreign `std::fmt::Error` — `struct FmtSource { source: std::fmt::Error }`
- [x] `error::sources` — `src/error/sources.rs:39` — foreign `csv::Error` — `struct CsvSource { source: csv::Error }`
- [x] `error::sources` — `src/error/sources.rs:53` — foreign `serde_json::Error` — `struct SerdeSource { source: serde_json::Error }`
- [x] `error::sources` — `src/error/sources.rs:67` — foreign `SerdeSource` — `struct JsonSource { source: SerdeSource }`
- [x] `error::sources` — `src/error/sources.rs:90` — foreign `JsonSource` — `struct RustdocParseSource { source: JsonSource }`
- [x] `error::sources` — `src/error/sources.rs:124` — foreign `JsonSource` — `struct ArtifactJsonSource { source: JsonSource }`
- [x] `error::sources` — `src/error/sources.rs:167` — foreign `cargo_metadata::Error` — `struct CargoMetadataSource { source: cargo_metadata::Error }`
- [x] `error::sources` — `src/error/sources.rs:181` — foreign `syn::Error` — `struct SynSource { source: syn::Error }`

## `elicit_gis`

### ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001

- [x] `types::fgdc` — `src/types/fgdc.rs:66` — foreign `Vec` — `enum FgdcTimePeriodKind { Multiple(Vec) }`
- [x] `types::fgdc` — `src/types/fgdc.rs:88` — foreign `Vec` — `enum FgdcDomainKind { Enumerated(Vec) }`
- [x] `types::fgdc` — `src/types/fgdc.rs:94` — foreign `FgdcRangeDomainInfo` — `enum FgdcDomainKind { Range(FgdcRangeDomainInfo) }`

### ERROR-CHAIN-WRAPPER-SOURCE-001

- [x] `contracts::render` — `src/contracts/render.rs:5042` — foreign `Established` — `struct RenderableTileLayerEvidence { source: Established }`
- [x] `types::render` — `src/types/render.rs:1193` — foreign `RenderRasterSourceDescriptor` — `struct RenderRasterSourceImageInfo { source: RenderRasterSourceDescriptor }`
- [x] `types::render` — `src/types/render.rs:1436` — foreign `RenderTerrainOverlaySource` — `struct RenderTerrainOverlayDescriptor { source: RenderTerrainOverlaySource }`
- [x] `types::render` — `src/types/render.rs:2262` — foreign `RenderImageBasedLightingSourceDescriptor` — `struct RenderImageBasedLightingDescriptor { source: RenderImageBasedLightingSourceDescriptor }`
- [x] `types::render` — `src/types/render.rs:2569` — foreign `RenderRasterSourceDescriptor` — `struct RenderRasterLayerDescriptor { source: RenderRasterSourceDescriptor }`
- [x] `types::render` — `src/types/render.rs:2594` — foreign `RenderTileSourceDescriptor` — `struct RenderTileLayerDescriptor { source: RenderTileSourceDescriptor }`
- [x] `types::render` — `src/types/render.rs:2617` — foreign `RenderRasterSourceDescriptor` — `struct RenderTerrainLayerDescriptor { source: RenderRasterSourceDescriptor }`

## `elicit_ratatui`

### ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001

- [x] `events` — `src/events.rs:109` — foreign `MouseButton` — `enum MouseEventKind { Down(MouseButton) }`
- [x] `events` — `src/events.rs:114` — foreign `MouseButton` — `enum MouseEventKind { Up(MouseButton) }`
- [x] `events` — `src/events.rs:119` — foreign `MouseButton` — `enum MouseEventKind { Drag(MouseButton) }`

## `elicit_redb`

### ERROR-CHAIN-FROM-BRIDGE-001

- [x] `error` — `src/error.rs:30` — foreign `redb::StorageError` — `impl From<redb::StorageError> for StorageError`
- [x] `error` — `src/error.rs:74` — foreign `redb::TableError` — `impl From<redb::TableError> for TableError`
- [x] `error` — `src/error.rs:114` — foreign `redb::DatabaseError` — `impl From<redb::DatabaseError> for DatabaseError`
- [x] `error` — `src/error.rs:141` — foreign `redb::SavepointError` — `impl From<redb::SavepointError> for SavepointError`
- [x] `error` — `src/error.rs:168` — foreign `redb::CompactionError` — `impl From<redb::CompactionError> for CompactionError`
- [x] `error` — `src/error.rs:190` — foreign `redb::SetDurabilityError` — `impl From<redb::SetDurabilityError> for SetDurabilityError`
- [x] `error` — `src/error.rs:213` — foreign `redb::TransactionError` — `impl From<redb::TransactionError> for TransactionError`
- [x] `error` — `src/error.rs:233` — foreign `redb::CommitError` — `impl From<redb::CommitError> for CommitError`

## `elicit_reqwest`

### ERROR-CHAIN-FROM-BRIDGE-001

- [x] `error` — `src/error.rs:221` — foreign `reqwest::Error` — `impl From<reqwest::Error> for Error`
- [x] `tls` — `src/tls.rs:331` — foreign `reqwest::tls::TlsInfo` — `impl From<reqwest::tls::TlsInfo> for TlsInfo`
- [x] `tls` — `src/tls.rs:371` — foreign `reqwest::tls::Version` — `impl From<reqwest::tls::Version> for TlsVersion`

## `elicit_server`

### ERROR-CHAIN-FROM-BRIDGE-001

- [x] `ledger::errors` — `src/ledger/errors.rs:126` — foreign `sqlx::Error` — `impl From<sqlx::Error> for ValidationError`
- [x] `ledger::errors` — `src/ledger/errors.rs:132` — foreign `sqlx::Error` — `impl From<sqlx::Error> for CommitError`

### ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001

- [x] `archive::types` — `src/archive/types.rs:976` — foreign `Vec` — `enum RowEditKind { Insert(Vec) }`
- [x] `archive::types` — `src/archive/types.rs:981` — foreign `Vec` — `enum RowEditKind { Delete(Vec) }`

## `elicit_temporal`

### ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001

- [x] `error` — `src/error.rs:13` — foreign `str` — `enum TemporalErrorKind { InvalidDescriptor(str) }`
- [x] `error` — `src/error.rs:16` — foreign `str` — `enum TemporalErrorKind { Unsupported(str) }`

## `elicit_ui`

### ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001

- [x] `errors` — `src/errors.rs:9` — foreign `ElementId` — `enum VerificationErrorKind { MissingLabel(ElementId) }`
- [x] `errors` — `src/errors.rs:13` — foreign `ElementId` — `enum VerificationErrorKind { EmptyLabel(ElementId) }`
- [x] `errors` — `src/errors.rs:43` — foreign `ElementId` — `enum VerificationErrorKind { NotKeyboardAccessible(ElementId) }`
- [x] `errors` — `src/errors.rs:51` — foreign `ElementId` — `enum VerificationErrorKind { NodeNotFound(ElementId) }`

### ERROR-CHAIN-PRESERVED-QUESTION-MARK-001

- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:241` — foreign `std::fmt::Error` — `write!(…)?`
- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:244` — foreign `std::fmt::Error` — `write!(…)?`
- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:246` — foreign `std::fmt::Error` — `write!(…)?`
- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:251` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:253` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `palette::ContrastReport::fmt` — `src/palette.rs:296` — foreign `std::fmt::Error` — `write!(…)?`
- [x] `palette::ContrastReport::fmt` — `src/palette.rs:302` — foreign `std::fmt::Error` — `write!(…)?`

## `elicit_uom`

### ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001

- [x] `error` — `src/error.rs:17` — foreign `Uuid` — `enum UomErrorKind { NotFound(Uuid) }`

## `elicit_wkb`

### ERROR-CHAIN-FROM-BRIDGE-001

- [x] `error` — `src/error.rs:35` — foreign `wkb::error::WkbError` — `impl From<wkb::error::WkbError> for WkbError`

## `elicitation`

### ERROR-CHAIN-FROM-BRIDGE-001

- [x] `datetime_chrono` — `src/datetime_chrono.rs:3755` — foreign `chrono::OutOfRangeError` — `impl From<chrono::OutOfRangeError> for OutOfRangeErrorWrap`
- [x] `datetime_chrono` — `src/datetime_chrono.rs:4087` — foreign `chrono::ParseError` — `impl From<chrono::ParseError> for ParseErrorWrap`
- [x] `datetime_chrono` — `src/datetime_chrono.rs:4298` — foreign `chrono::ParseMonthError` — `impl From<chrono::ParseMonthError> for ParseMonthErrorWrap`
- [x] `datetime_chrono` — `src/datetime_chrono.rs:4502` — foreign `chrono::ParseWeekdayError` — `impl From<chrono::ParseWeekdayError> for ParseWeekdayErrorWrap`
- [x] `emit_code` — `src/emit_code.rs:670` — foreign `std::io::Error` — `impl From<std::io::Error> for EmitError`
- [x] `error` — `src/error.rs:68` — foreign `serde_json::Error` — `impl From<serde_json::Error> for JsonError`
- [x] `error` — `src/error.rs:109` — foreign `url::ParseError` — `impl From<url::ParseError> for UrlError`
- [x] `error` — `src/error.rs:278` — foreign `rmcp::service::ServiceError` — `impl From<rmcp::service::ServiceError> for ServiceError`
- [x] `error` — `src/error.rs:319` — foreign `http::Error` — `impl From<http::Error> for HttpError`
- [x] `error` — `src/error.rs:445` — foreign `reqwest::Error` — `impl From<reqwest::Error> for ReqwestError`
- [x] `error` — `src/error.rs:548` — foreign `crate::verification::types::ValidationError` — `impl From<crate::verification::types::ValidationError> for ElicitError`
- [x] `error` — `src/error.rs:558` — foreign `rmcp::service::ElicitationError` — `impl From<rmcp::service::ElicitationError> for ElicitError`
- [x] `primitives::csv_types::byte_record` — `src/primitives/csv_types/byte_record.rs:42` — foreign `csv::ByteRecord` — `impl From<csv::ByteRecord> for CsvByteRecord`
- [x] `primitives::csv_types::error_kind` — `src/primitives/csv_types/error_kind.rs:44` — foreign `csv::ErrorKind` — `impl From<csv::ErrorKind> for CsvErrorKind`
- [x] `primitives::csv_types::error_kind` — `src/primitives/csv_types/error_kind.rs:67` — foreign `csv::Error` — `impl From<csv::Error> for CsvErrorKind`
- [x] `primitives::csv_types::position` — `src/primitives/csv_types/position.rs:24` — foreign `csv::Position` — `impl From<csv::Position> for CsvPosition`
- [x] `primitives::csv_types::quote_style` — `src/primitives/csv_types/quote_style.rs:26` — foreign `csv::QuoteStyle` — `impl From<csv::QuoteStyle> for CsvQuoteStyle`
- [x] `primitives::csv_types::string_record` — `src/primitives/csv_types/string_record.rs:41` — foreign `csv::StringRecord` — `impl From<csv::StringRecord> for CsvStringRecord`
- [x] `primitives::csv_types::terminator` — `src/primitives/csv_types/terminator.rs:25` — foreign `csv::Terminator` — `impl From<csv::Terminator> for CsvTerminator`
- [x] `primitives::csv_types::trim` — `src/primitives/csv_types/trim.rs:26` — foreign `csv::Trim` — `impl From<csv::Trim> for CsvTrim`
- [x] `primitives::http::cookie` — `src/primitives/http/cookie.rs:302` — foreign `reqwest::cookie::Cookie` — `impl From<reqwest::cookie::Cookie> for ReqwestCookie`
- [x] `primitives::http::redirect` — `src/primitives/http/redirect.rs:438` — foreign `reqwest::redirect::Attempt` — `impl From<reqwest::redirect::Attempt> for ReqwestRedirectAttempt`
- [x] `primitives::toml_types::de_error` — `src/primitives/toml_types/de_error.rs:21` — foreign `toml::de::Error` — `impl From<toml::de::Error> for TomlDeError`
- [x] `primitives::toml_types::ser_error` — `src/primitives/toml_types/ser_error.rs:21` — foreign `toml::ser::Error` — `impl From<toml::ser::Error> for TomlSerError`
- [x] `primitives::toml_types::value` — `src/primitives/toml_types/value.rs:37` — foreign `toml::Value` — `impl From<toml::Value> for TomlValue`

### ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001

- [x] `error` — `src/error.rs:121` — foreign `RmcpError` — `enum ElicitErrorKind { Rmcp(RmcpError) }`
- [x] `error` — `src/error.rs:126` — foreign `ServiceError` — `enum ElicitErrorKind { Service(ServiceError) }`
- [x] `error` — `src/error.rs:131` — foreign `JsonError` — `enum ElicitErrorKind { Json(JsonError) }`
- [x] `error` — `src/error.rs:136` — foreign `UrlError` — `enum ElicitErrorKind { Url(UrlError) }`
- [x] `error` — `src/error.rs:142` — foreign `HttpError` — `enum ElicitErrorKind { Http(HttpError) }`
- [x] `error` — `src/error.rs:148` — foreign `InvalidHeaderValueError` — `enum ElicitErrorKind { InvalidHeaderValue(InvalidHeaderValueError) }`
- [x] `error` — `src/error.rs:154` — foreign `InvalidHeaderNameError` — `enum ElicitErrorKind { InvalidHeaderName(InvalidHeaderNameError) }`
- [x] `error` — `src/error.rs:160` — foreign `ReqwestError` — `enum ElicitErrorKind { Reqwest(ReqwestError) }`
- [x] `error` — `src/error.rs:219` — foreign `usize` — `enum ElicitErrorKind { RecursionDepthExceeded(usize) }`
- [x] `primitives::csv_types::error_kind` — `src/primitives/csv_types/error_kind.rs:30` — foreign `usize` — `enum CsvErrorKind { Utf8(usize) }`
- [x] `primitives::tower_types::builder_types` — `src/primitives/tower_types/builder_types.rs:30` — foreign `usize` — `enum TowerLayerKind { ConcurrencyLimit(usize) }`
- [x] `primitives::tower_types::builder_types` — `src/primitives/tower_types/builder_types.rs:42` — foreign `u64` — `enum TowerLayerKind { Timeout(u64) }`
- [x] `primitives::tower_types::builder_types` — `src/primitives/tower_types/builder_types.rs:47` — foreign `usize` — `enum TowerLayerKind { Buffer(usize) }`

### ERROR-CHAIN-PRESERVED-QUESTION-MARK-001

- [x] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:315` — foreign `std::io::Error` — `std::fs::remove_file(…).with_context(…)?`
- [x] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:322` — foreign `std::io::Error` — `std::fs::read_to_string(…).with_context(…)?`
- [x] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:364` — foreign `std::io::Error` — `std::fs::write(…).with_context(…)?`
- [x] `cli::generate::proof_crate_gen::write_why3find_json` — `src/cli/generate/proof_crate_gen.rs:782` — foreign `std::io::Error` — `std::fs::write(…).with_context(…)?`
- [x] `cli::generate::proof_crate_gen::write_readme_if_absent` — `src/cli/generate/proof_crate_gen.rs:803` — foreign `std::io::Error` — `std::fs::write(…).with_context(…)?`
- [x] `cli::generate::proof_crate_gen::write_file` — `src/cli/generate/proof_crate_gen.rs:1066` — foreign `std::io::Error` — `std::fs::create_dir_all(…).with_context(…)?`
- [x] `cli::generate::proof_crate_gen::write_file` — `src/cli/generate/proof_crate_gen.rs:1068` — foreign `std::io::Error` — `std::fs::write(…).with_context(…)?`
- [x] `cli::handle_generate::emit_content` — `src/cli/mod.rs:749` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `cli::handle_generate::emit_content` — `src/cli/mod.rs:751` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `cli::handle_generate::emit_content` — `src/cli/mod.rs:775` — foreign `std::io::Error` — `std::io::stdout(…).write_all(…)?`
- [x] `cli::prove::find_package_dir` — `src/cli/prove.rs:583` — foreign `serde_json::Error` — `serde_json::from_slice(…).context(…)?`
- [x] `cli::prove::load_passed_harnesses` — `src/cli/prove.rs:621` — foreign `std::io::Error` — `fs::read_to_string(…).with_context(…)?`
- [x] `cli::prove::write_csv_header` — `src/cli/prove.rs:646` — foreign `std::io::Error` — `fs::File::create(…).with_context(…)?`
- [x] `cli::prove::write_csv_header` — `src/cli/prove.rs:648` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `cli::prove::append_csv_row` — `src/cli/prove.rs:660` — foreign `std::io::Error` — `fs::OpenOptions::new(…).append(…).open(…).with_context(…)?`
- [x] `cli::prove::append_csv_row` — `src/cli/prove.rs:668` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `cli::prove::run_verus_dir` — `src/cli/prove.rs:743` — foreign `std::io::Error` — `fs::read_dir(…).with_context(…)?`
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1064` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1065` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1067` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1069` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1071` — foreign `std::fmt::Error` — `writeln!(…)?`
- [x] `cli::prove::execute_with_progress` — `src/cli/prove.rs:1094` — foreign `std::io::Error` — `fs::OpenOptions::new(…).create(…).write(…).truncate(…).open(…).with_context(…)?`
- [x] `cli::prove::execute_timed` — `src/cli/prove.rs:1207` — foreign `std::io::Error` — `fs::OpenOptions::new(…).create(…).write(…).truncate(…).open(…).with_context(…)?`
- [x] `emit_code::BinaryScaffold::to_source` — `src/emit_code.rs:554` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:616` — foreign `std::io::Error` — `std::fs::create_dir_all(…)?`
- [x] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:620` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:623` — foreign `std::io::Error` — `std::fs::write(…)?`
- [x] `primitives::http::error::build_status_error` — `src/primitives/http/error.rs:17` — foreign `std::io::Error` — `http::Response::builder(…).status(…).url(…).body(…)?`
- [x] `primitives::http::response::Response::elicit` — `src/primitives/http/response.rs:86` — foreign `std::io::Error` — `http::Response::builder(…).status(…).url(…).body(…)?`
- [x] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:390` — foreign `csv::Error` — `writer.flush(…).context(…)?`
- [x] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:400` — foreign `csv::Error` — `writer.flush(…).context(…)?`
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:791` — foreign `std::io::Error` — `std::fs::OpenOptions::new(…).create(…).append(…).open(…).with_context(…)?`
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:860` — foreign `csv::Error` — `module_writer.flush(…).context(…)?`
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:869` — foreign `csv::Error` — `goals_writer.flush(…).context(…)?`
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:881` — foreign `csv::Error` — `module_writer.flush(…).context(…)?`
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:884` — foreign `csv::Error` — `goals_writer.flush(…).context(…)?`
- [x] `verification::runner::run_all` — `src/verification/runner.rs:994` — foreign `csv::Error` — `writer.flush(…).context(…)?`
- [x] `verification::verus_runner::parse_verus_json_for_proof` — `src/verification/verus_runner.rs:680` — foreign `serde_json::Error` — `serde_json::from_str(…).context(…)?`
- [x] `verification::verus_runner::run_all_proofs` — `src/verification/verus_runner.rs:786` — foreign `csv::Error` — `writer.flush(…)?`

### ERROR-CHAIN-WRAPPER-SOURCE-001

- [x] `error` — `src/error.rs:81` — foreign `Option` — `struct UrlError { source: Option }`
- [x] `error` — `src/error.rs:291` — foreign `Option` — `struct HttpError { source: Option }`
- [x] `error` — `src/error.rs:333` — foreign `Option` — `struct InvalidHeaderValueError { source: Option }`
- [x] `error` — `src/error.rs:375` — foreign `Option` — `struct InvalidHeaderNameError { source: Option }`
- [x] `error` — `src/error.rs:417` — foreign `Option` — `struct ReqwestError { source: Option }`

## `elicitation_derive`

### ERROR-CHAIN-PRESERVED-QUESTION-MARK-001

- [x] `derive_elicit_plugin::expand_inner` — `src/derive_elicit_plugin.rs:29` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:76` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `elicit_tool::expand_inner` — `src/elicit_tool.rs:239` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `elicit_tool::expand_inner` — `src/elicit_tool.rs:240` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `formal_method::expand` — `src/formal_method.rs:338` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `formal_method::expand` — `src/formal_method.rs:339` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `rand_contract_parser::parse_rand_meta` — `src/rand_contract_parser.rs:51` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `trait_reflection::expand` — `src/trait_reflection/mod.rs:118` — foreign `syn::Error` — `syn::parse2(…)?`
- [x] `trait_reflection::expand` — `src/trait_reflection/mod.rs:130` — foreign `syn::Error` — `syn::parse2(…)?`

