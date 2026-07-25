# Modularity checklist

_Generated: 2026-07-09_

**Open items:** 101

Large `src/` files and functions ranked by line count. The CSV inventory also lists smaller units above the inventory floor (files >= 500, functions >= 150). Checklist cutoffs: files >= 1000, functions >= 300.

## `elicit_accesskit`

### MODULARITY-FILE

- [ ] `src/node.rs` — **1149 lines**

### MODULARITY-FUNCTION

- [ ] `node::Node::from` — `src/node.rs:815` — **326 lines**

## `elicit_bevy`

### MODULARITY-FILE

- [ ] `src/render_plugin.rs` — **5288 lines**
- [ ] `src/ui.rs` — **3749 lines**
- [ ] `src/pbr.rs` — **1555 lines**
- [ ] `src/bevy_ui_bridge.rs` — **1448 lines**
- [ ] `src/window.rs` — **1432 lines**
- [ ] `src/sprite.rs` — **1405 lines**
- [ ] `src/text.rs` — **1375 lines**
- [ ] `src/camera.rs` — **1331 lines**
- [ ] `src/gis_render_backend/factories_layer.rs` — **1299 lines**
- [ ] `src/math/shapes.rs` — **1231 lines**
- [ ] `src/light.rs` — **1221 lines**
- [ ] `src/color.rs` — **1206 lines**
- [ ] `src/ui_plugin.rs` — **1202 lines**
- [ ] `src/bevy_accesskit_convert.rs` — **1026 lines**
- [ ] `src/ecs_plugin.rs` — **1024 lines**

### MODULARITY-FUNCTION

- [ ] `bevy_accesskit_convert::encode_node` — `src/bevy_accesskit_convert.rs:39` — **478 lines**
- [ ] `bevy_accesskit_convert::decode_node` — `src/bevy_accesskit_convert.rs:579` — **439 lines**
- [ ] `ui_plugin::render_node_fields` — `src/ui_plugin.rs:399` — **343 lines**

## `elicit_db`

### MODULARITY-FILE

- [ ] `src/contracts/iso_sql.rs` — **1142 lines**

## `elicit_doc`

### MODULARITY-FILE

- [ ] `src/collect/inventory.rs` — **1113 lines**

### MODULARITY-FUNCTION

- [ ] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:309` — **475 lines**
- [ ] `shadow::build::build_shadow_report` — `src/shadow/build.rs:22` — **312 lines**

## `elicit_egui`

### MODULARITY-FILE

- [ ] `src/accesskit_bridge.rs` — **3234 lines**
- [ ] `src/runtime.rs` — **1162 lines**
- [ ] `src/style_tools.rs` — **1013 lines**

### MODULARITY-FUNCTION

- [ ] `accesskit_bridge::render_node_recursive` — `src/accesskit_bridge.rs:2370` — **439 lines**
- [ ] `winit_plugin::emit_wgpu` — `src/winit_plugin.rs:215` — **305 lines**

## `elicit_gis`

### MODULARITY-FILE

- [ ] `src/contracts/render.rs` — **5404 lines**
- [ ] `src/contracts/iso_19115.rs` — **3919 lines**
- [ ] `src/types/render.rs` — **2958 lines**
- [ ] `src/contracts/iso_19111.rs` — **2540 lines**
- [ ] `src/lib.rs` — **2306 lines**
- [ ] `src/contracts/mod.rs` — **2220 lines**
- [ ] `src/contracts/ogc_sfs.rs` — **2190 lines**
- [ ] `src/contracts/rfc7946.rs` — **1915 lines**
- [ ] `src/contracts/fgdc.rs` — **1552 lines**
- [ ] `src/traits/render.rs` — **1388 lines**
- [ ] `src/traits/fgdc.rs` — **1338 lines**

## `elicit_leptos`

### MODULARITY-FILE

- [ ] `src/code.rs` — **2435 lines**
- [ ] `src/renderer.rs` — **2401 lines**
- [ ] `src/leptos_accesskit_convert.rs` — **2144 lines**

### MODULARITY-FUNCTION

- [ ] `leptos_accesskit_convert::render_node` — `src/leptos_accesskit_convert.rs:84` — **1217 lines**
- [ ] `code::LeptosCodePlugin::list_tools` — `src/code.rs:2091` — **331 lines**

## `elicit_polars`

### MODULARITY-FILE

- [ ] `src/expr.rs` — **1527 lines**

## `elicit_proofs`

### MODULARITY-FILE

- [ ] `src/kani/diag.rs` — **1011 lines**

## `elicit_ratatui`

### MODULARITY-FILE

- [ ] `src/render_backend.rs` — **2347 lines**
- [ ] `src/tui_node.rs` — **1065 lines**

## `elicit_reqwest`

### MODULARITY-FILE

- [ ] `src/plugins/workflow.rs` — **1220 lines**

## `elicit_server`

### MODULARITY-FILE

- [ ] `src/archive/nav_model.rs` — **3569 lines**
- [ ] `src/archive/types.rs` — **1967 lines**
- [ ] `src/archive/leptos_frontend.rs` — **1688 lines**
- [ ] `src/archive/backend.rs` — **1257 lines**
- [ ] `src/archive/egui_frontend.rs` — **1189 lines**

### MODULARITY-FUNCTION

- [ ] `archive::nav_model::ArchiveNavModel::build_content_nodes` — `src/archive/nav_model.rs:2212` — **1022 lines**

## `elicit_sqlx`

### MODULARITY-FILE

- [ ] `src/backend.rs` — **2842 lines**
- [ ] `src/workflow.rs` — **1978 lines**

## `elicit_temporal`

### MODULARITY-FILE

- [ ] `src/types.rs` — **2898 lines**
- [ ] `src/contracts/proof_composition.rs` — **2668 lines**
- [ ] `src/contracts/iso_8601.rs` — **1028 lines**

## `elicit_tokio`

### MODULARITY-FILE

- [ ] `src/channels.rs` — **1728 lines**

## `elicit_ui`

### MODULARITY-FILE

- [ ] `src/traits/renderer.rs` — **4452 lines**
- [ ] `src/accesskit_backend.rs` — **1791 lines**
- [ ] `src/contracts/wcag.rs` — **1421 lines**

### MODULARITY-FUNCTION

- [ ] `traits::renderer::dispatch_role` — `src/traits/renderer.rs:3056` — **1289 lines**

## `elicit_uom`

### MODULARITY-FILE

- [ ] `src/quantity.rs` — **1990 lines**

### MODULARITY-FUNCTION

- [ ] `quantity::convert_to_unit` — `src/quantity.rs:474` — **334 lines**

## `elicitation`

### MODULARITY-FILE

- [ ] `src/datetime_chrono.rs` — **7001 lines**
- [ ] `src/verification/types/datetimes.rs` — **6309 lines**
- [ ] `src/primitives/bevy_types/ui.rs` — **3811 lines**
- [ ] `src/datetime_time.rs` — **3462 lines**
- [ ] `src/verification/types/integers.rs` — **3096 lines**
- [ ] `src/primitives/bevy_types/shapes.rs` — **2086 lines**
- [ ] `src/verification/proof_helpers.rs` — **2009 lines**
- [ ] `src/emit_code.rs` — **1980 lines**
- [ ] `src/type_spec/datetime_specs.rs` — **1977 lines**
- [ ] `src/verification/types/collections.rs` — **1675 lines**
- [ ] `src/primitives/bevy_types/input.rs` — **1487 lines**
- [ ] `src/prompt_tree.rs` — **1389 lines**
- [ ] `src/contracts.rs` — **1352 lines**
- [ ] `src/primitives/tower_types/http_layers.rs` — **1348 lines**
- [ ] `src/cli/prove.rs` — **1309 lines**
- [ ] `src/type_spec/bevy_specs.rs` — **1191 lines**
- [ ] `src/verification/runner.rs` — **1133 lines**
- [ ] `src/cli/generate/proof_crate_gen.rs` — **1123 lines**
- [ ] `src/verification/mod.rs` — **1111 lines**
- [ ] `src/verification/types/floats.rs` — **1090 lines**
- [ ] `src/newtype_macro.rs` — **1040 lines**

### MODULARITY-FUNCTION

- [ ] `verification::runner::ProofHarness::all` — `src/verification/runner.rs:56` — **720 lines**
- [ ] `verification::verus_runner::VerusProof::all` — `src/verification/verus_runner.rs:37` — **478 lines**
- [ ] `cli::generate::verus_gen::generate_verus_file` — `src/cli/generate/verus_gen.rs:21` — **458 lines**

## `elicitation_creusot`

### MODULARITY-FILE

- [ ] `src/extern_specs.rs` — **1361 lines**

## `elicitation_derive`

### MODULARITY-FILE

- [ ] `src/struct_impl.rs` — **1878 lines**
- [ ] `src/lib.rs` — **1642 lines**
- [ ] `src/enum_impl.rs` — **1366 lines**
- [ ] `src/derive_to_code_literal.rs` — **1345 lines**
- [ ] `src/formal_method.rs` — **1184 lines**

### MODULARITY-FUNCTION

- [ ] `formal_method::expand` — `src/formal_method.rs:337` — **848 lines**
- [ ] `struct_impl::generate_elicit_impl_styled` — `src/struct_impl.rs:1194` — **379 lines**
- [ ] `struct_impl::expand_tuple_struct` — `src/struct_impl.rs:215` — **349 lines**

