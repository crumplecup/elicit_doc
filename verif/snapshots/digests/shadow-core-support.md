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

# Target support by upstream crate

_Core metrics come from impl coverage when `elicitation_impl` is true; shadow-only targets use shadow-dep inventory for wrapper coverage._
Core trenchcoats use distinct wrapper names; shadow crates reuse upstream bare names.

| Upstream | Shadow | Core impl | Types | Status | OurTraitsDone | Wrapper-covered | Core coverage |
|----------|--------|-----------|------:|--------|--------------:|----------------:|--------------:|
| `accesskit` | `elicit_accesskit` | yes | 35 | CoreTracked | 32 | 0 | 91.4% |
| `axum` | `elicit_axum` | no | 122 | ShadowOnly | — | 0 | 0.0% |
| `bevy` | `elicit_bevy` | yes | 16 | CoreTracked | 1 | 1 | 6.2% |
| `chrono` | `elicit_chrono` | yes | 42 | CoreTracked | 38 | 12 | 90.5% |
| `clap` | `elicit_clap` | yes | 4 | CoreTracked | 0 | 0 | 0.0% |
| `csv` | `elicit_csv` | yes | 28 | CoreTracked | 3 | 3 | 10.7% |
| `egui` | `elicit_egui` | yes | 234 | CoreTracked | 19 | 14 | 8.1% |
| `geo` | `elicit_geo` | yes | 74 | CoreTracked | 0 | 0 | 0.0% |
| `geo-types` | `elicit_geo_types` | yes | 16 | CoreTracked | 1 | 1 | 6.2% |
| `geojson` | `elicit_geojson` | yes | 20 | CoreTracked | 9 | 1 | 45.0% |
| `georaster` | `elicit_georaster` | yes | 7 | CoreTracked | 5 | 0 | 71.4% |
| `jiff` | `elicit_jiff` | yes | 90 | CoreTracked | 3 | 0 | 3.3% |
| `leptos` | `elicit_leptos` | no | 0 | Missing | — | 0 | 0.0% |
| `polars` | `elicit_polars` | no | 0 | Missing | — | 0 | 0.0% |
| `proj` | `elicit_proj` | yes | 48 | CoreTracked | 0 | 0 | 0.0% |
| `ratatui` | `elicit_ratatui` | yes | 65 | CoreTracked | 0 | 0 | 0.0% |
| `redb` | `elicit_redb` | yes | 41 | CoreTracked | 0 | 0 | 0.0% |
| `regex` | `elicit_regex` | yes | 1 | CoreTracked | 0 | 0 | 0.0% |
| `reqwest` | `elicit_reqwest` | yes | 36 | CoreTracked | 21 | 6 | 58.3% |
| `rstar` | `elicit_rstar` | yes | 17 | CoreTracked | 0 | 0 | 0.0% |
| `serde` | `elicit_serde` | yes | 0 | CoreTracked | 0 | 0 | 0.0% |
| `serde_json` | `elicit_serde_json` | yes | 26 | CoreTracked | 1 | 0 | 3.8% |
| `sqlx` | `elicit_sqlx` | yes | 36 | CoreTracked | 0 | 0 | 0.0% |
| `surrealdb-types` | `elicit_surrealdb` | no | 0 | Missing | — | 0 | 0.0% |
| `time` | `elicit_time` | yes | 88 | CoreTracked | 51 | 40 | 58.0% |
| `tokio` | `elicit_tokio` | yes | 147 | CoreTracked | 0 | 0 | 0.0% |
| `toml` | `elicit_toml` | yes | 31 | CoreTracked | 0 | 0 | 0.0% |
| `tower` | `elicit_tower` | yes | 108 | CoreTracked | 0 | 0 | 0.0% |
| `uom` | `elicit_uom` | no | 3381 | ShadowOnly | — | 0 | 0.0% |
| `url` | `elicit_url` | yes | 13 | CoreTracked | 2 | 1 | 15.4% |
| `uuid` | `elicit_uuid` | yes | 13 | CoreTracked | 1 | 1 | 7.7% |
| `wgpu` | `elicit_wgpu` | yes | 207 | CoreTracked | 0 | 0 | 0.0% |
| `winit` | `elicit_winit` | yes | 74 | CoreTracked | 7 | 7 | 9.5% |
| `wkb` | `elicit_wkb` | yes | 17 | CoreTracked | 0 | 0 | 0.0% |
| `wkt` | `elicit_wkt` | yes | 15 | CoreTracked | 3 | 3 | 20.0% |

## Shadow-only targets (not wired in elicitation)

Tracked for mirror coverage; set `elicitation_impl: true` and add the dep to elicitation for full core metrics.

- `axum` ↔ `elicit_axum`: 122 types via shadow inventory
- `uom` ↔ `elicit_uom`: 3381 types via shadow inventory
