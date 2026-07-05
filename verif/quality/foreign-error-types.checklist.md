# Foreign error types checklist (chain breaks)

_Generated: 2026-07-05_

**Chain breaks:** 20

Sites where a std / third-party `Result` error is converted via `.map_err(…)` — the point where error-chain preservation is lost. Grouped by inferred foreign type. Full inferred inventory (including non-chain-break sites) is in `foreign-error-types.csv`. Resolution strategies live in `foreign-error-attenuation.*`.

## `serde_json::Error`

- [ ] `collect::elicit_complete::collect_elicit_complete_paths` — `src/collect/elicit_complete.rs:40` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::inventory::parse_rustdoc_json` — `src/collect/inventory.rs:19` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::methods::collect_type_methods` — `src/collect/methods.rs:50` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::methods::collect_trait_impl_map` — `src/collect/methods.rs:132` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::prereqs::collect_trait_prereqs_for_inventory` — `src/collect/prereqs.rs:51` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:154` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:12` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:34` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `pipeline::artifacts::read_json` — `src/pipeline/artifacts.rs:45` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:269` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:410` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:324` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:674` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:682` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:429` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:443` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:323` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `quality::targets::write_scan_cache` — `src/quality/targets.rs:149` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:17` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`
- [ ] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:333` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)` — rule `FOREIGN-ERROR-TYPE-SERDE-JSON-001`

