# Foreign error types checklist (chain breaks)

_Generated: 2026-07-06_

**Chain breaks:** 97

Sites where a std / third-party `Result` error is converted via `.map_err(…)` — the point where error-chain preservation is lost. Grouped by inferred foreign type. Full inferred inventory (including non-chain-break sites) is in `foreign-error-types.csv`. Resolution strategies live in `foreign-error-attenuation.*`.

## `csv::Error`

- [ ] `tui_communicator::tui_read_text` — `src/tui_communicator.rs:292` — `ERROR-SITE-MAP-ERR` — source `stdout.flush(…)` — rule `FOREIGN-ERROR-TYPE-CSV-METHOD-001`
- [ ] `tui_communicator::tui_read_select` — `src/tui_communicator.rs:384` — `ERROR-SITE-MAP-ERR` — source `stdout.flush(…)` — rule `FOREIGN-ERROR-TYPE-CSV-METHOD-001`

## `serde_json::Error`

- [ ] `date_time_registry::chrono_utc_create` — `src/date_time_registry.rs:130` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `naive_date_iter::chrono_date_iter_iter_days` — `src/naive_date_iter.rs:149` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `naive_date_iter::chrono_date_iter_iter_weeks` — `src/naive_date_iter.rs:177` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `naive_date_registry::chrono_date_create` — `src/naive_date_registry.rs:128` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `naive_date_time_registry::chrono_dt_create` — `src/naive_date_time_registry.rs:134` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `naive_time_registry::chrono_time_create` — `src/naive_time_registry.rs:128` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `strftime_registry::chrono_strftime_create` — `src/strftime_registry.rs:106` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `strftime_registry::chrono_strftime_next` — `src/strftime_registry.rs:128` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::elicit_complete::collect_elicit_complete_paths` — `src/collect/elicit_complete.rs:39` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::inventory::parse_rustdoc_json` — `src/collect/inventory.rs:18` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::methods::collect_type_methods` — `src/collect/methods.rs:49` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::methods::collect_trait_impl_map` — `src/collect/methods.rs:130` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::prereqs::collect_trait_prereqs_for_inventory` — `src/collect/prereqs.rs:50` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:152` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:11` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:33` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `pipeline::artifacts::read_json` — `src/pipeline/artifacts.rs:44` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:268` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:407` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:318` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:673` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:686` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:437` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:450` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:506` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:323` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::targets::write_scan_cache` — `src/quality/targets.rs:149` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:17` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:329` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `runtime::context_list` — `src/runtime.rs:224` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `runtime::context_run_frame` — `src/runtime.rs:306` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::boolean_ops_plugin::wrap_multipolygon` — `src/workflow/boolean_ops_plugin.rs:105` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::calculations_plugin::polygon_centroid` — `src/workflow/calculations_plugin.rs:112` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::calculations_plugin::linestring_centroid` — `src/workflow/calculations_plugin.rs:134` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::calculations_plugin::multipoint_centroid` — `src/workflow/calculations_plugin.rs:156` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::calculations_plugin::multipolygon_centroid` — `src/workflow/calculations_plugin.rs:179` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::calculations_plugin::polygon_bounding_rect` — `src/workflow/calculations_plugin.rs:201` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::calculations_plugin::linestring_bounding_rect` — `src/workflow/calculations_plugin.rs:225` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::calculations_plugin::multipoint_bounding_rect` — `src/workflow/calculations_plugin.rs:249` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::workflow_plugin::line_interpolate_point` — `src/workflow/workflow_plugin.rs:168` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `workflow::workflow_plugin::polygon_interior_point` — `src/workflow/workflow_plugin.rs:306` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `helpers::json_number` — `src/helpers.rs:56` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `code::ok_json` — `src/code.rs:32` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `reactive::ok_json` — `src/reactive.rs:27` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `backend::encode_value` — `src/backend.rs:75` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `backend::decode_value` — `src/backend.rs:79` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `response::Response::json` — `src/response.rs:263` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_slice(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `factory::serialize_success` — `src/factory.rs:417` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `trait_factories::T::to_json` — `src/trait_factories.rs:49` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `trait_factories::T::from_json` — `src/trait_factories.rs:66` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `archive::types::ExplainPlan::parse_explain_output` — `src/archive/types.rs:711` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `fetch_and_parse::fetch_and_extract` — `src/fetch_and_parse.rs:82` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `fetch_and_parse::fetch_and_validate` — `src/fetch_and_parse.rs:108` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `runtime::runtime_inspect_flavor` — `src/runtime.rs:311` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `datetime_tools::datetime_to_string` — `src/datetime_tools.rs:321` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `parse_tools::value_to_string` — `src/parse_tools.rs:56` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `value_tools::toml_value_from_json` — `src/value_tools.rs:51` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `code::ok_json` — `src/code.rs:29` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quantity::ok_json` — `src/quantity.rs:31` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `dynamic::DynamicToolRegistry::register_convert` — `src/dynamic/mod.rs:251` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `elicit_json::T::elicit_json` — `src/elicit_json.rs:57` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `primitives::geojson_types::id::GeoJsonId::elicit` — `src/primitives/geojson_types/id.rs:69` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `primitives::tower_types::builder_types::TowerLayerKind::elicit` — `src/primitives/tower_types/builder_types.rs:140` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`

## `std::io::Error`

- [ ] `dataframe::df_read_parquet` — `src/dataframe.rs:387` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::open(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `dataframe::df_read_json` — `src/dataframe.rs:407` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::open(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `dataframe::df_write_csv` — `src/dataframe.rs:772` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `dataframe::df_write_parquet` — `src/dataframe.rs:793` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `dataframe::df_write_json` — `src/dataframe.rs:816` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `dataframe::df_write_ipc` — `src/dataframe.rs:840` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `archive::backend::ArchiveKvBackend::open_from_env` — `src/archive/backend.rs:1092` — `ERROR-SITE-MAP-ERR` — source `std::fs::create_dir_all(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `archive::plugins::history::HistoryStore::open` — `src/archive/plugins/history.rs:32` — `ERROR-SITE-MAP-ERR` — source `std::fs::create_dir_all(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `archive::plugins::saved::SavedQueryStore::open` — `src/archive/plugins/saved.rs:29` — `ERROR-SITE-MAP-ERR` — source `std::fs::create_dir_all(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`
- [ ] `cli::handle_graph` — `src/cli/mod.rs:598` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)` — rule `FOREIGN-ERROR-TYPE-STD-IO-FS-001`

## `syn::Error`

- [ ] `app_plugin::parse_ident` — `src/app_plugin.rs:230` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `app_plugin::parse_visibility` — `src/app_plugin.rs:236` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `app_plugin::parse_expr` — `src/app_plugin.rs:242` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `derive_plugin::parse_ident` — `src/derive_plugin.rs:194` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `derive_plugin::parse_visibility` — `src/derive_plugin.rs:199` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `derive_plugin::parse_type` — `src/derive_plugin.rs:204` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `derive_plugin::parse_path` — `src/derive_plugin.rs:209` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `ecs_plugin::parse_expr` — `src/ecs_plugin.rs:255` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `ecs_plugin::parse_type` — `src/ecs_plugin.rs:260` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `query_plugin::parse_ident` — `src/query_plugin.rs:173` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `query_plugin::parse_type` — `src/query_plugin.rs:178` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `query_plugin::parse_visibility` — `src/query_plugin.rs:183` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `query_plugin::parse_param_fragment` — `src/query_plugin.rs:188` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `query_plugin::parse_body_statements` — `src/query_plugin.rs:194` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `render_mesh_workflow_plugin::parse_expr` — `src/render_mesh_workflow_plugin.rs:175` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `render_plugin::parse_expr` — `src/render_plugin.rs:2264` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `render_plugin::parse_type` — `src/render_plugin.rs:2269` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `render_workflow_plugin::parse_expr` — `src/render_workflow_plugin.rs:207` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `scene_plugin::parse_path` — `src/scene_plugin.rs:151` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `scene_plugin::parse_expr` — `src/scene_plugin.rs:159` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `ui_plugin::parse_expr` — `src/ui_plugin.rs:314` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`
- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:528` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)` — rule `FOREIGN-ERROR-TYPE-SYN-PARSE-001`

