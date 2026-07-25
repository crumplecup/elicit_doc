# Allow attributes checklist

_Generated: 2026-07-09_

**Open items:** 35

Inventory of `#[allow(...)]` and `#![allow(...)]` attributes in crate `src/` and `tests/` trees. Project policy: fix root causes instead of suppressing rustc or clippy warnings.

## `elicit_proofs`

### ALLOW-ATTR-001

- [ ] `creusot::generated::archive_connection` — `src/creusot/generated/archive_connection.rs:8` — `allow(unexpected_cfgs)`
- [ ] `creusot::generated::archive_nav` — `src/creusot/generated/archive_nav.rs:8` — `allow(unexpected_cfgs)`
- [ ] `creusot::generated::archive_overlay` — `src/creusot/generated/archive_overlay.rs:8` — `allow(unexpected_cfgs)`
- [ ] `creusot::generated::archive_panel` — `src/creusot/generated/archive_panel.rs:8` — `allow(unexpected_cfgs)`
- [ ] `creusot::generated::elicitation_specs` — `src/creusot/generated/elicitation_specs.rs:7` — `allow(unexpected_cfgs)`
- [ ] `kani::gallery::level16::G16Fix::depth0` — `src/kani/gallery/level16.rs:159` — `allow(dead_code)`
- [ ] `kani::generated::archive_connection` — `src/kani/generated/archive_connection.rs:6` — `allow(unexpected_cfgs)`
- [ ] `kani::generated::archive_nav` — `src/kani/generated/archive_nav.rs:6` — `allow(unexpected_cfgs)`
- [ ] `kani::generated::archive_overlay` — `src/kani/generated/archive_overlay.rs:6` — `allow(unexpected_cfgs)`
- [ ] `kani::generated::archive_panel` — `src/kani/generated/archive_panel.rs:6` — `allow(unexpected_cfgs)`
- [ ] `<crate>` — `src/lib.rs:9` — `allow(unexpected_cfgs)`

## `elicit_server`

### ALLOW-ATTR-001

- [ ] `ledger::typestate::establish_balanced_entries` — `src/ledger/typestate.rs:379` — `allow(dead_code)`

## `elicitation`

### ALLOW-ATTR-001

- [ ] `primitives::bevy_types::input` — `src/primitives/bevy_types/input.rs:147` — `allow(missing_docs)`
- [ ] `primitives::bevy_types::input` — `src/primitives/bevy_types/input.rs:1046` — `allow(missing_docs)`
- [ ] `primitives::tuples` — `src/primitives/tuples.rs:3` — `allow(non_snake_case)`
- [ ] `primitives::winit_types::key_code::KeyCode::options` — `src/primitives/winit_types/key_code.rs:19` — `allow(clippy::too_many_lines)`
- [ ] `verification::types::verus_proofs::bool_true_simple` — `src/verification/types/verus_proofs/bool_true_simple.rs:5` — `allow(unused_imports)`
- [ ] `elicit_tools_macro_test` — `tests/elicit_tools_macro_test.rs:10` — `allow(dead_code)`
- [ ] `elicit_tools_macro_test` — `tests/elicit_tools_macro_test.rs:17` — `allow(dead_code)`
- [ ] `elicit_tools_proc_macro_test` — `tests/elicit_tools_proc_macro_test.rs:13` — `allow(dead_code)`
- [ ] `elicit_tools_proc_macro_test` — `tests/elicit_tools_proc_macro_test.rs:19` — `allow(dead_code)`
- [ ] `enum_verification_test` — `tests/enum_verification_test.rs:8` — `allow(dead_code)`
- [ ] `enum_verification_test` — `tests/enum_verification_test.rs:9` — `allow(clippy::large_enum_variant)`
- [ ] `string_style_test` — `tests/string_style_test.rs:9` — `allow(dead_code)`
- [ ] `trait_tools_test` — `tests/trait_tools_test.rs:5` — `allow(clippy::manual_async_fn)`
- [ ] `verification_coverage_test` — `tests/verification_coverage_test.rs:8` — `allow(dead_code)`

## `elicitation_creusot`

### ALLOW-ATTR-001

- [ ] `collections::verify_vec_non_empty_valid` — `src/collections.rs:23` — `allow(clippy::vec_init_then_push)`
- [ ] `ui_types::verify_heading_level_1` — `src/ui_types.rs:309` — `allow(clippy::manual_range_contains)`
- [ ] `ui_types::verify_heading_default_size` — `src/ui_types.rs:321` — `allow(clippy::manual_range_contains)`
- [ ] `ui_types::verify_progress_fraction_clamped` — `src/ui_types.rs:333` — `allow(clippy::manual_range_contains)`
- [ ] `ui_types::verify_contrast_black_white_max` — `src/ui_types.rs:708` — `allow(clippy::manual_range_contains)`

## `elicitation_derive`

### ALLOW-ATTR-001

- [ ] `formal_method` — `src/formal_method.rs:164` — `allow(dead_code)`
- [ ] `trait_reflection::params` — `src/trait_reflection/params.rs:30` — `allow(dead_code)`
- [ ] `cfg_allow_gallery_test` — `tests/cfg_allow_gallery_test.rs:42` — `allow(unexpected_cfgs)`
- [ ] `cfg_allow_gallery_test::gallery_j_fn` — `tests/cfg_allow_gallery_test.rs:88` — `allow(dead_code)`

