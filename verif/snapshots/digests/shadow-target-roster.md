# Tracked target roster

_Each entry in `TRACKED_TARGETS` drives shadow mirror coverage; `elicitation_impl` controls whether impl-dep core metrics run._

Excluded interface crates: `elicit_db`, `elicit_ui`, `elicit_gis`, `elicit_temporal`, `elicit_server`

## Workspace `elicit_*` members

- `elicit_accesskit`
- `elicit_axum`
- `elicit_bevy`
- `elicit_chrono`
- `elicit_clap`
- `elicit_csv`
- `elicit_db` _(interface)_
- `elicit_egui`
- `elicit_geo`
- `elicit_geo_types`
- `elicit_geojson`
- `elicit_georaster`
- `elicit_gis` _(interface)_
- `elicit_jiff`
- `elicit_leptos`
- `elicit_polars`
- `elicit_proj`
- `elicit_proofs` _(not in `TRACKED_TARGETS`)_
- `elicit_ratatui`
- `elicit_redb`
- `elicit_regex`
- `elicit_reqwest`
- `elicit_rstar`
- `elicit_serde`
- `elicit_serde_json`
- `elicit_server` _(interface)_
- `elicit_sqlx`
- `elicit_std` _(not in `TRACKED_TARGETS`)_
- `elicit_temporal` _(interface)_
- `elicit_time`
- `elicit_tokio`
- `elicit_toml`
- `elicit_tower`
- `elicit_ui` _(interface)_
- `elicit_uom`
- `elicit_url`
- `elicit_uuid`
- `elicit_wgpu`
- `elicit_winit`
- `elicit_wkb`
- `elicit_wkt`

## Workspace members not in `TRACKED_TARGETS`

- `elicit_proofs`
- `elicit_std`

_Add a `TrackedTarget` entry or classify the member as interface._

