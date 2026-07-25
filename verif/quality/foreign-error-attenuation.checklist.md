# Foreign error handling attenuation

Positive probe (`error-chain-preserved.*`) vs negative probe (`foreign-error-types.*` chain breaks). Each row pairs **bad code** at the site with **good code** and a baked-in **resolution** strategy.

## `elicit_accesskit`

## `elicit_axum`

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `handler::json_result` — `src/handler.rs:184` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `response::json_result` — `src/response.rs:161` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `router::json_result` — `src/router.rs:239` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `serve::json_result` — `src/serve.rs:128` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_bevy`

### Chain break (bad code → migrate)

#### `syn::Error`

- [ ] `app_plugin::parse_ident` — `src/app_plugin.rs:230` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `app_plugin::parse_visibility` — `src/app_plugin.rs:236` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `app_plugin::parse_expr` — `src/app_plugin.rs:242` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map(…).map_err(…)`
  - good: `syn::parse_str(…).map(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `derive_plugin::parse_ident` — `src/derive_plugin.rs:194` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `derive_plugin::parse_visibility` — `src/derive_plugin.rs:199` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `derive_plugin::parse_type` — `src/derive_plugin.rs:204` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `derive_plugin::parse_path` — `src/derive_plugin.rs:209` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `ecs_plugin::parse_expr` — `src/ecs_plugin.rs:255` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `ecs_plugin::parse_type` — `src/ecs_plugin.rs:260` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `query_plugin::parse_ident` — `src/query_plugin.rs:173` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `query_plugin::parse_type` — `src/query_plugin.rs:178` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `query_plugin::parse_visibility` — `src/query_plugin.rs:183` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `query_plugin::parse_param_fragment` — `src/query_plugin.rs:188` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `query_plugin::parse_body_statements` — `src/query_plugin.rs:194` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map(…).map_err(…)`
  - good: `syn::parse_str(…).map(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `render_mesh_workflow_plugin::parse_expr` — `src/render_mesh_workflow_plugin.rs:175` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map(…).map_err(…)`
  - good: `syn::parse_str(…).map(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `render_plugin::parse_expr` — `src/render_plugin.rs:2264` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `render_plugin::parse_type` — `src/render_plugin.rs:2269` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `render_workflow_plugin::parse_expr` — `src/render_workflow_plugin.rs:207` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map(…).map_err(…)`
  - good: `syn::parse_str(…).map(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `scene_plugin::parse_path` — `src/scene_plugin.rs:151` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map(…).map_err(…)`
  - good: `syn::parse_str(…).map(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `scene_plugin::parse_expr` — `src/scene_plugin.rs:159` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map(…).map_err(…)`
  - good: `syn::parse_str(…).map(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `ui_plugin::parse_expr` — `src/ui_plugin.rs:314` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `app_plugin::json_result` — `src/app_plugin.rs:212` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `render_atmosphere_workflow_plugin::json_result` — `src/render_atmosphere_workflow_plugin.rs:173` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `render_mesh_workflow_plugin::json_result` — `src/render_mesh_workflow_plugin.rs:157` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `render_workflow_plugin::json_result` — `src/render_workflow_plugin.rs:189` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `scene_plugin::json_result` — `src/scene_plugin.rs:133` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `transform_plugin::transform_result` — `src/transform_plugin.rs:52` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_chrono`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `date_time_registry::chrono_utc_create` — `src/date_time_registry.rs:130` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `naive_date_iter::chrono_date_iter_iter_days` — `src/naive_date_iter.rs:149` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `naive_date_iter::chrono_date_iter_iter_weeks` — `src/naive_date_iter.rs:177` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `naive_date_registry::chrono_date_create` — `src/naive_date_registry.rs:128` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `naive_date_time_registry::chrono_dt_create` — `src/naive_date_time_registry.rs:134` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `naive_time_registry::chrono_time_create` — `src/naive_time_registry.rs:128` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `strftime_registry::chrono_strftime_create` — `src/strftime_registry.rs:106` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `strftime_registry::chrono_strftime_next` — `src/strftime_registry.rs:128` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

## `elicit_clap`

## `elicit_csv`

### Neutral (manual review)

#### `csv::Error`

- [ ] `record_tools::byte_record_to_string_record` — `src/record_tools.rs:221` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match csv::StringRecord::from_byte_record(…) { Err(…) => … }`
  - good: `csv::StringRecord::from_byte_record(…).map_err(CsvSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `writer_tools::writer_get_ref` — `src/writer_tools.rs:199` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `if let Err(…) = w.flush(…)`
  - good: `w.flush(…).map_err(CsvSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

#### `serde_json::Error`

- [ ] `plugin::ok_json` — `src/plugin.rs:121` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_db`

## `elicit_doc`

### Chain preserved (good code)

#### `cargo_metadata::Error`

- [x] `cli::own_root` — `src/cli.rs:24` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::resolve_resolved_dependency_package` — `src/collect/dep.rs:212` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::resolve_probe_package_spec` — `src/collect/dep.rs:374` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::collect_member_dep_build_config` — `src/collect/dep.rs:410` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::collect_dep_serde_features` — `src/collect/dep.rs:481` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).manifest_path(…).features(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:617` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::config::list_elicit_workspace_members` — `src/pipeline/config.rs:318` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).current_dir(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::workspace_metadata` — `src/pipeline/fingerprint.rs:394` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::targets::workspace_metadata` — `src/quality/targets.rs:113` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cargo_metadata::MetadataCommand::new(…).current_dir(…).exec(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `csv::Error`

- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:19` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:20` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:24` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:35` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:25` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:26` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:34` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_finding_row` — `src/quality/antipatterns/report.rs:44` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:19` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:20` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:34` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:48` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:25` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:26` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:46` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:66` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:21` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:22` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:34` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:46` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:24` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:25` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:37` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:49` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:203` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:204` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:219` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:234` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:393` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:394` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:410` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:426` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:25` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:26` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:41` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:56` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:71` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:72` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:85` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:98` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:24` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:25` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:37` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:49` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:19` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:20` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:24` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:35` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:19` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:20` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:33` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:45` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:65` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:67` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:133` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:175` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:187` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:189` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:231` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:255` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:307` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:309` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:330` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:351` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:366` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:368` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:385` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:402` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:417` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `csv::Writer::from_path(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:419` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:429` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.write_record(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:439` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `wtr.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `serde_json::Error`

- [x] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:352` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:413` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:673` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:686` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:437` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:450` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:506` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::scan::write_modularity_scan_cache` — `src/quality/modularity/scan.rs:301` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:323` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::targets::write_scan_cache` — `src/quality/targets.rs:167` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:18` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:348` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::to_string_pretty(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `std::fmt::Error`

- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:49` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:50` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:55` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:56` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:67` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:87` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:90` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_finding_sections` — `src/quality/allows/report.rs:98` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:114` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:115` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:120` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:121` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:128` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:129` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:131` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:139` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:140` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:75` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:76` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:81` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:83` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:85` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:97` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:125` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:128` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:134` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_documented_sections` — `src/quality/antipatterns/report.rs:144` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_documented_sections` — `src/quality/antipatterns/report.rs:148` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_documented_sections` — `src/quality/antipatterns/report.rs:154` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:169` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:170` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:175` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:176` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:182` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:186` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:188` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:194` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:195` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:172` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:173` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:178` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:179` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:187` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:188` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:192` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:194` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:206` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:209` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:210` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:211` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:212` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:238` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:239` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:244` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:245` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:252` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:253` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:257` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:259` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:272` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:62` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:63` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:68` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:69` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:80` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:100` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:108` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:113` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:115` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:131` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:132` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:137` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:138` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:150` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:154` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:156` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:162` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:163` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:82` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:83` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:91` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:142` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:153` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:156` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:165` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:168` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:170` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:172` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:189` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:190` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:195` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:201` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:211` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:218` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:220` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:222` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:224` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:225` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:229` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:235` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:68` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:69` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:74` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:78` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:90` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:110` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:114` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:120` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:136` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:137` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:142` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:143` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:150` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:151` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:153` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:159` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:160` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:66` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:67` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:72` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:73` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:85` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:105` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:108` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:117` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:133` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:134` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:139` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:140` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:153` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:157` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:162` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:175` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:176` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:261` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:262` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:267` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:268` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:284` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:307` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:316` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:319` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:328` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:345` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:346` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:351` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:352` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:359` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:363` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:365` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:371` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:372` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:448` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:449` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:454` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:455` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:473` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:476` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:486` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:505` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:506` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:511` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:512` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:518` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:522` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:524` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:530` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:531` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:117` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:118` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:123` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:127` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:137` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:139` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:143` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:163` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:166` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_type_graph_section` — `src/quality/internal_error_chain/report.rs:176` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:194` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:198` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_compliance_section` — `src/quality/internal_error_chain/report.rs:207` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:223` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:224` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:229` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:230` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:243` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:247` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:249` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:262` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:76` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:77` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:82` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:83` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:99` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:104` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_checklist_sections` — `src/quality/modularity/report.rs:130` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_checklist_sections` — `src/quality/modularity/report.rs:135` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_checklist_sections` — `src/quality/modularity/report.rs:138` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_checklist_sections` — `src/quality/modularity/report.rs:146` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:162` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:163` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:168` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:169` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:179` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:183` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:185` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:197` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:198` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:49` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:50` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:55` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:56` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:66` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:86` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:89` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:95` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:111` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:112` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:117` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:118` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:125` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:129` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:131` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:137` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:138` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:62` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:63` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:68` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:69` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:78` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_gap_sections` — `src/quality/report.rs:97` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_gap_sections` — `src/quality/report.rs:99` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_gap_sections` — `src/quality/report.rs:103` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_gap_sections` — `src/quality/report.rs:109` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:133` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:134` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:139` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:140` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:146` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:150` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:152` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:158` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:159` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `std::io::Error`

- [x] `collect::cargo::run_cargo_rustdoc` — `src/collect/cargo.rs:86` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cmd.status(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::run_dep_cargo_rustdoc` — `src/collect/dep.rs:178` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cmd.status(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:278` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:279` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:280` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:287` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::copy(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:292` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `update_cmd.status(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:299` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::elicit_complete::collect_elicit_complete_paths` — `src/collect/elicit_complete.rs:36` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::inventory::parse_rustdoc_json` — `src/collect/inventory.rs:15` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::methods::collect_type_methods` — `src/collect/methods.rs:47` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::methods::collect_trait_impl_map` — `src/collect/methods.rs:127` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::prereqs::collect_trait_prereqs_for_inventory` — `src/collect/prereqs.rs:48` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:151` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::proof_harness::collect_proof_harness` — `src/collect/proof_harness.rs:17` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:11` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::write_inventory_digest` — `src/digest/mod.rs:59` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `snapshots.ensure_dirs(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::write_inventory_digest` — `src/digest/mod.rs:61` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::write_shadow_mirror_compare_digest` — `src/digest/mod.rs:86` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `snapshots.ensure_dirs(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::write_shadow_mirror_compare_digest` — `src/digest/mod.rs:88` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::write_trenchcoat_overlay_digest` — `src/digest/mod.rs:105` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `snapshots.ensure_dirs(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::write_trenchcoat_overlay_digest` — `src/digest/mod.rs:107` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:238` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `snapshots.ensure_dirs(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:241` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:244` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:248` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::write_snapshot_index` — `src/digest/mod.rs:413` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `snapshots.ensure_dirs(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `digest::write_snapshot_index` — `src/digest/mod.rs:497` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `logging::init_file_logging` — `src/logging.rs:42` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:31` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:34` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::artifacts::read_json` — `src/pipeline/artifacts.rs:43` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:272` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::persist_rustdoc_to_cache` — `src/pipeline/fingerprint.rs:298` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::persist_rustdoc_to_cache` — `src/pipeline/fingerprint.rs:300` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::copy(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::resolve_dependency_identity` — `src/pipeline/fingerprint.rs:355` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::workspace_identity` — `src/pipeline/fingerprint.rs:407` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:421` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::hash_file_sha256` — `src/pipeline/fingerprint.rs:428` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::fingerprint::collect_rs_files` — `src/pipeline/fingerprint.rs:472` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read_dir(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::layout::CacheLayout::ensure_dirs` — `src/pipeline/layout.rs:285` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::snapshot::write_fingerprint_snapshot` — `src/pipeline/snapshot.rs:119` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `snapshots.ensure_dirs(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::stages::build::rehydrate_manifest_builds` — `src/pipeline/stages/build.rs:189` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_dir(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:41` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `cache.ensure_dirs(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:43` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `snapshots.ensure_dirs(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:44` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::stages::impl_stages::stage_extract_impl` — `src/pipeline/stages/impl_stages.rs:145` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::remove_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `pipeline::stages::impl_stages::stage_extract_impl` — `src/pipeline/stages/impl_stages.rs:263` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_csv` — `src/quality/allows/report.rs:16` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:44` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_checklist` — `src/quality/allows/report.rs:71` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:110` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::report::write_allows_quality_summary` — `src/quality/allows/report.rs:147` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::scan::scan_rust_file` — `src/quality/allows/scan.rs:96` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:350` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::allows::scan::write_allows_scan_cache` — `src/quality/allows/scan.rs:353` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:22` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:62` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:106` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:165` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:201` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::scan::scan_rust_file` — `src/quality/antipatterns/scan.rs:94` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:411` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:414` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:168` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_code_quality_report` — `src/quality/code_quality.rs:222` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:234` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::code_quality::write_quality_workspace_summary` — `src/quality/code_quality.rs:274` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:16` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:57` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:84` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:127` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:174` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::scan::scan_rust_file` — `src/quality/derives/scan.rs:94` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:671` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:674` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:22` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:78` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:113` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:185` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:248` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:18` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:58` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:94` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:132` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:166` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::scan::scan_rust_file` — `src/quality/error_chain/scan.rs:94` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:684` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:687` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:21` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:61` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:89` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:129` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:188` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:200` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:246` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:288` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:341` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:378` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:390` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:438` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:489` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:501` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:537` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::scan::scan_rust_file` — `src/quality/error_sites/scan.rs:95` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:435` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:438` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:448` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:451` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::instrument_apply::parse_tracing_instrument_checklist` — `src/quality/instrument_apply.rs:66` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::instrument_apply::run_quality_tracing_apply` — `src/quality/instrument_apply.rs:159` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::instrument_apply::run_quality_tracing_apply` — `src/quality/instrument_apply.rs:186` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::compliance::scan_compliance_rust_file` — `src/quality/internal_error_chain/compliance.rs:92` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_type_graph_csv` — `src/quality/internal_error_chain/report.rs:22` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_compliance_csv` — `src/quality/internal_error_chain/report.rs:68` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:110` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_checklist` — `src/quality/internal_error_chain/report.rs:148` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:219` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::report::write_internal_error_chain_summary` — `src/quality/internal_error_chain/report.rs:264` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::type_graph::scan_error_rust_file_raw` — `src/quality/internal_error_chain/type_graph.rs:95` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:501` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::type_graph::write_internal_error_chain_scan_cache` — `src/quality/internal_error_chain/type_graph.rs:507` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_csv` — `src/quality/modularity/report.rs:21` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:61` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_checklist` — `src/quality/modularity/report.rs:111` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:158` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::report::write_modularity_quality_summary` — `src/quality/modularity/report.rs:207` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::scan::scan_rust_file` — `src/quality/modularity/scan.rs:104` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::scan::write_modularity_scan_cache` — `src/quality/modularity/scan.rs:299` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::scan::write_modularity_scan_cache` — `src/quality/modularity/scan.rs:302` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:16` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:44` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:70` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:107` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:144` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::scan::scan_rust_file` — `src/quality/panics/scan.rs:89` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:321` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:324` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:16` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:57` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:82` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:129` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:165` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::scan::scan_rust_file` — `src/quality/scan.rs:102` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::targets::write_scan_cache` — `src/quality/targets.rs:165` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::targets::write_scan_cache` — `src/quality/targets.rs:168` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::checklist::write_impl_checklist_md` — `src/report/checklist.rs:137` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::checklist::write_impl_checklist_md` — `src/report/checklist.rs:304` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:340` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:780` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:62` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_csv` — `src/report/csv.rs:184` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:304` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:363` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:414` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `summary::write_summary_md` — `src/summary.rs:68` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:19` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `testing::fixtures::PipelineFixture::write_rustdoc` — `src/testing/fixtures.rs:120` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:349` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:361` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:362` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read_dir(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:368` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::copy(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `syn::Error`

- [x] `quality::allows::scan::scan_rust_source` — `src/quality/allows/scan.rs:76` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::antipatterns::scan::scan_rust_source` — `src/quality/antipatterns/scan.rs:73` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::derives::scan::scan_rust_source` — `src/quality/derives/scan.rs:75` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_chain::scan::scan_rust_source` — `src/quality/error_chain/scan.rs:73` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::error_sites::scan::scan_rust_source` — `src/quality/error_sites/scan.rs:75` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::compliance::scan_compliance_rust_source` — `src/quality/internal_error_chain/compliance.rs:72` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::type_graph::scan_error_rust_source` — `src/quality/internal_error_chain/type_graph.rs:67` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::internal_error_chain::type_graph::scan_error_rust_file_raw` — `src/quality/internal_error_chain/type_graph.rs:96` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::modularity::scan::scan_rust_source` — `src/quality/modularity/scan.rs:81` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::panics::scan::scan_rust_source` — `src/quality/panics/scan.rs:69` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `quality::scan::scan_rust_source` — `src/quality/scan.rs:79` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse_file(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `error::sources::RustdocParseSource::parse_crate_json` — `src/error/sources.rs:113` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_str(…) { Err(…) => … }`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `error::sources::ArtifactJsonSource::to_pretty_string` — `src/error/sources.rs:147` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string_pretty(…) { Err(…) => … }`
  - good: `serde_json::to_string_pretty(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `error::sources::ArtifactJsonSource::from_json_str` — `src/error/sources.rs:156` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_str(…) { Err(…) => … }`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `quality::antipatterns::exceptions::load_antipattern_exceptions` — `src/quality/antipatterns/exceptions.rs:116` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_slice(…) { Err(…) => … }`
  - good: `serde_json::from_slice(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `quality::exceptions::load_quality_exceptions` — `src/quality/exceptions.rs:101` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_slice(…) { Err(…) => … }`
  - good: `serde_json::from_slice(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `quality::exceptions::load_derive_exceptions` — `src/quality/exceptions.rs:128` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_slice(…) { Err(…) => … }`
  - good: `serde_json::from_slice(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `skip_list::load_skip_map` — `src/skip_list.rs:45` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_slice(…) { Err(…) => … }`
  - good: `serde_json::from_slice(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `skip_list::load_method_skip_map` — `src/skip_list.rs:100` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_slice(…) { Err(…) => … }`
  - good: `serde_json::from_slice(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

#### `std::io::Error`

- [ ] `collect::cargo::resolve_nightly_cargo_binary` — `src/collect/cargo.rs:39` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `std::fs::read_dir(…).ok(…)?`
  - resolution: Option propagation (`.ok()?`) — not a foreign `Result` chain boundary.
- [ ] `pipeline::fingerprint::hash_src_tree` — `src/pipeline/fingerprint.rs:461` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `fs::read(…).ok(…)?`
  - resolution: Option propagation (`.ok()?`) — not a foreign `Result` chain boundary.
- [ ] `quality::antipatterns::exceptions::load_antipattern_exceptions` — `src/quality/antipatterns/exceptions.rs:108` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read(…) { Err(…) => … }`
  - good: `std::fs::read(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `quality::exceptions::load_quality_exceptions` — `src/quality/exceptions.rs:93` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read(…) { Err(…) => … }`
  - good: `std::fs::read(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `quality::exceptions::load_derive_exceptions` — `src/quality/exceptions.rs:120` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read(…) { Err(…) => … }`
  - good: `std::fs::read(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `skip_list::load_skip_map` — `src/skip_list.rs:38` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read(…) { Err(…) => … }`
  - good: `std::fs::read(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `skip_list::load_method_skip_map` — `src/skip_list.rs:93` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read(…) { Err(…) => … }`
  - good: `std::fs::read(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_egui`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `runtime::context_list` — `src/runtime.rs:224` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `runtime::context_run_frame` — `src/runtime.rs:306` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `container_tools::container_result` — `src/container_tools.rs:21` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `fragment_tools::code_result` — `src/fragment_tools.rs:20` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `fragment_tools::egui_fragment_native_app` — `src/fragment_tools.rs:135` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `input_tools::input_result` — `src/input_tools.rs:95` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `layout_tools::layout_result` — `src/layout_tools.rs:20` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `menu_tools::menu_result` — `src/menu_tools.rs:112` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `response_tools::query_result` — `src/response_tools.rs:109` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `style_tools::style_result` — `src/style_tools.rs:307` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `widget_tools::widget_result` — `src/widget_tools.rs:24` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `winit_plugin::json_result` — `src/winit_plugin.rs:203` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string_pretty(…) { Err(…) => … }`
  - good: `serde_json::to_string_pretty(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

#### `std::io::Error`

- [ ] `accesskit_bridge::EguiBackend::bridge_image` — `src/accesskit_bridge.rs:1162` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read(…) { Err(…) => … }`
  - good: `std::fs::read(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_geo`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `workflow::boolean_ops_plugin::wrap_multipolygon` — `src/workflow/boolean_ops_plugin.rs:105` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map(…).map_err(…)`
  - good: `serde_json::to_string(…).map(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::calculations_plugin::polygon_centroid` — `src/workflow/calculations_plugin.rs:112` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::calculations_plugin::linestring_centroid` — `src/workflow/calculations_plugin.rs:134` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::calculations_plugin::multipoint_centroid` — `src/workflow/calculations_plugin.rs:156` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::calculations_plugin::multipolygon_centroid` — `src/workflow/calculations_plugin.rs:179` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::calculations_plugin::polygon_bounding_rect` — `src/workflow/calculations_plugin.rs:201` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::calculations_plugin::linestring_bounding_rect` — `src/workflow/calculations_plugin.rs:225` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::calculations_plugin::multipoint_bounding_rect` — `src/workflow/calculations_plugin.rs:249` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::workflow_plugin::line_interpolate_point` — `src/workflow/workflow_plugin.rs:168` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `workflow::workflow_plugin::polygon_interior_point` — `src/workflow/workflow_plugin.rs:306` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

## `elicit_geo_types`

## `elicit_geojson`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `helpers::json_number` — `src/helpers.rs:56` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

## `elicit_georaster`

### Pending infrastructure (good code after `From` wiring)

#### `std::io::Error`

- [ ] `reader::GeoTiffReader::from_path` — `src/reader.rs:169` — `ERROR-RESOLUTION-ADD-INFRA-THEN-QUESTION-MARK`
  - bad: `std::fs::read(…)?`
  - good: `std::fs::read(…)?`
  - resolution: Add `IoSource`, umbrella `ErrorKind::Io(IoSource)`, and `impl From<std::io::Error> for IoSource` (+ `From<IoSource> for ErrorKind`) so `std::fs::read(…)?` preserves the foreign error in `source`.

## `elicit_gis`

## `elicit_jiff`

## `elicit_leptos`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `code::ok_json` — `src/code.rs:32` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map(…).map_err(…)`
  - good: `serde_json::to_string(…).map(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `reactive::ok_json` — `src/reactive.rs:27` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map(…).map_err(…)`
  - good: `serde_json::to_string(…).map(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `axum_ssr::json_result` — `src/axum_ssr.rs:242` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_polars`

### Chain break (bad code → migrate)

#### `std::io::Error`

- [ ] `dataframe::df_read_parquet` — `src/dataframe.rs:387` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::File::open(…).map_err(…)`
  - good: `std::fs::File::open(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `dataframe::df_read_json` — `src/dataframe.rs:407` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::File::open(…).map_err(…)`
  - good: `std::fs::File::open(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `dataframe::df_write_csv` — `src/dataframe.rs:772` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::File::create(…).map_err(…)`
  - good: `std::fs::File::create(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `dataframe::df_write_parquet` — `src/dataframe.rs:793` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::File::create(…).map_err(…)`
  - good: `std::fs::File::create(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `dataframe::df_write_json` — `src/dataframe.rs:816` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::File::create(…).map_err(…)`
  - good: `std::fs::File::create(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `dataframe::df_write_ipc` — `src/dataframe.rs:840` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::File::create(…).map_err(…)`
  - good: `std::fs::File::create(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `dataframe::json_result` — `src/dataframe.rs:107` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `expr::json_result` — `src/expr.rs:98` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `pipeline::json_result` — `src/pipeline.rs:248` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `sql::json_result` — `src/sql.rs:97` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_proj`

## `elicit_proofs`

## `elicit_ratatui`

### Chain break (bad code → migrate)

#### `csv::Error`

- [ ] `tui_communicator::tui_read_text` — `src/tui_communicator.rs:292` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `stdout.flush(…).map_err(…)`
  - good: `stdout.flush(…).map_err(CsvSource::from)?`
  - resolution: Add `CsvSource { source: csv::Error }`, umbrella `ErrorKind::Csv(CsvSource)`, `impl From<csv::Error> for CsvSource`, then replace stringifying `.map_err` with `.map_err(CsvSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `tui_communicator::tui_read_select` — `src/tui_communicator.rs:384` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `stdout.flush(…).map_err(…)`
  - good: `stdout.flush(…).map_err(CsvSource::from)?`
  - resolution: Add `CsvSource { source: csv::Error }`, umbrella `ErrorKind::Csv(CsvSource)`, `impl From<csv::Error> for CsvSource`, then replace stringifying `.map_err` with `.map_err(CsvSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `plugin::ok_json` — `src/plugin.rs:147` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `terminal_tools::json_result` — `src/terminal_tools.rs:43` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_redb`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `backend::encode_value` — `src/backend.rs:75` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `backend::decode_value` — `src/backend.rs:79` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `plugin::ok_json` — `src/plugin.rs:144` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_regex`

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `workflow::find_all` — `src/workflow.rs:232` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `workflow::capture_groups` — `src/workflow.rs:286` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_reqwest`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `response::Response::json` — `src/response.rs:263` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_slice(…).map_err(…)`
  - good: `serde_json::from_slice(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `request_builder::RequestBuilder::json` — `src/request_builder.rs:486` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_vec(…) { Err(…) => … }`
  - good: `serde_json::to_vec(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_rstar`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `factory::serialize_success` — `src/factory.rs:417` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

## `elicit_serde`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `trait_factories::T::to_json` — `src/trait_factories.rs:49` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `trait_factories::T::from_json` — `src/trait_factories.rs:66` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

## `elicit_serde_json`

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `workflow::RawJson::parse` — `src/workflow.rs:164` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_str(…) { Err(…) => … }`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_server`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `archive::types::ExplainPlan::parse_explain_output` — `src/archive/types.rs:711` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `fetch_and_parse::fetch_and_extract` — `src/fetch_and_parse.rs:82` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `fetch_and_parse::fetch_and_validate` — `src/fetch_and_parse.rs:108` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

#### `std::io::Error`

- [ ] `archive::backend::ArchiveKvBackend::open_from_env` — `src/archive/backend.rs:1092` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::create_dir_all(…).map_err(…)`
  - good: `std::fs::create_dir_all(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `archive::plugins::history::HistoryStore::open` — `src/archive/plugins/history.rs:32` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::create_dir_all(…).map_err(…)`
  - good: `std::fs::create_dir_all(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `archive::plugins::saved::SavedQueryStore::open` — `src/archive/plugins/saved.rs:29` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::create_dir_all(…).map_err(…)`
  - good: `std::fs::create_dir_all(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).

## `elicit_sqlx`

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `drivers::json_result` — `src/drivers/mod.rs:142` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `workflow::json_result` — `src/workflow.rs:543` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_std`

## `elicit_temporal`

## `elicit_time`

## `elicit_tokio`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `runtime::runtime_inspect_flavor` — `src/runtime.rs:311` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `fs::json_result` — `src/fs.rs:322` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `sync::json_result` — `src/sync.rs:314` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `time::json_result` — `src/time.rs:238` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_toml`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `datetime_tools::datetime_to_string` — `src/datetime_tools.rs:321` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `parse_tools::value_to_string` — `src/parse_tools.rs:56` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `value_tools::toml_value_from_json` — `src/value_tools.rs:51` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `plugin::ok_json` — `src/plugin.rs:99` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_tower`

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `balance::json_result` — `src/balance.rs:176` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `builder::json_result` — `src/builder.rs:195` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `http::json_result` — `src/http.rs:253` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `limit::json_result` — `src/limit.rs:205` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `retry::json_result` — `src/retry.rs:230` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `steer::json_result` — `src/steer.rs:110` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `util::json_result` — `src/util.rs:235` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_ui`

### Chain preserved (good code)

#### `std::fmt::Error`

- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:241` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `write!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:244` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `write!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:246` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `write!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:251` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `palette::PaletteBuildError::fmt` — `src/palette.rs:253` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `palette::ContrastReport::fmt` — `src/palette.rs:296` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `write!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `palette::ContrastReport::fmt` — `src/palette.rs:302` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `write!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

## `elicit_uom`

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `code::ok_json` — `src/code.rs:29` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map(…).map_err(…)`
  - good: `serde_json::to_string(…).map(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `quantity::ok_json` — `src/quantity.rs:31` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map(…).map_err(…)`
  - good: `serde_json::to_string(…).map(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

## `elicit_url`

## `elicit_uuid`

## `elicit_wgpu`

## `elicit_winit`

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `plugin::ok_json` — `src/plugin.rs:64` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::to_string(…) { Err(…) => … }`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicit_wkb`

## `elicit_wkt`

## `elicitation`

### Chain preserved (good code)

#### `csv::Error`

- [x] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:390` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:400` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:860` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `module_writer.flush(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:869` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `goals_writer.flush(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:881` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `module_writer.flush(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:884` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `goals_writer.flush(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::runner::run_all` — `src/verification/runner.rs:994` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::verus_runner::run_all_proofs` — `src/verification/verus_runner.rs:786` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writer.flush(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `serde_json::Error`

- [x] `cli::prove::find_package_dir` — `src/cli/prove.rs:583` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::from_slice(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::verus_runner::parse_verus_json_for_proof` — `src/verification/verus_runner.rs:680` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `serde_json::from_str(…).context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `std::fmt::Error`

- [x] `cli::prove::write_csv_header` — `src/cli/prove.rs:648` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::append_csv_row` — `src/cli/prove.rs:668` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1064` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1065` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1067` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1069` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::log_command_context` — `src/cli/prove.rs:1071` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `writeln!(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `std::io::Error`

- [x] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:315` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::remove_file(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:322` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::read_to_string(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:364` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::generate::proof_crate_gen::write_why3find_json` — `src/cli/generate/proof_crate_gen.rs:782` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::generate::proof_crate_gen::write_readme_if_absent` — `src/cli/generate/proof_crate_gen.rs:803` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::generate::proof_crate_gen::write_file` — `src/cli/generate/proof_crate_gen.rs:1066` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::generate::proof_crate_gen::write_file` — `src/cli/generate/proof_crate_gen.rs:1068` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::handle_generate::emit_content` — `src/cli/mod.rs:749` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::handle_generate::emit_content` — `src/cli/mod.rs:751` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::handle_generate::emit_content` — `src/cli/mod.rs:775` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::io::stdout(…).write_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::load_passed_harnesses` — `src/cli/prove.rs:621` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read_to_string(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::write_csv_header` — `src/cli/prove.rs:646` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::File::create(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::append_csv_row` — `src/cli/prove.rs:660` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::OpenOptions::new(…).append(…).open(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::run_verus_dir` — `src/cli/prove.rs:743` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::read_dir(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::execute_with_progress` — `src/cli/prove.rs:1094` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::OpenOptions::new(…).create(…).write(…).truncate(…).open(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `cli::prove::execute_timed` — `src/cli/prove.rs:1207` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `fs::OpenOptions::new(…).create(…).write(…).truncate(…).open(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:616` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::create_dir_all(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:620` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:623` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::write(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `primitives::http::error::build_status_error` — `src/primitives/http/error.rs:17` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `http::Response::builder(…).status(…).url(…).body(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `primitives::http::response::Response::elicit` — `src/primitives/http/response.rs:86` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `http::Response::builder(…).status(…).url(…).body(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:791` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `std::fs::OpenOptions::new(…).create(…).append(…).open(…).with_context(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

#### `syn::Error`

- [x] `emit_code::BinaryScaffold::to_source` — `src/emit_code.rs:554` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

### Chain break (bad code → migrate)

#### `serde_json::Error`

- [ ] `dynamic::DynamicToolRegistry::register_convert` — `src/dynamic/mod.rs:251` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string(…).map_err(…)`
  - good: `serde_json::to_string(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `elicit_json::T::elicit_json` — `src/elicit_json.rs:57` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::to_string_pretty(…).map_err(…)`
  - good: `serde_json::to_string_pretty(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `primitives::geojson_types::id::GeoJsonId::elicit` — `src/primitives/geojson_types/id.rs:69` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).
- [ ] `primitives::tower_types::builder_types::TowerLayerKind::elicit` — `src/primitives/tower_types/builder_types.rs:140` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `serde_json::from_str(…).map_err(…)`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Add `SerdeSource { source: serde_json::Error }`, umbrella `ErrorKind::Serde(SerdeSource)`, `impl From<serde_json::Error> for SerdeSource`, then replace stringifying `.map_err` with `.map_err(SerdeSource::from)?` (or direct `?` once `From` chain is wired).

#### `std::io::Error`

- [ ] `cli::handle_graph` — `src/cli/mod.rs:598` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `std::fs::File::create(…).map_err(…)`
  - good: `std::fs::File::create(…).map_err(IoSource::from)?`
  - resolution: Add `IoSource { source: std::io::Error }`, umbrella `ErrorKind::Io(IoSource)`, `impl From<std::io::Error> for IoSource`, then replace stringifying `.map_err` with `.map_err(IoSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `serde_json::Error`

- [ ] `elicit_json::T::elicit_json` — `src/elicit_json.rs:78` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_str(…) { Err(…) => … }`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `verification::creusot_runner::parse_proof_goals` — `src/verification/creusot_runner.rs:609` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match serde_json::from_str(…) { Err(…) => … }`
  - good: `serde_json::from_str(…).map_err(SerdeSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

#### `std::io::Error`

- [ ] `cli::generate::foundation_gen::scan_elicit_types` — `src/cli/generate/foundation_gen.rs:84` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::proof_crate_gen::find_elicitation_paths` — `src/cli/generate/proof_crate_gen.rs:583` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::proof_crate_gen::read_existing_elicitation_dep` — `src/cli/generate/proof_crate_gen.rs:661` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `std::fs::read_to_string(…).ok(…)?`
  - resolution: Option propagation (`.ok()?`) — not a foreign `Result` chain boundary.
- [ ] `cli::generate::proof_crate_gen::read_workspace_dep_names` — `src/cli/generate/proof_crate_gen.rs:684` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::proof_crate_gen::read_workspace_package_fields` — `src/cli/generate/proof_crate_gen.rs:704` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::proof_crate_gen::read_crate_version` — `src/cli/generate/proof_crate_gen.rs:723` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `std::fs::read_to_string(…).ok(…)?`
  - resolution: Option propagation (`.ok()?`) — not a foreign `Result` chain boundary.
- [ ] `cli::generate::proof_crate_gen::collect_extra_deps` — `src/cli/generate/proof_crate_gen.rs:882` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::proof_crate_gen::read_kani_skip_features` — `src/cli/generate/proof_crate_gen.rs:936` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::proof_crate_gen::read_default_features` — `src/cli/generate/proof_crate_gen.rs:962` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::scanner::scan_vsms` — `src/cli/generate/scanner.rs:265` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::type_resolver::TypeResolver::build` — `src/cli/generate/type_resolver.rs:72` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:223` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `std::fs::read_dir(…).ok(…)?`
  - resolution: Option propagation (`.ok()?`) — not a foreign `Result` chain boundary.
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:223` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `std::fs::read_dir(…).ok(…)?.find_map(…)?`
  - resolution: Option propagation (`.ok()?`) — not a foreign `Result` chain boundary.
- [ ] `verification::creusot_runner::parse_proof_goals` — `src/verification/creusot_runner.rs:572` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_dir(…) { Err(…) => … }`
  - good: `std::fs::read_dir(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `verification::creusot_runner::parse_proof_goals` — `src/verification/creusot_runner.rs:601` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match std::fs::read_to_string(…) { Err(…) => … }`
  - good: `std::fs::read_to_string(…).map_err(IoSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

#### `syn::Error`

- [ ] `cli::generate::foundation_gen::scan_elicit_types` — `src/cli/generate/foundation_gen.rs:91` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match syn::parse_str(…) { Err(…) => … }`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::proof_crate_gen::collect_extra_deps` — `src/cli/generate/proof_crate_gen.rs:886` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match syn::parse_file(…) { Err(…) => … }`
  - good: `syn::parse_file(…).map_err(SynSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::scanner::scan_vsms` — `src/cli/generate/scanner.rs:272` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match syn::parse_str(…) { Err(…) => … }`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `cli::generate::type_resolver::TypeResolver::build` — `src/cli/generate/type_resolver.rs:76` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match syn::parse_file(…) { Err(…) => … }`
  - good: `syn::parse_file(…).map_err(SynSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicitation_creusot`

## `elicitation_derive`

### Chain preserved (good code)

#### `syn::Error`

- [x] `derive_elicit_plugin::expand_inner` — `src/derive_elicit_plugin.rs:29` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:76` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `elicit_tool::expand_inner` — `src/elicit_tool.rs:239` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `elicit_tool::expand_inner` — `src/elicit_tool.rs:240` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `formal_method::expand` — `src/formal_method.rs:338` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `formal_method::expand` — `src/formal_method.rs:339` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `rand_contract_parser::parse_rand_meta` — `src/rand_contract_parser.rs:51` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `trait_reflection::expand` — `src/trait_reflection/mod.rs:118` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.
- [x] `trait_reflection::expand` — `src/trait_reflection/mod.rs:130` — `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`
  - good: `syn::parse2(…)?`
  - resolution: Reference pattern — preserve wrapper `source` field and umbrella `ErrorKind` payload; keep chain-preserving `?` or `map_err`.

### Chain break (bad code → migrate)

#### `syn::Error`

- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:528` — `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`
  - bad: `syn::parse_str(…).map_err(…)`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Add `SynSource { source: syn::Error }`, umbrella `ErrorKind::Syn(SynSource)`, `impl From<syn::Error> for SynSource`, then replace stringifying `.map_err` with `.map_err(SynSource::from)?` (or direct `?` once `From` chain is wired).

### Neutral (manual review)

#### `syn::Error`

- [ ] `elicit_tools` — `src/lib.rs:825` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match syn::parse_str(…) { Err(…) => … }`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `elicit_trait_tools_router` — `src/lib.rs:951` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match syn::parse_str(…) { Err(…) => … }`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.
- [ ] `elicit_trait_tools_router` — `src/lib.rs:963` — `ERROR-RESOLUTION-MANUAL-REVIEW`
  - bad: `match syn::parse_str(…) { Err(…) => … }`
  - good: `syn::parse_str(…).map_err(SynSource::from)?`
  - resolution: Review typed foreign exposure — not a chain-break `map_err` or preserved propagation site.

## `elicitation_kani`

## `elicitation_rand`

### Pending infrastructure (good code after `From` wiring)

#### `csv::Error`

- [ ] `verification::runner::write_results_csv` — `src/verification/runner.rs:141` — `ERROR-RESOLUTION-ADD-INFRA-THEN-QUESTION-MARK`
  - bad: `writer.flush(…)?`
  - good: `writer.flush(…)?`
  - resolution: Add `CsvSource`, umbrella `ErrorKind::Csv(CsvSource)`, and `impl From<csv::Error> for CsvSource` (+ `From<CsvSource> for ErrorKind`) so `writer.flush(…)?` preserves the foreign error in `source`.

