# elicitation Coverage Summary

_Generated: 2026-07-08_

---

## Impl Coverage

| Crate | Version | Types | OurTraitsDone | MissingOurTraits | ElicitComplete | ElicitCompleteGap | ExternallyBlocked | Coverage |
|-------|---------|------:|--------------:|-----------------:|---------------:|------------------:|------------------:|---------:|
| `accesskit` | 0.24.1 | 35 | 32 | 3 | 32 | 0 | 0 | 91.4% |
| `bevy` | 0.19.0 | 16 | 1 | 15 | 0 | 0 | 0 | 6.2% |
| `chrono` | 0.4.41 | 42 | 39 | 3 | 7 | 0 | 1 | 92.9% |
| `clap` | 4.6.1 | 4 | 0 | 4 | 0 | 0 | 0 | 0.0% |
| `csv` | 1.4.0 | 28 | 5 | 23 | 0 | 0 | 0 | 17.9% |
| `egui` | 0.35.0 | 234 | 25 | 209 | 5 | 0 | 0 | 10.7% |
| `elicitation` | 0.11.1 | 1265 | 751 | 514 | 532 | 0 | 0 | 59.4% |
| `geo` | 0.33.1 | 74 | 0 | 74 | 0 | 0 | 0 | 0.0% |
| `geo-types` | 0.7.19 | 16 | 12 | 4 | 0 | 0 | 0 | 75.0% |
| `geojson` | 1.0.0 | 20 | 9 | 11 | 1 | 0 | 7 | 45.0% |
| `georaster` | 0.2.0 | 7 | 5 | 2 | 0 | 0 | 4 | 71.4% |
| `jiff` | 0.2.28 | 90 | 3 | 87 | 3 | 0 | 0 | 3.3% |
| `proj` | 0.31.0 | 48 | 1 | 47 | 0 | 0 | 0 | 2.1% |
| `ratatui` | 0.30.0 | 65 | 0 | 65 | 0 | 0 | 0 | 0.0% |
| `redb` | 4.1.0 | 41 | 5 | 36 | 0 | 0 | 0 | 12.2% |
| `regex` | 1.12.3 | 1 | 0 | 1 | 0 | 0 | 0 | 0.0% |
| `reqwest` | 0.13.4 | 36 | 25 | 11 | 1 | 0 | 15 | 69.4% |
| `rstar` | 0.13.0 | 17 | 3 | 14 | 0 | 0 | 0 | 17.6% |
| `serde` | 1.0.228 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| `serde_json` | 1.0.150 | 26 | 1 | 25 | 1 | 0 | 0 | 3.8% |
| `sqlx` | 0.8.6 | 36 | 0 | 36 | 0 | 0 | 0 | 0.0% |
| `time` | 0.3.53 | 88 | 55 | 33 | 0 | 0 | 0 | 62.5% |
| `tokio` | 1.52.3 | 147 | 0 | 147 | 0 | 0 | 0 | 0.0% |
| `toml` | 1.1.2+spec-1.1.0 | 31 | 3 | 28 | 0 | 0 | 0 | 9.7% |
| `tower` | 0.5.3 | 108 | 0 | 108 | 0 | 0 | 0 | 0.0% |
| `url` | 2.5.8 | 13 | 2 | 11 | 1 | 0 | 0 | 15.4% |
| `uuid` | 1.23.2 | 13 | 1 | 12 | 1 | 0 | 0 | 7.7% |
| `wgpu` | 29.0.3 | 207 | 0 | 207 | 0 | 0 | 0 | 0.0% |
| `winit` | 0.30.13 | 74 | 8 | 66 | 0 | 0 | 0 | 10.8% |
| `wkb` | 0.9.2 | 17 | 3 | 14 | 0 | 0 | 0 | 17.6% |
| `wkt` | 0.14.0 | 15 | 11 | 4 | 0 | 0 | 0 | 73.3% |
| **Total** | | **2814** | **1000** | **1814** | **584** | **0** | **27** | **35.5%** |

`OurTraitsDone` counts effective trait coverage. A trait counts when it is satisfied either directly on the target type or indirectly via a wrapper that deductively covers that target. Lifetime-bound types such as `Pixels<'a, R>` are still not expected to implement `Elicitation` or `ElicitIntrospect` directly because `Elicitation` requires `'static`.

`Coverage` uses that same effective-coverage rule. A type counts as covered when every elicitation-owned trait that should exist for that target is present, either directly or through wrapper coverage, even if direct `ElicitComplete` is blocked by lifetimes or the orphan rule.

`ExternallyBlocked` counts true orphan-rule blockers only: the implementable elicitation-owned traits are present, but direct `ElicitComplete` is blocked by missing `Serialize`, `Deserialize`, or `JsonSchema` on the target type. Lifetime-bound rows still count toward `Coverage` when every implementable elicitation-owned trait is present, but they are not counted as external blockers.

### Impl Gaps

| Kind | Count | Notes |
|------|------:|-------|
| MissingOurTraits | 1814 | Missing one or more elicitation-owned support traits |
| ReadyForElicitComplete | 0 | All prerequisites present; only `impl ElicitComplete` is missing |
| FeatureGatedExternal | 0 | Missing external serde/schemars traits may be unlockable with more features |
| **Total** | **1814** | |

---

## Shadow Coverage

| Upstream | Version | Shadow Crate | Covered | Drifted | Total | VerificationGaps | Coverage |
|----------|---------|-------------|--------:|--------:|------:|-----------------:|---------:|
| `accesskit` | 0.24.1 | `elicit_accesskit` | 31 | 0 | 38 | 31 | 81.6% |
| `axum` | 0.8.9 | `elicit_axum` | 0 | 0 | 190 | 0 | 0.0% |
| `bevy` | 0.19.0 | `elicit_bevy` | 10 | 3 | 172 | 12 | 7.6% |
| `chrono` | 0.4.41 | `elicit_chrono` | 40 | 0 | 62 | 38 | 64.5% |
| `clap` | 4.6.1 | `elicit_clap` | 0 | 0 | 4 | 0 | 0.0% |
| `csv` | 1.4.0 | `elicit_csv` | 2 | 2 | 33 | 0 | 12.1% |
| `egui` | 0.35.0 | `elicit_egui` | 5 | 1 | 310 | 6 | 1.9% |
| `geo` | 0.33.1 | `elicit_geo` | 0 | 0 | 199 | 0 | 0.0% |
| `geo-types` | 0.7.19 | `elicit_geo_types` | 12 | 0 | 24 | 12 | 50.0% |
| `geojson` | 1.0.0 | `elicit_geojson` | 10 | 0 | 44 | 10 | 22.7% |
| `georaster` | 0.2.0 | `elicit_georaster` | 5 | 0 | 7 | 5 | 71.4% |
| `jiff` | 0.2.28 | `elicit_jiff` | 2 | 1 | 136 | 3 | 2.2% |
| `proj` | 0.31.0 | `elicit_proj` | 0 | 0 | 89 | 0 | 0.0% |
| `ratatui` | 0.30.0 | `elicit_ratatui` | 28 | 2 | 74 | 30 | 40.5% |
| `redb` | 4.1.0 | `elicit_redb` | 15 | 0 | 51 | 15 | 29.4% |
| `regex` | 1.12.3 | `elicit_regex` | 0 | 0 | 2 | 0 | 0.0% |
| `reqwest` | 0.13.4 | `elicit_reqwest` | 29 | 1 | 50 | 25 | 60.0% |
| `rstar` | 0.13.0 | `elicit_rstar` | 3 | 0 | 25 | 1 | 12.0% |
| `serde` | 1.0.228 | `elicit_serde` | 1 | 3 | 5 | 0 | 80.0% |
| `serde_json` | 1.0.150 | `elicit_serde_json` | 1 | 0 | 44 | 1 | 2.3% |
| `sqlx` | 0.8.6 | `elicit_sqlx` | 5 | 2 | 81 | 6 | 8.6% |
| `time` | 0.3.53 | `elicit_time` | 2 | 0 | 146 | 2 | 1.4% |
| `tokio` | 1.52.3 | `elicit_tokio` | 6 | 2 | 225 | 6 | 3.6% |
| `toml` | 1.1.2+spec-1.1.0 | `elicit_toml` | 0 | 0 | 39 | 0 | 0.0% |
| `tower` | 0.5.3 | `elicit_tower` | 0 | 0 | 130 | 0 | 0.0% |
| `uom` | 0.38.0 | `elicit_uom` | 0 | 0 | 3888 | 0 | 0.0% |
| `url` | 2.5.8 | `elicit_url` | 1 | 0 | 15 | 1 | 6.7% |
| `uuid` | 1.23.2 | `elicit_uuid` | 1 | 0 | 18 | 1 | 5.6% |
| `wgpu` | 29.0.3 | `elicit_wgpu` | 0 | 0 | 238 | 0 | 0.0% |
| `winit` | 0.30.13 | `elicit_winit` | 2 | 0 | 98 | 2 | 2.0% |
| `wkb` | 0.9.2 | `elicit_wkb` | 30 | 4 | 51 | 11 | 66.7% |
| `wkt` | 0.14.0 | `elicit_wkt` | 9 | 2 | 50 | 9 | 22.0% |

### Shadow Gaps

| Kind | Count | Notes |
|------|------:|-------|
| Missing | 6265 | Upstream public item not yet shadowed |
| Drifted | 23 | Probable rename or naming drift in the shadow crate |
| PossiblyStale | 1150 | Shadow item with no matching upstream — needs audit |
| InfrastructureExtra | 1112 | Shadow-only infrastructure item — expected |
| ShadowVerificationGap | 227 | Matched shadow type exists but is not yet `ElicitComplete`-ready |
| **Total** | **8777** | |

### Skipped Shadow Crates

| Upstream | Shadow Crate | Error |
|----------|--------------|-------|
| `leptos` | `elicit_leptos` | elicit_doc: cargo invocation failed: dependency 'leptos' not found in `elicit_leptos` package metadata at src/collect/dep.rs:649 |
| `polars` | `elicit_polars` | elicit_doc: cargo invocation failed: cargo rustdoc for elicit_polars exited with exit status: 101 at src/collect/cargo.rs:89 |
| `surrealdb-types` | `elicit_surrealdb` | elicit_doc: cargo metadata error: cargo metadata error: package `elicit_surrealdb` not found in workspace at src/pipeline/fingerprint.rs:340 |

## Target Support (core + shadow)

Each row is one upstream crate from `TRACKED_TARGETS`: core impl coverage and the matching `elicit_*` shadow mirror share the same target version.

### Workspace members not in `TRACKED_TARGETS`

`elicit_proofs`, `elicit_std`

### Shadow-only targets (not wired in elicitation)

- `axum` ↔ `elicit_axum` (122 types via shadow inventory)
- `uom` ↔ `elicit_uom` (3381 types via shadow inventory)

### Per upstream target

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

