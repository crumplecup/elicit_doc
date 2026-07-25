# Antipatterns checklist

_Generated: 2026-07-09_

**Open items:** 1235

Probe-based inventory of known antipatterns in crate `src/` trees. Underscore-prefixed function parameters often indicate trait impls that ignore required inputs. Document accepted exceptions in `verif/quality/patches/antipatterns/{crate}.json`.

## `elicit_accesskit`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `node_id::NodeId::json_schema` — `src/node_id.rs:17` — `_gen`

## `elicit_axum`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `handler::AxumHandlerPlugin::call_tool` — `src/handler.rs:425` — `_ctx`
- [ ] `response::no_content` — `src/response.rs:329` — `_p`
- [ ] `response::AxumResponsePlugin::call_tool` — `src/response.rs:435` — `_ctx`
- [ ] `router::AxumRouterPlugin::call_tool` — `src/router.rs:558` — `_ctx`
- [ ] `serve::AxumServePlugin::call_tool` — `src/serve.rs:287` — `_ctx`

## `elicit_bevy`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `app::App::json_schema` — `src/app.rs:146` — `_gen`
- [ ] `bevy_ui_bridge::BevyUiBackend::supports_role` — `src/bevy_ui_bridge.rs:98` — `_role`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_unknown` — `src/bevy_ui_bridge.rs:120` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_generic_container` — `src/bevy_ui_bridge.rs:137` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_pane` — `src/bevy_ui_bridge.rs:155` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_window` — `src/bevy_ui_bridge.rs:168` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_document` — `src/bevy_ui_bridge.rs:181` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_root_web_area` — `src/bevy_ui_bridge.rs:199` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_application` — `src/bevy_ui_bridge.rs:217` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_terminal` — `src/bevy_ui_bridge.rs:235` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_button` — `src/bevy_ui_bridge.rs:255` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_link` — `src/bevy_ui_bridge.rs:273` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_check_box` — `src/bevy_ui_bridge.rs:297` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_radio_button` — `src/bevy_ui_bridge.rs:321` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_switch` — `src/bevy_ui_bridge.rs:340` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_color_well` — `src/bevy_ui_bridge.rs:359` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_disclosure_triangle` — `src/bevy_ui_bridge.rs:376` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_combo_box` — `src/bevy_ui_bridge.rs:394` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_list_box` — `src/bevy_ui_bridge.rs:413` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_slider` — `src/bevy_ui_bridge.rs:430` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_spin_button` — `src/bevy_ui_bridge.rs:451` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_progress_indicator` — `src/bevy_ui_bridge.rs:472` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_scroll_view` — `src/bevy_ui_bridge.rs:490` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_splitter` — `src/bevy_ui_bridge.rs:507` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_text_input` — `src/bevy_ui_bridge.rs:527` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_multiline_text_input` — `src/bevy_ui_bridge.rs:546` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_text_run` — `src/bevy_ui_bridge.rs:567` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_paragraph` — `src/bevy_ui_bridge.rs:585` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_label` — `src/bevy_ui_bridge.rs:603` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_heading` — `src/bevy_ui_bridge.rs:621` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_line_break` — `src/bevy_ui_bridge.rs:639` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_blockquote` — `src/bevy_ui_bridge.rs:657` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_code` — `src/bevy_ui_bridge.rs:675` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_math` — `src/bevy_ui_bridge.rs:693` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_note` — `src/bevy_ui_bridge.rs:711` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_term` — `src/bevy_ui_bridge.rs:724` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_definition` — `src/bevy_ui_bridge.rs:742` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_image` — `src/bevy_ui_bridge.rs:762` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_figure` — `src/bevy_ui_bridge.rs:779` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_figure_caption` — `src/bevy_ui_bridge.rs:792` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_canvas` — `src/bevy_ui_bridge.rs:810` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_video` — `src/bevy_ui_bridge.rs:823` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_audio` — `src/bevy_ui_bridge.rs:836` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_main` — `src/bevy_ui_bridge.rs:851` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_navigation` — `src/bevy_ui_bridge.rs:864` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_banner` — `src/bevy_ui_bridge.rs:882` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_content_info` — `src/bevy_ui_bridge.rs:895` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_complementary` — `src/bevy_ui_bridge.rs:913` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_form` — `src/bevy_ui_bridge.rs:931` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_search` — `src/bevy_ui_bridge.rs:944` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_region` — `src/bevy_ui_bridge.rs:957` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_section` — `src/bevy_ui_bridge.rs:970` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_section_header` — `src/bevy_ui_bridge.rs:988` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_section_footer` — `src/bevy_ui_bridge.rs:1006` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_article` — `src/bevy_ui_bridge.rs:1024` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_group` — `src/bevy_ui_bridge.rs:1042` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_dialog` — `src/bevy_ui_bridge.rs:1057` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_details` — `src/bevy_ui_bridge.rs:1070` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_tooltip` — `src/bevy_ui_bridge.rs:1088` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_alert` — `src/bevy_ui_bridge.rs:1108` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_status` — `src/bevy_ui_bridge.rs:1121` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_timer` — `src/bevy_ui_bridge.rs:1134` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_list` — `src/bevy_ui_bridge.rs:1149` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_list_item` — `src/bevy_ui_bridge.rs:1162` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_description_list` — `src/bevy_ui_bridge.rs:1180` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_table` — `src/bevy_ui_bridge.rs:1200` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_row` — `src/bevy_ui_bridge.rs:1217` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_cell` — `src/bevy_ui_bridge.rs:1230` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_caption` — `src/bevy_ui_bridge.rs:1248` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_row_group` — `src/bevy_ui_bridge.rs:1266` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_tree` — `src/bevy_ui_bridge.rs:1286` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_tree_item` — `src/bevy_ui_bridge.rs:1303` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_tab` — `src/bevy_ui_bridge.rs:1323` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_tab_list` — `src/bevy_ui_bridge.rs:1341` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_tab_panel` — `src/bevy_ui_bridge.rs:1359` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_menu` — `src/bevy_ui_bridge.rs:1378` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_menu_item` — `src/bevy_ui_bridge.rs:1395` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_toolbar` — `src/bevy_ui_bridge.rs:1415` — `_id`
- [ ] `bevy_ui_bridge::BevyUiBackend::bridge_radio_group` — `src/bevy_ui_bridge.rs:1435` — `_id`
- [ ] `camera::Camera2d::from` — `src/camera.rs:914` — `_`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_vector_layer_from_geometries` — `src/gis_render_backend/factories_layer.rs:158` — `_view`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_vector_layer_from_feature_collection` — `src/gis_render_backend/factories_layer.rs:205` — `_view`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_vector_layer_from_feature_records` — `src/gis_render_backend/factories_layer.rs:254` — `_view`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_raster_layer_from_image_info` — `src/gis_render_backend/factories_layer.rs:310` — `_view`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_tile_layer` — `src/gis_render_backend/factories_layer.rs:357` — `_view`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_terrain_layer_from_image_info` — `src/gis_render_backend/factories_layer.rs:401` — `_view`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_annotation_layer` — `src/gis_render_backend/factories_layer.rs:446` — `_view`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::geographic_to_screen` — `src/gis_render_backend/meta_runtime.rs:80` — `_altitude_meters`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::features_at_screen_point` — `src/gis_render_backend/meta_runtime.rs:165` — `_scene`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::features_at_screen_point` — `src/gis_render_backend/meta_runtime.rs:166` — `_view_id`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::features_at_screen_point` — `src/gis_render_backend/meta_runtime.rs:167` — `_point`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::features_at_screen_point` — `src/gis_render_backend/meta_runtime.rs:168` — `_layer_scope`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::features_in_screen_rect` — `src/gis_render_backend/meta_runtime.rs:176` — `_scene`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::features_in_screen_rect` — `src/gis_render_backend/meta_runtime.rs:177` — `_view_id`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::features_in_screen_rect` — `src/gis_render_backend/meta_runtime.rs:178` — `_rect`
- [ ] `gis_render_backend::meta_runtime::BevyGisBackend::features_in_screen_rect` — `src/gis_render_backend/meta_runtime.rs:179` — `_layer_scope`
- [ ] `gis_render_backend::meta_structural::BevyGisBackend::view_material_families` — `src/gis_render_backend/meta_structural.rs:363` — `_view`
- [ ] `gis_render_backend::meta_structural::BevyGisBackend::layer_time_filter` — `src/gis_render_backend/meta_structural.rs:859` — `_layer`
- [ ] `gis_vector_layer_plugin::BevyGisVectorLayerPlugin::new` — `src/gis_vector_layer_plugin.rs:34` — `_proof`
- [ ] `input_focus::AutoFocus::from` — `src/input_focus.rs:171` — `_`
- [ ] `input_focus::AutoFocus::from` — `src/input_focus.rs:177` — `_`
- [ ] `pbr::ForwardDecal::from` — `src/pbr.rs:1194` — `_`
- [ ] `plugin_group::PluginGroupBuilder::json_schema` — `src/plugin_group.rs:94` — `_gen`
- [ ] `plugin_group::DefaultPlugins::json_schema` — `src/plugin_group.rs:161` — `_gen`
- [ ] `render::NoAutomaticBatching::from` — `src/render.rs:171` — `_`
- [ ] `render::OcclusionCulling::from` — `src/render.rs:248` — `_`
- [ ] `render::Hdr::from` — `src/render.rs:345` — `_`
- [ ] `render_context::BevyRenderContext::symbol_at` — `src/render_context.rs:68` — `_area`
- [ ] `render_context::BevyRenderContext::symbol_at` — `src/render_context.rs:68` — `_col`
- [ ] `render_context::BevyRenderContext::symbol_at` — `src/render_context.rs:68` — `_row`
- [ ] `render_context::BevyRenderContext::colors_at` — `src/render_context.rs:84` — `_area`
- [ ] `render_context::BevyRenderContext::colors_at` — `src/render_context.rs:84` — `_col`
- [ ] `render_context::BevyRenderContext::colors_at` — `src/render_context.rs:84` — `_row`
- [ ] `render_plugin::validate_temporal_anti_aliasing` — `src/render_plugin.rs:4025` — `_params`
- [ ] `scene::WorldInstanceReady::deserialize` — `src/scene.rs:46` — `_deserializer`
- [ ] `sprite::SpritePickingCamera::from` — `src/sprite.rs:1214` — `_`
- [ ] `text::Strikethrough::from` — `src/text.rs:964` — `_`
- [ ] `text::Underline::from` — `src/text.rs:1036` — `_`
- [ ] `time::V::deserialize::visit_map` — `src/time.rs:202` — `_map`
- [ ] `ui::InteractionDisabled::from` — `src/ui.rs:3214` — `_`
- [ ] `ui::Pressed::from` — `src/ui.rs:3242` — `_`
- [ ] `ui::Checkable::from` — `src/ui.rs:3270` — `_`
- [ ] `ui::Checked::from` — `src/ui.rs:3298` — `_`
- [ ] `ui::OverrideClip::from` — `src/ui.rs:3326` — `_`
- [ ] `ui::IsDefaultUiCamera::from` — `src/ui.rs:3354` — `_`
- [ ] `ui::Button::from` — `src/ui.rs:3439` — `_`
- [ ] `ui::Label::from` — `src/ui.rs:3468` — `_`

## `elicit_chrono`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `constructors::time_delta_zero` — `src/constructors.rs:356` — `_p`
- [ ] `constructors::time_delta_max_value` — `src/constructors.rs:484` — `_p`
- [ ] `constructors::time_delta_min_value` — `src/constructors.rs:497` — `_p`
- [ ] `constructors::local_now` — `src/constructors.rs:552` — `_p`
- [ ] `constructors::local_today` — `src/constructors.rs:563` — `_p`
- [ ] `constructors::local_from_offset` — `src/constructors.rs:575` — `_p`
- [ ] `constructors::parsed_new` — `src/constructors.rs:683` — `_p`
- [ ] `date_time_registry::DateTimeRegistryPlugin::call_tool` — `src/date_time_registry.rs:257` — `_ctx`
- [ ] `fixed_offset::FixedOffset::offset_from_local_date` — `src/fixed_offset.rs:121` — `_date`
- [ ] `fixed_offset::FixedOffset::offset_from_local_datetime` — `src/fixed_offset.rs:127` — `_dt`
- [ ] `fixed_offset::FixedOffset::offset_from_utc_date` — `src/fixed_offset.rs:133` — `_date`
- [ ] `fixed_offset::FixedOffset::offset_from_utc_datetime` — `src/fixed_offset.rs:139` — `_dt`
- [ ] `fixed_offset::FixedOffset::offset_from_local_date` — `src/fixed_offset.rs:162` — `_local`
- [ ] `fixed_offset::FixedOffset::offset_from_local_datetime` — `src/fixed_offset.rs:169` — `_local`
- [ ] `fixed_offset::FixedOffset::offset_from_utc_date` — `src/fixed_offset.rs:174` — `_utc`
- [ ] `fixed_offset::FixedOffset::offset_from_utc_datetime` — `src/fixed_offset.rs:178` — `_utc`
- [ ] `local::Local::from_offset` — `src/local.rs:83` — `_offset`
- [ ] `naive_date_iter::NaiveDateIterPlugin::call_tool` — `src/naive_date_iter.rs:264` — `_ctx`
- [ ] `naive_date_registry::NaiveDateRegistryPlugin::call_tool` — `src/naive_date_registry.rs:255` — `_ctx`
- [ ] `naive_date_time_registry::NaiveDateTimeRegistryPlugin::call_tool` — `src/naive_date_time_registry.rs:261` — `_ctx`
- [ ] `naive_time_registry::NaiveTimeRegistryPlugin::call_tool` — `src/naive_time_registry.rs:255` — `_ctx`
- [ ] `strftime_registry::StrftimeItemsPlugin::call_tool` — `src/strftime_registry.rs:189` — `_ctx`
- [ ] `utc::Utc::offset_from_local_date` — `src/utc.rs:96` — `_date`
- [ ] `utc::Utc::offset_from_local_datetime` — `src/utc.rs:102` — `_dt`
- [ ] `utc::Utc::offset_from_utc_date` — `src/utc.rs:108` — `_date`
- [ ] `utc::Utc::offset_from_utc_datetime` — `src/utc.rs:114` — `_dt`
- [ ] `utc::Utc::from_offset` — `src/utc.rs:130` — `_offset`
- [ ] `utc::Utc::offset_from_local_date` — `src/utc.rs:134` — `_local`
- [ ] `utc::Utc::offset_from_local_datetime` — `src/utc.rs:140` — `_local`
- [ ] `utc::Utc::offset_from_utc_date` — `src/utc.rs:145` — `_utc`
- [ ] `utc::Utc::offset_from_utc_datetime` — `src/utc.rs:149` — `_utc`

## `elicit_csv`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `factory::prime_csv_deserialize` — `src/factory.rs:15` — `_prefix`
- [ ] `factory::prime_csv_serialize` — `src/factory.rs:28` — `_prefix`
- [ ] `reader_builder_tools::reader_builder_new` — `src/reader_builder_tools.rs:27` — `_params`
- [ ] `reader_tools::reader_list` — `src/reader_tools.rs:363` — `_params`
- [ ] `record_tools::string_record_len` — `src/record_tools.rs:25` — `_ctx`
- [ ] `record_tools::string_record_get` — `src/record_tools.rs:45` — `_ctx`
- [ ] `record_tools::string_record_is_empty` — `src/record_tools.rs:66` — `_ctx`
- [ ] `record_tools::string_record_trim` — `src/record_tools.rs:84` — `_ctx`
- [ ] `record_tools::string_record_from_line` — `src/record_tools.rs:111` — `_ctx`
- [ ] `record_tools::byte_record_len` — `src/record_tools.rs:139` — `_ctx`
- [ ] `record_tools::byte_record_get` — `src/record_tools.rs:158` — `_ctx`
- [ ] `record_tools::byte_record_is_empty` — `src/record_tools.rs:179` — `_ctx`
- [ ] `record_tools::byte_record_trim` — `src/record_tools.rs:197` — `_ctx`
- [ ] `record_tools::byte_record_to_string_record` — `src/record_tools.rs:217` — `_ctx`
- [ ] `utility_tools::invalid_option_snippet` — `src/utility_tools.rs:23` — `_ctx`
- [ ] `utility_tools::invalid_option_snippet` — `src/utility_tools.rs:24` — `_params`
- [ ] `utility_tools::position_new` — `src/utility_tools.rs:65` — `_ctx`
- [ ] `utility_tools::result_type_alias` — `src/utility_tools.rs:85` — `_ctx`
- [ ] `utility_tools::result_type_alias` — `src/utility_tools.rs:86` — `_params`
- [ ] `writer_builder_tools::writer_builder_new` — `src/writer_builder_tools.rs:25` — `_params`
- [ ] `writer_tools::writer_list` — `src/writer_tools.rs:290` — `_params`
- [ ] `writer_tools::writer_record_count` — `src/writer_tools.rs:322` — `_ctx`
- [ ] `writer_tools::writer_record_count` — `src/writer_tools.rs:323` — `_params`

## `elicit_doc`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `quality::antipatterns::scan::AntipatternScanVisitor::visit_expr_closure` — `src/quality/antipatterns/scan.rs:252` — `_node`
- [ ] `quality::modularity::scan::ModularityScanVisitor::visit_expr_closure` — `src/quality/modularity/scan.rs:251` — `_node`

## `elicit_egui`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `accesskit_bridge::EguiBackend::supports_role` — `src/accesskit_bridge.rs:104` — `_role`
- [ ] `accesskit_bridge::EguiBackend::bridge_unknown` — `src/accesskit_bridge.rs:158` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_generic_container` — `src/accesskit_bridge.rs:190` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_pane` — `src/accesskit_bridge.rs:214` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_window` — `src/accesskit_bridge.rs:238` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_document` — `src/accesskit_bridge.rs:262` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_root_web_area` — `src/accesskit_bridge.rs:286` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_application` — `src/accesskit_bridge.rs:310` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_terminal` — `src/accesskit_bridge.rs:334` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_terminal` — `src/accesskit_bridge.rs:335` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_button` — `src/accesskit_bridge.rs:359` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_button` — `src/accesskit_bridge.rs:360` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_link` — `src/accesskit_bridge.rs:383` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_link` — `src/accesskit_bridge.rs:384` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_check_box` — `src/accesskit_bridge.rs:407` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_check_box` — `src/accesskit_bridge.rs:408` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_radio_button` — `src/accesskit_bridge.rs:432` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_radio_button` — `src/accesskit_bridge.rs:433` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_switch` — `src/accesskit_bridge.rs:457` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_switch` — `src/accesskit_bridge.rs:458` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_color_well` — `src/accesskit_bridge.rs:484` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_color_well` — `src/accesskit_bridge.rs:485` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_disclosure_triangle` — `src/accesskit_bridge.rs:508` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_disclosure_triangle` — `src/accesskit_bridge.rs:509` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_combo_box` — `src/accesskit_bridge.rs:533` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_combo_box` — `src/accesskit_bridge.rs:534` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_list_box` — `src/accesskit_bridge.rs:559` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_slider` — `src/accesskit_bridge.rs:600` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_slider` — `src/accesskit_bridge.rs:601` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_spin_button` — `src/accesskit_bridge.rs:631` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_spin_button` — `src/accesskit_bridge.rs:632` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_progress_indicator` — `src/accesskit_bridge.rs:661` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_progress_indicator` — `src/accesskit_bridge.rs:662` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_scroll_view` — `src/accesskit_bridge.rs:690` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_scroll_view` — `src/accesskit_bridge.rs:691` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_splitter` — `src/accesskit_bridge.rs:717` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_splitter` — `src/accesskit_bridge.rs:718` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_splitter` — `src/accesskit_bridge.rs:719` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_text_input` — `src/accesskit_bridge.rs:742` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_text_input` — `src/accesskit_bridge.rs:743` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_multiline_text_input` — `src/accesskit_bridge.rs:774` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_multiline_text_input` — `src/accesskit_bridge.rs:775` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_text_run` — `src/accesskit_bridge.rs:825` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_text_run` — `src/accesskit_bridge.rs:826` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_paragraph` — `src/accesskit_bridge.rs:848` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_paragraph` — `src/accesskit_bridge.rs:849` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_label` — `src/accesskit_bridge.rs:915` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_label` — `src/accesskit_bridge.rs:916` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_heading` — `src/accesskit_bridge.rs:938` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_heading` — `src/accesskit_bridge.rs:939` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_line_break` — `src/accesskit_bridge.rs:963` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_line_break` — `src/accesskit_bridge.rs:964` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_line_break` — `src/accesskit_bridge.rs:965` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_blockquote` — `src/accesskit_bridge.rs:986` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_blockquote` — `src/accesskit_bridge.rs:987` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_code` — `src/accesskit_bridge.rs:1011` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_code` — `src/accesskit_bridge.rs:1012` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_math` — `src/accesskit_bridge.rs:1034` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_math` — `src/accesskit_bridge.rs:1035` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_note` — `src/accesskit_bridge.rs:1057` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_term` — `src/accesskit_bridge.rs:1091` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_term` — `src/accesskit_bridge.rs:1092` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_definition` — `src/accesskit_bridge.rs:1114` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_definition` — `src/accesskit_bridge.rs:1115` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_image` — `src/accesskit_bridge.rs:1139` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_image` — `src/accesskit_bridge.rs:1140` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_figure` — `src/accesskit_bridge.rs:1224` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_figure` — `src/accesskit_bridge.rs:1225` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_figure_caption` — `src/accesskit_bridge.rs:1252` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_figure_caption` — `src/accesskit_bridge.rs:1253` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_canvas` — `src/accesskit_bridge.rs:1275` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_canvas` — `src/accesskit_bridge.rs:1276` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_video` — `src/accesskit_bridge.rs:1298` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_video` — `src/accesskit_bridge.rs:1299` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_audio` — `src/accesskit_bridge.rs:1321` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_audio` — `src/accesskit_bridge.rs:1322` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_main` — `src/accesskit_bridge.rs:1346` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_navigation` — `src/accesskit_bridge.rs:1370` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_banner` — `src/accesskit_bridge.rs:1394` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_content_info` — `src/accesskit_bridge.rs:1418` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_complementary` — `src/accesskit_bridge.rs:1442` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_form` — `src/accesskit_bridge.rs:1466` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_search` — `src/accesskit_bridge.rs:1492` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_region` — `src/accesskit_bridge.rs:1516` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_section` — `src/accesskit_bridge.rs:1542` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_section_header` — `src/accesskit_bridge.rs:1566` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_section_footer` — `src/accesskit_bridge.rs:1590` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_article` — `src/accesskit_bridge.rs:1614` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_group` — `src/accesskit_bridge.rs:1640` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_dialog` — `src/accesskit_bridge.rs:1694` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_dialog` — `src/accesskit_bridge.rs:1695` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_details` — `src/accesskit_bridge.rs:1722` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_tooltip` — `src/accesskit_bridge.rs:1748` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_tooltip` — `src/accesskit_bridge.rs:1749` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_alert` — `src/accesskit_bridge.rs:1771` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_alert` — `src/accesskit_bridge.rs:1772` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_status` — `src/accesskit_bridge.rs:1796` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_status` — `src/accesskit_bridge.rs:1797` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_timer` — `src/accesskit_bridge.rs:1819` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_timer` — `src/accesskit_bridge.rs:1820` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_list` — `src/accesskit_bridge.rs:1844` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_list_item` — `src/accesskit_bridge.rs:1885` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_list_item` — `src/accesskit_bridge.rs:1886` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_description_list` — `src/accesskit_bridge.rs:1907` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_description_list` — `src/accesskit_bridge.rs:1908` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_table` — `src/accesskit_bridge.rs:1937` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_row` — `src/accesskit_bridge.rs:1967` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_cell` — `src/accesskit_bridge.rs:1992` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_cell` — `src/accesskit_bridge.rs:1993` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_caption` — `src/accesskit_bridge.rs:2015` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_caption` — `src/accesskit_bridge.rs:2016` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_row_group` — `src/accesskit_bridge.rs:2038` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_tree` — `src/accesskit_bridge.rs:2064` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_tree_item` — `src/accesskit_bridge.rs:2088` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_tab` — `src/accesskit_bridge.rs:2133` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_tab` — `src/accesskit_bridge.rs:2134` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_tab_list` — `src/accesskit_bridge.rs:2155` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_tab_list` — `src/accesskit_bridge.rs:2156` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_tab_panel` — `src/accesskit_bridge.rs:2182` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_tab_panel` — `src/accesskit_bridge.rs:2183` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_menu` — `src/accesskit_bridge.rs:2211` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_menu` — `src/accesskit_bridge.rs:2212` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_menu_item` — `src/accesskit_bridge.rs:2239` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_menu_item` — `src/accesskit_bridge.rs:2240` — `_children`
- [ ] `accesskit_bridge::EguiBackend::bridge_toolbar` — `src/accesskit_bridge.rs:2261` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_toolbar` — `src/accesskit_bridge.rs:2262` — `_id`
- [ ] `accesskit_bridge::EguiBackend::bridge_radio_group` — `src/accesskit_bridge.rs:2288` — `_node`
- [ ] `accesskit_bridge::EguiBackend::bridge_radio_group` — `src/accesskit_bridge.rs:2289` — `_id`
- [ ] `render_context::EguiRenderContext::symbol_at` — `src/render_context.rs:80` — `_area`
- [ ] `render_context::EguiRenderContext::symbol_at` — `src/render_context.rs:80` — `_col`
- [ ] `render_context::EguiRenderContext::symbol_at` — `src/render_context.rs:80` — `_row`
- [ ] `render_context::EguiRenderContext::colors_at` — `src/render_context.rs:96` — `_area`
- [ ] `render_context::EguiRenderContext::colors_at` — `src/render_context.rs:96` — `_col`
- [ ] `render_context::EguiRenderContext::colors_at` — `src/render_context.rs:96` — `_row`
- [ ] `render_context::GpuPixelContext::symbol_at` — `src/render_context.rs:205` — `_area`
- [ ] `render_context::GpuPixelContext::symbol_at` — `src/render_context.rs:205` — `_col`
- [ ] `render_context::GpuPixelContext::symbol_at` — `src/render_context.rs:205` — `_row`
- [ ] `runtime::context_create` — `src/runtime.rs:141` — `_p`
- [ ] `runtime::context_list` — `src/runtime.rs:214` — `_p`
- [ ] `winit_plugin::EguiWinitPlugin::call_tool` — `src/winit_plugin.rs:932` — `_ctx`

## `elicit_geo_types`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `workflow::geometry_plugin::create_empty_collection` — `src/workflow/geometry_plugin.rs:160` — `_p`

## `elicit_gis`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `types::render::RenderBrush::json_schema` — `src/types/render.rs:38` — `_schema_gen`
- [ ] `types::render::RenderFillRule::json_schema` — `src/types/render.rs:80` — `_schema_gen`
- [ ] `types::render::RenderGradient::json_schema` — `src/types/render.rs:119` — `_schema_gen`
- [ ] `types::render::RenderAssetReference::json_schema` — `src/types/render.rs:272` — `_schema_gen`
- [ ] `types::render::RenderTileSourceDescriptor::json_schema` — `src/types/render.rs:1307` — `_schema_gen`
- [ ] `types::render::RenderAnnotationGeometryAnchor::json_schema` — `src/types/render.rs:2369` — `_schema_gen`
- [ ] `types::render::RenderGeometryPayload::json_schema` — `src/types/render.rs:2427` — `_schema_gen`
- [ ] `types::render::RenderFeatureGeometry::json_schema` — `src/types/render.rs:2445` — `_schema_gen`
- [ ] `types::render::RenderFeatureCollectionPayload::json_schema` — `src/types/render.rs:2479` — `_schema_gen`

## `elicit_leptos`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `axum_ssr::LeptosAxumPlugin::call_tool` — `src/axum_ssr.rs:977` — `_ctx`
- [ ] `bridge::LeptosAxumBridgePlugin::call_tool` — `src/bridge.rs:327` — `_ctx`
- [ ] `code::component_call_emit` — `src/code.rs:785` — `_ctx`
- [ ] `code::view_emit` — `src/code.rs:837` — `_ctx`
- [ ] `code::element_emit` — `src/code.rs:845` — `_ctx`
- [ ] `code::show_emit` — `src/code.rs:870` — `_ctx`
- [ ] `code::for_emit` — `src/code.rs:883` — `_ctx`
- [ ] `code::suspense_emit` — `src/code.rs:895` — `_ctx`
- [ ] `code::transition_emit` — `src/code.rs:907` — `_ctx`
- [ ] `code::error_boundary_emit` — `src/code.rs:923` — `_ctx`
- [ ] `code::reactive_binding_emit` — `src/code.rs:935` — `_ctx`
- [ ] `code::event_handler_emit` — `src/code.rs:952` — `_ctx`
- [ ] `code::class_binding_emit` — `src/code.rs:960` — `_ctx`
- [ ] `code::attr_binding_emit` — `src/code.rs:968` — `_ctx`
- [ ] `code::router_link_emit` — `src/code.rs:976` — `_ctx`
- [ ] `code::resource_emit` — `src/code.rs:1116` — `_ctx`
- [ ] `code::action_emit` — `src/code.rs:1129` — `_ctx`
- [ ] `code::server_action_emit` — `src/code.rs:1142` — `_ctx`
- [ ] `code::action_form_emit` — `src/code.rs:1152` — `_ctx`
- [ ] `code::use_params_emit` — `src/code.rs:1316` — `_ctx`
- [ ] `code::use_navigate_emit` — `src/code.rs:1329` — `_ctx`
- [ ] `code::redirect_emit` — `src/code.rs:1342` — `_ctx`
- [ ] `code::outlet_emit` — `src/code.rs:1349` — `_ctx`
- [ ] `code::meta_title_emit` — `src/code.rs:1357` — `_ctx`
- [ ] `code::meta_tag_emit` — `src/code.rs:1365` — `_ctx`
- [ ] `code::meta_link_emit` — `src/code.rs:1376` — `_ctx`
- [ ] `code::meta_stylesheet_emit` — `src/code.rs:1384` — `_ctx`
- [ ] `code::app_emit_cargo_toml` — `src/code.rs:1638` — `_ctx`
- [ ] `code::catalog_html_tags` — `src/code.rs:1755` — `_ctx`
- [ ] `code::catalog_leptos_components` — `src/code.rs:1766` — `_ctx`
- [ ] `code::catalog_events` — `src/code.rs:1791` — `_ctx`
- [ ] `code::catalog_prop_attrs` — `src/code.rs:1819` — `_ctx`
- [ ] `code::catalog_leptos_features` — `src/code.rs:1837` — `_ctx`
- [ ] `code::catalog_template` — `src/code.rs:1851` — `_ctx`
- [ ] `code::LeptosCodePlugin::call_tool` — `src/code.rs:2427` — `_ctx`
- [ ] `leptos_accesskit_convert::progress_html` — `src/leptos_accesskit_convert.rs:1646` — `_mode`
- [ ] `leptos_accesskit_convert::meter_html` — `src/leptos_accesskit_convert.rs:1664` — `_mode`
- [ ] `reactive::LeptosReactivePlugin::call_tool` — `src/reactive.rs:972` — `_ctx`
- [ ] `render_context::LeptosRenderContext::symbol_at` — `src/render_context.rs:76` — `_area`
- [ ] `render_context::LeptosRenderContext::symbol_at` — `src/render_context.rs:76` — `_col`
- [ ] `render_context::LeptosRenderContext::symbol_at` — `src/render_context.rs:76` — `_row`
- [ ] `render_context::LeptosRenderContext::colors_at` — `src/render_context.rs:92` — `_area`
- [ ] `render_context::LeptosRenderContext::colors_at` — `src/render_context.rs:92` — `_col`
- [ ] `render_context::LeptosRenderContext::colors_at` — `src/render_context.rs:92` — `_row`
- [ ] `render_context::WasmLeptosRenderContext::symbol_at` — `src/render_context.rs:142` — `_area`
- [ ] `render_context::WasmLeptosRenderContext::symbol_at` — `src/render_context.rs:142` — `_col`
- [ ] `render_context::WasmLeptosRenderContext::symbol_at` — `src/render_context.rs:142` — `_row`
- [ ] `render_context::WasmLeptosRenderContext::colors_at` — `src/render_context.rs:154` — `_area`
- [ ] `render_context::WasmLeptosRenderContext::colors_at` — `src/render_context.rs:154` — `_col`
- [ ] `render_context::WasmLeptosRenderContext::colors_at` — `src/render_context.rs:154` — `_row`
- [ ] `renderer::LeptosRenderer::supports_role` — `src/renderer.rs:211` — `_role`
- [ ] `renderer::LeptosRenderer::bridge_unknown` — `src/renderer.rs:259` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_generic_container` — `src/renderer.rs:281` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_pane` — `src/renderer.rs:303` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_window` — `src/renderer.rs:329` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_document` — `src/renderer.rs:355` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_root_web_area` — `src/renderer.rs:381` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_application` — `src/renderer.rs:403` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_terminal` — `src/renderer.rs:433` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_button` — `src/renderer.rs:461` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_link` — `src/renderer.rs:532` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_check_box` — `src/renderer.rs:564` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_check_box` — `src/renderer.rs:565` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_radio_button` — `src/renderer.rs:595` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_radio_button` — `src/renderer.rs:596` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_switch` — `src/renderer.rs:626` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_switch` — `src/renderer.rs:627` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_color_well` — `src/renderer.rs:657` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_color_well` — `src/renderer.rs:658` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_disclosure_triangle` — `src/renderer.rs:683` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_disclosure_triangle` — `src/renderer.rs:684` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_combo_box` — `src/renderer.rs:710` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_editable_combo_box` — `src/renderer.rs:738` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_editable_combo_box` — `src/renderer.rs:739` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_list_box` — `src/renderer.rs:764` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_slider` — `src/renderer.rs:790` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_slider` — `src/renderer.rs:791` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_spin_button` — `src/renderer.rs:818` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_spin_button` — `src/renderer.rs:819` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_progress_indicator` — `src/renderer.rs:847` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_progress_indicator` — `src/renderer.rs:848` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_scroll_bar` — `src/renderer.rs:873` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_scroll_bar` — `src/renderer.rs:874` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_scroll_view` — `src/renderer.rs:900` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_splitter` — `src/renderer.rs:926` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_text_input` — `src/renderer.rs:951` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_text_input` — `src/renderer.rs:952` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_multiline_text_input` — `src/renderer.rs:979` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_multiline_text_input` — `src/renderer.rs:980` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_text_run` — `src/renderer.rs:1009` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_paragraph` — `src/renderer.rs:1035` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_label` — `src/renderer.rs:1061` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_heading` — `src/renderer.rs:1087` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_line_break` — `src/renderer.rs:1113` — `_node`
- [ ] `renderer::LeptosRenderer::bridge_line_break` — `src/renderer.rs:1114` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_line_break` — `src/renderer.rs:1115` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_blockquote` — `src/renderer.rs:1132` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_code` — `src/renderer.rs:1158` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_math` — `src/renderer.rs:1184` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_note` — `src/renderer.rs:1211` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_term` — `src/renderer.rs:1238` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_definition` — `src/renderer.rs:1264` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_image` — `src/renderer.rs:1292` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_image` — `src/renderer.rs:1293` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_figure` — `src/renderer.rs:1318` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_figure_caption` — `src/renderer.rs:1344` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_canvas` — `src/renderer.rs:1370` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_canvas` — `src/renderer.rs:1371` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_video` — `src/renderer.rs:1392` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_video` — `src/renderer.rs:1393` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_audio` — `src/renderer.rs:1418` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_audio` — `src/renderer.rs:1419` — `_children`
- [ ] `renderer::LeptosRenderer::bridge_main` — `src/renderer.rs:1446` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_navigation` — `src/renderer.rs:1468` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_banner` — `src/renderer.rs:1490` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_content_info` — `src/renderer.rs:1516` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_complementary` — `src/renderer.rs:1542` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_form` — `src/renderer.rs:1564` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_search` — `src/renderer.rs:1586` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_region` — `src/renderer.rs:1612` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_section` — `src/renderer.rs:1638` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_section_header` — `src/renderer.rs:1664` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_section_footer` — `src/renderer.rs:1694` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_article` — `src/renderer.rs:1724` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_group` — `src/renderer.rs:1750` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_dialog` — `src/renderer.rs:1780` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_details` — `src/renderer.rs:1806` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_tooltip` — `src/renderer.rs:1832` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_alert` — `src/renderer.rs:1859` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_status` — `src/renderer.rs:1886` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_timer` — `src/renderer.rs:1913` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_list` — `src/renderer.rs:1942` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_list_item` — `src/renderer.rs:1970` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_description_list` — `src/renderer.rs:1996` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_table` — `src/renderer.rs:2020` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_row` — `src/renderer.rs:2041` — `_node`
- [ ] `renderer::LeptosRenderer::bridge_row` — `src/renderer.rs:2042` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_cell` — `src/renderer.rs:2061` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_caption` — `src/renderer.rs:2087` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_row_group` — `src/renderer.rs:2112` — `_node`
- [ ] `renderer::LeptosRenderer::bridge_row_group` — `src/renderer.rs:2113` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_tree` — `src/renderer.rs:2134` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_tree_item` — `src/renderer.rs:2160` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_tab` — `src/renderer.rs:2189` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_tab_list` — `src/renderer.rs:2226` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_tab_panel` — `src/renderer.rs:2252` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_menu` — `src/renderer.rs:2280` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_menu_item` — `src/renderer.rs:2306` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_toolbar` — `src/renderer.rs:2333` — `_id`
- [ ] `renderer::LeptosRenderer::bridge_radio_group` — `src/renderer.rs:2359` — `_id`

## `elicit_polars`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `backend::PolarsDbBackend::execute` — `src/backend.rs:156` — `_params`
- [ ] `backend::PolarsDbBackend::query_rows` — `src/backend.rs:176` — `_params`
- [ ] `backend::PolarsDbBackend::explain` — `src/backend.rs:194` — `_analyze`
- [ ] `backend::PolarsDbBackend::execute_in_transaction` — `src/backend.rs:214` — `_params`
- [ ] `backend::PolarsDbBackend::execute_in_transaction` — `src/backend.rs:215` — `_isolation`
- [ ] `backend::PolarsDbBackend::create_table` — `src/backend.rs:243` — `_schema`
- [ ] `backend::PolarsDbBackend::drop_table` — `src/backend.rs:264` — `_schema`
- [ ] `backend::PolarsDbBackend::drop_table` — `src/backend.rs:266` — `_cascade`
- [ ] `backend::PolarsDbBackend::list_tables` — `src/backend.rs:277` — `_schema`
- [ ] `backend::PolarsDbBackend::inspect_table` — `src/backend.rs:298` — `_schema`
- [ ] `backend::PolarsDbBackend::add_column` — `src/backend.rs:337` — `_schema`
- [ ] `backend::PolarsDbBackend::drop_column` — `src/backend.rs:365` — `_schema`
- [ ] `backend::PolarsDbBackend::rename_table` — `src/backend.rs:392` — `_schema`
- [ ] `backend::PolarsDbBackend::truncate_table` — `src/backend.rs:418` — `_schema`
- [ ] `backend::PolarsDbBackend::create_schema` — `src/backend.rs:447` — `_name`
- [ ] `backend::PolarsDbBackend::drop_schema` — `src/backend.rs:456` — `_name`
- [ ] `backend::PolarsDbBackend::drop_schema` — `src/backend.rs:457` — `_cascade`
- [ ] `backend::PolarsDbBackend::schema_info` — `src/backend.rs:470` — `_name`
- [ ] `backend::PolarsDbBackend::savepoint` — `src/backend.rs:566` — `_handle`
- [ ] `backend::PolarsDbBackend::savepoint` — `src/backend.rs:566` — `_name`
- [ ] `backend::PolarsDbBackend::rollback_to_savepoint` — `src/backend.rs:574` — `_handle`
- [ ] `backend::PolarsDbBackend::rollback_to_savepoint` — `src/backend.rs:575` — `_name`
- [ ] `dataframe::df_list` — `src/dataframe.rs:855` — `_p`
- [ ] `dataframe::PolarsDataFramePlugin::call_tool` — `src/dataframe.rs:925` — `_ctx`
- [ ] `expr::expr_all_columns` — `src/expr.rs:630` — `_p`
- [ ] `expr::expr_first_col` — `src/expr.rs:650` — `_p`
- [ ] `expr::expr_last_col` — `src/expr.rs:670` — `_p`
- [ ] `expr::expr_count_all` — `src/expr.rs:690` — `_p`
- [ ] `expr::expr_list` — `src/expr.rs:1437` — `_p`
- [ ] `expr::PolarsExprPlugin::call_tool` — `src/expr.rs:1505` — `_ctx`
- [ ] `pipeline::pipeline_list` — `src/pipeline.rs:490` — `_p`
- [ ] `pipeline::PolarsPipelinePlugin::call_tool` — `src/pipeline.rs:552` — `_ctx`
- [ ] `sql::sql_new_context` — `src/sql.rs:157` — `_p`
- [ ] `sql::sql_list` — `src/sql.rs:281` — `_p`
- [ ] `sql::PolarsSqlPlugin::call_tool` — `src/sql.rs:324` — `_ctx`

## `elicit_proofs`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `creusot::generated::archive_connection::archive_connection_consistent_creusot_logic` — `src/creusot/generated/archive_connection.rs:23` — `_state`
- [ ] `creusot::vsm_invariants::archive_connection_consistent` — `src/creusot/vsm_invariants.rs:69` — `_state`
- [ ] `kani::gallery::level0::g_unit_consistent` — `src/kani/gallery/level0.rs:38` — `_`
- [ ] `kani::gallery::level10::trivial_transition` — `src/kani/gallery/level10.rs:54` — `_proof`
- [ ] `kani::gallery::level11::mini_ok` — `src/kani/gallery/level11.rs:81` — `_s`
- [ ] `kani::gallery::level11::gallery11c_aps_step` — `src/kani/gallery/level11.rs:135` — `_state`
- [ ] `kani::gallery::level11::gallery11d_aps_step` — `src/kani/gallery/level11.rs:145` — `_state`
- [ ] `kani::gallery::level12::gallery12a_spec_fn` — `src/kani/gallery/level12.rs:53` — `_state`
- [ ] `kani::gallery::level12::gallery12b_drop_fn` — `src/kani/gallery/level12.rs:64` — `_state`
- [ ] `kani::gallery::level12::gallery12c_established_fn` — `src/kani/gallery/level12.rs:75` — `_state`
- [ ] `kani::gallery::level12::gallery12d_real_column_detail_fn` — `src/kani/gallery/level12.rs:92` — `_state`
- [ ] `kani::gallery::level12::gallery12e_panel_loading_fn` — `src/kani/gallery/level12.rs:107` — `_state`
- [ ] `kani::gallery::level13::g13_consistent` — `src/kani/gallery/level13.rs:76` — `_`
- [ ] `kani::gallery::level13::g13a_callee` — `src/kani/gallery/level13.rs:97` — `_state`
- [ ] `kani::gallery::level13::g13a_contracted_fn` — `src/kani/gallery/level13.rs:107` — `_state`
- [ ] `kani::gallery::level13::g13b_callee` — `src/kani/gallery/level13.rs:123` — `_state`
- [ ] `kani::gallery::level13::g13b_contracted_fn` — `src/kani/gallery/level13.rs:132` — `_state`
- [ ] `kani::gallery::level14::g14_consistent` — `src/kani/gallery/level14.rs:123` — `_outcome`
- [ ] `kani::gallery::level15::g15_consistent` — `src/kani/gallery/level15.rs:92` — `_s`
- [ ] `kani::gallery::level17::g17_permissive_consistent` — `src/kani/gallery/level17.rs:160` — `_s`
- [ ] `kani::gallery::level2::g_str_consistent_cheap` — `src/kani/gallery/level2.rs:65` — `_`
- [ ] `kani::gallery::level4::unit_consistent` — `src/kani/gallery/level4.rs:169` — `_`
- [ ] `kani::gallery::level4::unit_consistent8` — `src/kani/gallery/level4.rs:173` — `_`
- [ ] `kani::gallery::level4::unit_consistent16` — `src/kani/gallery/level4.rs:177` — `_`
- [ ] `kani::gallery::level5::f64_two_consistent` — `src/kani/gallery/level5.rs:63` — `_`
- [ ] `kani::gallery::level5::f64_4_consistent` — `src/kani/gallery/level5.rs:118` — `_`
- [ ] `kani::gallery::level5::f64_8_consistent` — `src/kani/gallery/level5.rs:179` — `_`
- [ ] `kani::gallery::level5::plan_consistent` — `src/kani/gallery/level5.rs:269` — `_`
- [ ] `kani::gallery::level5::plan_to_unit` — `src/kani/gallery/level5.rs:301` — `_s`
- [ ] `kani::gallery::level6::drop_to_unit` — `src/kani/gallery/level6.rs:282` — `_s`
- [ ] `kani::gallery::level7::explain_to_unit` — `src/kani/gallery/level7.rs:513` — `_s`

## `elicit_ratatui`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `render_backend::RatatuiBackend::supports_role` — `src/render_backend.rs:251` — `_role`
- [ ] `render_backend::RatatuiBackend::bridge_unknown` — `src/render_backend.rs:320` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_generic_container` — `src/render_backend.rs:344` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_generic_container` — `src/render_backend.rs:345` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_pane` — `src/render_backend.rs:363` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_pane` — `src/render_backend.rs:364` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_window` — `src/render_backend.rs:383` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_window` — `src/render_backend.rs:384` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_document` — `src/render_backend.rs:432` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_document` — `src/render_backend.rs:433` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_root_web_area` — `src/render_backend.rs:451` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_root_web_area` — `src/render_backend.rs:452` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_application` — `src/render_backend.rs:470` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_application` — `src/render_backend.rs:471` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_terminal` — `src/render_backend.rs:490` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_terminal` — `src/render_backend.rs:491` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_button` — `src/render_backend.rs:510` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_button` — `src/render_backend.rs:511` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_link` — `src/render_backend.rs:542` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_link` — `src/render_backend.rs:543` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_check_box` — `src/render_backend.rs:575` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_check_box` — `src/render_backend.rs:576` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_radio_button` — `src/render_backend.rs:611` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_radio_button` — `src/render_backend.rs:612` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_switch` — `src/render_backend.rs:647` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_switch` — `src/render_backend.rs:648` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_color_well` — `src/render_backend.rs:683` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_color_well` — `src/render_backend.rs:684` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_disclosure_triangle` — `src/render_backend.rs:714` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_disclosure_triangle` — `src/render_backend.rs:715` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_combo_box` — `src/render_backend.rs:750` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_combo_box` — `src/render_backend.rs:751` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_list_box` — `src/render_backend.rs:781` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_slider` — `src/render_backend.rs:827` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_slider` — `src/render_backend.rs:828` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_spin_button` — `src/render_backend.rs:864` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_spin_button` — `src/render_backend.rs:865` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_progress_indicator` — `src/render_backend.rs:895` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_progress_indicator` — `src/render_backend.rs:896` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_scroll_view` — `src/render_backend.rs:930` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_scroll_view` — `src/render_backend.rs:931` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_splitter` — `src/render_backend.rs:949` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_splitter` — `src/render_backend.rs:950` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_splitter` — `src/render_backend.rs:951` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_text_input` — `src/render_backend.rs:982` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_text_input` — `src/render_backend.rs:983` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_text_run` — `src/render_backend.rs:1047` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_text_run` — `src/render_backend.rs:1048` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_paragraph` — `src/render_backend.rs:1065` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_paragraph` — `src/render_backend.rs:1066` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_label` — `src/render_backend.rs:1131` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_label` — `src/render_backend.rs:1132` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_heading` — `src/render_backend.rs:1149` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_heading` — `src/render_backend.rs:1150` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_line_break` — `src/render_backend.rs:1181` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_line_break` — `src/render_backend.rs:1182` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_line_break` — `src/render_backend.rs:1183` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_blockquote` — `src/render_backend.rs:1212` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_blockquote` — `src/render_backend.rs:1213` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_code` — `src/render_backend.rs:1243` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_code` — `src/render_backend.rs:1244` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_math` — `src/render_backend.rs:1261` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_math` — `src/render_backend.rs:1262` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_note` — `src/render_backend.rs:1279` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_term` — `src/render_backend.rs:1304` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_term` — `src/render_backend.rs:1305` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_definition` — `src/render_backend.rs:1322` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_definition` — `src/render_backend.rs:1323` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_image` — `src/render_backend.rs:1342` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_image` — `src/render_backend.rs:1343` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_figure` — `src/render_backend.rs:1382` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_figure` — `src/render_backend.rs:1383` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_figure_caption` — `src/render_backend.rs:1402` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_figure_caption` — `src/render_backend.rs:1403` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_canvas` — `src/render_backend.rs:1420` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_canvas` — `src/render_backend.rs:1421` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_video` — `src/render_backend.rs:1451` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_video` — `src/render_backend.rs:1452` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_audio` — `src/render_backend.rs:1482` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_audio` — `src/render_backend.rs:1483` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_main` — `src/render_backend.rs:1515` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_main` — `src/render_backend.rs:1516` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_navigation` — `src/render_backend.rs:1534` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_navigation` — `src/render_backend.rs:1535` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_banner` — `src/render_backend.rs:1554` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_banner` — `src/render_backend.rs:1555` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_content_info` — `src/render_backend.rs:1581` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_content_info` — `src/render_backend.rs:1582` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_complementary` — `src/render_backend.rs:1600` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_complementary` — `src/render_backend.rs:1601` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_form` — `src/render_backend.rs:1619` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_form` — `src/render_backend.rs:1620` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_search` — `src/render_backend.rs:1638` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_search` — `src/render_backend.rs:1639` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_region` — `src/render_backend.rs:1657` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_region` — `src/render_backend.rs:1658` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_section` — `src/render_backend.rs:1676` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_section` — `src/render_backend.rs:1677` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_section_header` — `src/render_backend.rs:1695` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_section_header` — `src/render_backend.rs:1696` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_section_footer` — `src/render_backend.rs:1714` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_section_footer` — `src/render_backend.rs:1715` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_article` — `src/render_backend.rs:1733` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_article` — `src/render_backend.rs:1734` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_group` — `src/render_backend.rs:1757` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_group` — `src/render_backend.rs:1758` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_dialog` — `src/render_backend.rs:1793` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_dialog` — `src/render_backend.rs:1794` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_details` — `src/render_backend.rs:1812` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_details` — `src/render_backend.rs:1813` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_tooltip` — `src/render_backend.rs:1832` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_tooltip` — `src/render_backend.rs:1833` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_alert` — `src/render_backend.rs:1850` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_alert` — `src/render_backend.rs:1851` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_status` — `src/render_backend.rs:1881` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_status` — `src/render_backend.rs:1882` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_timer` — `src/render_backend.rs:1899` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_timer` — `src/render_backend.rs:1900` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_list` — `src/render_backend.rs:1919` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_list_item` — `src/render_backend.rs:1965` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_list_item` — `src/render_backend.rs:1966` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_description_list` — `src/render_backend.rs:1982` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_description_list` — `src/render_backend.rs:1983` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_table` — `src/render_backend.rs:2004` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_row` — `src/render_backend.rs:2062` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_row` — `src/render_backend.rs:2063` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_cell` — `src/render_backend.rs:2082` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_cell` — `src/render_backend.rs:2083` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_caption` — `src/render_backend.rs:2100` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_caption` — `src/render_backend.rs:2101` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_row_group` — `src/render_backend.rs:2117` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_row_group` — `src/render_backend.rs:2118` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_tree` — `src/render_backend.rs:2138` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_tree` — `src/render_backend.rs:2139` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_tree_item` — `src/render_backend.rs:2158` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_tree_item` — `src/render_backend.rs:2159` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_tab` — `src/render_backend.rs:2196` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_tab` — `src/render_backend.rs:2197` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_tab_list` — `src/render_backend.rs:2213` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_tab_list` — `src/render_backend.rs:2214` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_tab_panel` — `src/render_backend.rs:2254` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_tab_panel` — `src/render_backend.rs:2255` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_menu` — `src/render_backend.rs:2275` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_menu` — `src/render_backend.rs:2276` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_menu_item` — `src/render_backend.rs:2295` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_menu_item` — `src/render_backend.rs:2296` — `_children`
- [ ] `render_backend::RatatuiBackend::bridge_toolbar` — `src/render_backend.rs:2312` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_toolbar` — `src/render_backend.rs:2313` — `_id`
- [ ] `render_backend::RatatuiBackend::bridge_radio_group` — `src/render_backend.rs:2331` — `_node`
- [ ] `render_backend::RatatuiBackend::bridge_radio_group` — `src/render_backend.rs:2332` — `_id`
- [ ] `state::list_state::list_state_new` — `src/state/list_state.rs:41` — `_p`
- [ ] `state::table_state::table_state_new` — `src/state/table_state.rs:37` — `_p`
- [ ] `tui_accesskit_convert::erd_ascii_art` — `src/tui_accesskit_convert.rs:530` — `_figure`

## `elicit_regex`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `regex_type::Regex::json_schema` — `src/regex_type.rs:21` — `_gen`

## `elicit_reqwest`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `plugin::Plugin::call_tool` — `src/plugin.rs:194` — `_ctx`
- [ ] `plugins::header_map::hm_new` — `src/plugins/header_map.rs:145` — `_p`
- [ ] `plugins::header_map::hm_clear` — `src/plugins/header_map.rs:348` — `_p`
- [ ] `plugins::request_builder::RequestBuilderPlugin::call_tool` — `src/plugins/request_builder.rs:251` — `_ctx`
- [ ] `types::method_json_schema` — `src/types.rs:16` — `_gen`
- [ ] `types::status_code_json_schema` — `src/types.rs:23` — `_gen`
- [ ] `types::version_json_schema` — `src/types.rs:32` — `_gen`
- [ ] `types::header_map_json_schema` — `src/types.rs:40` — `_gen`

## `elicit_serde_json`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `workflow::ObjectJson::merge` — `src/workflow.rs:300` — `_proof`
- [ ] `workflow::FocusedJson::update` — `src/workflow.rs:352` — `_proof`

## `elicit_server`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `archive::display::admin_snapshot::AdminSnapshot::root_role` — `src/archive/display/admin_snapshot.rs:48` — `_mode`
- [ ] `archive::display::ddl::DdlDescriptor::root_role` — `src/archive/display/ddl.rs:38` — `_mode`
- [ ] `archive::display::ddl::DdlDescriptor::to_ak_nodes` — `src/archive/display/ddl.rs:42` — `_mode`
- [ ] `archive::display::erd::ErdColumn::root_role` — `src/archive/display/erd.rs:40` — `_mode`
- [ ] `archive::display::erd::ErdColumn::to_ak_nodes` — `src/archive/display/erd.rs:44` — `_mode`
- [ ] `archive::display::erd::ErdNode::root_role` — `src/archive/display/erd.rs:93` — `_mode`
- [ ] `archive::display::erd::ErdNode::to_ak_nodes` — `src/archive/display/erd.rs:97` — `_mode`
- [ ] `archive::display::erd::ErdEdge::root_role` — `src/archive/display/erd.rs:146` — `_mode`
- [ ] `archive::display::erd::ErdEdge::to_ak_nodes` — `src/archive/display/erd.rs:150` — `_mode`
- [ ] `archive::display::explain_node::ExplainPlan::root_role` — `src/archive/display/explain_node.rs:42` — `_mode`
- [ ] `archive::display::explain_node::ExplainPlan::to_ak_nodes` — `src/archive/display/explain_node.rs:46` — `_mode`
- [ ] `archive::display::kv::KvTableDescriptor::root_role` — `src/archive/display/kv.rs:46` — `_mode`
- [ ] `archive::display::kv::KvTableDescriptor::to_ak_nodes` — `src/archive/display/kv.rs:50` — `_mode`
- [ ] `archive::display::kv::KvEntryDescriptor::root_role` — `src/archive/display/kv.rs:85` — `_mode`
- [ ] `archive::display::kv::KvEntryDescriptor::to_ak_nodes` — `src/archive/display/kv.rs:89` — `_mode`
- [ ] `archive::display::kv::KvSnapshotDescriptor::root_role` — `src/archive/display/kv.rs:228` — `_mode`
- [ ] `archive::display::kv::KvSnapshotDescriptor::to_ak_nodes` — `src/archive/display/kv.rs:232` — `_mode`
- [ ] `archive::display::kv::KvStatsDescriptor::root_role` — `src/archive/display/kv.rs:267` — `_mode`
- [ ] `archive::display::kv::KvStatsDescriptor::to_ak_nodes` — `src/archive/display/kv.rs:271` — `_mode`
- [ ] `archive::display::monitor_snapshot::MonitorSnapshot::root_role` — `src/archive/display/monitor_snapshot.rs:40` — `_mode`
- [ ] `archive::display::staged_edit::StagedEdit::root_role` — `src/archive/display/staged_edit.rs:38` — `_mode`
- [ ] `archive::display::staged_edit::StagedEdit::to_ak_nodes` — `src/archive/display/staged_edit.rs:42` — `_mode`
- [ ] `archive::display::table_inspection::TableInspection::root_role` — `src/archive/display/table_inspection.rs:44` — `_mode`
- [ ] `archive::egui_frontend::render_egui_from_ir` — `src/archive/egui_frontend.rs:398` — `_proof`
- [ ] `archive::egui_frontend::ArchiveEguiApp::window_event` — `src/archive/egui_frontend.rs:788` — `_id`
- [ ] `archive::egui_frontend::ArchiveEguiApp::about_to_wait` — `src/archive/egui_frontend.rs:902` — `_event_loop`
- [ ] `archive::leptos_frontend::render_leptos_from_ir` — `src/archive/leptos_frontend.rs:104` — `_proof`
- [ ] `archive::vsm::connection::archive_connection_consistent` — `src/archive/vsm/connection.rs:103` — `_state`
- [ ] `archive::vsm::connection::begin_connect_sql` — `src/archive/vsm/connection.rs:132` — `_state`
- [ ] `archive::vsm::connection::begin_connect_kv` — `src/archive/vsm/connection.rs:153` — `_state`
- [ ] `archive::vsm::connection::finish_connect_sql` — `src/archive/vsm/connection.rs:173` — `_state`
- [ ] `archive::vsm::connection::finish_connect_kv` — `src/archive/vsm/connection.rs:187` — `_state`
- [ ] `archive::vsm::connection::disconnect` — `src/archive/vsm/connection.rs:201` — `_state`
- [ ] `archive::vsm::connection::connection_error` — `src/archive/vsm/connection.rs:232` — `_state`
- [ ] `archive::vsm::nav::load_nav` — `src/archive/vsm/nav.rs:117` — `_state`
- [ ] `archive::vsm::nav::nav_loaded` — `src/archive/vsm/nav.rs:127` — `_state`
- [ ] `archive::vsm::nav::nav_refresh` — `src/archive/vsm/nav.rs:159` — `_state`
- [ ] `archive::vsm::overlay::close_overlay` — `src/archive/vsm/overlay.rs:118` — `_state`
- [ ] `archive::vsm::overlay::open_help` — `src/archive/vsm/overlay.rs:128` — `_state`
- [ ] `archive::vsm::overlay::open_export_picker` — `src/archive/vsm/overlay.rs:138` — `_state`
- [ ] `archive::vsm::overlay::open_save_prompt` — `src/archive/vsm/overlay.rs:191` — `_state`
- [ ] `archive::vsm::overlay::open_saved_browser` — `src/archive/vsm/overlay.rs:241` — `_state`
- [ ] `archive::vsm::panel::column_detail` — `src/archive/vsm/panel.rs:324` — `_state`
- [ ] `archive::vsm::panel::panel_loading` — `src/archive/vsm/panel.rs:334` — `_state`
- [ ] `archive::vsm::panel::panel_error` — `src/archive/vsm/panel.rs:346` — `_state`
- [ ] `archive::vsm::panel::data_grid_ready` — `src/archive/vsm/panel.rs:359` — `_state`
- [ ] `archive::vsm::panel::open_sql_editor` — `src/archive/vsm/panel.rs:481` — `_state`
- [ ] `archive::vsm::panel::open_export_panel` — `src/archive/vsm/panel.rs:500` — `_state`
- [ ] `archive::vsm::panel::open_help_panel` — `src/archive/vsm/panel.rs:519` — `_state`
- [ ] `archive::vsm::panel::open_saved_panel` — `src/archive/vsm/panel.rs:529` — `_state`
- [ ] `archive::vsm::panel::open_connection_editor` — `src/archive/vsm/panel.rs:547` — `_state`
- [ ] `archive::vsm::panel::ddl_ready` — `src/archive/vsm/panel.rs:567` — `_state`
- [ ] `archive::vsm::panel::history_ready` — `src/archive/vsm/panel.rs:646` — `_state`
- [ ] `archive::vsm::panel::saved_ready` — `src/archive/vsm/panel.rs:664` — `_state`
- [ ] `archive::vsm::panel::monitor_ready` — `src/archive/vsm/panel.rs:682` — `_state`
- [ ] `archive::vsm::panel::admin_ready` — `src/archive/vsm/panel.rs:701` — `_state`
- [ ] `archive::vsm::panel::erd_ready` — `src/archive/vsm/panel.rs:720` — `_state`
- [ ] `archive::vsm::panel::constraints_ready` — `src/archive/vsm/panel.rs:743` — `_state`
- [ ] `archive::vsm::panel::indexes_ready` — `src/archive/vsm/panel.rs:766` — `_state`

## `elicit_sqlx`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `backend::SqlxDbBackend::drop_function` — `src/backend.rs:1410` — `_arg_types`
- [ ] `backend::SqlxDbBackend::drop_procedure` — `src/backend.rs:1487` — `_arg_types`
- [ ] `backend::SqlxDbBackend::routine_info` — `src/backend.rs:1772` — `_arg_types`
- [ ] `backend::SqlxDbBackend::configure_streaming_replication` — `src/backend.rs:2670` — `_max_wal_senders`
- [ ] `backend::SqlxDbBackend::configure_logical_replication` — `src/backend.rs:2695` — `_max_replication_slots`
- [ ] `column::AnyColumn::deserialize` — `src/column.rs:50` — `_d`
- [ ] `error::SqlxError::deserialize` — `src/error.rs:54` — `_d`
- [ ] `plugin::SqlxPlugin::call_tool` — `src/plugin.rs:113` — `_ctx`
- [ ] `row::AnyRow::json_schema` — `src/row.rs:29` — `_gen`
- [ ] `row::AnyRow::deserialize` — `src/row.rs:136` — `_d`
- [ ] `row::AnyRow::elicit` — `src/row.rs:155` — `_communicator`
- [ ] `type_info::AnyTypeInfo::deserialize` — `src/type_info.rs:43` — `_d`
- [ ] `workflow::WfDisconnectEmit::emit_code` — `src/workflow.rs:1010` — `_p`
- [ ] `workflow::WfBeginEmit::emit_code` — `src/workflow.rs:1066` — `_p`
- [ ] `workflow::WfCommitEmit::emit_code` — `src/workflow.rs:1076` — `_p`
- [ ] `workflow::WfRollbackEmit::emit_code` — `src/workflow.rs:1084` — `_p`
- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1882` — `_ctx`

## `elicit_time`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `offset_date_time::OffsetDateTime::json_schema` — `src/offset_date_time.rs:21` — `_gen`
- [ ] `primitive_date_time::PrimitiveDateTime::json_schema` — `src/primitive_date_time.rs:26` — `_gen`

## `elicit_tokio`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `channels::channel_oneshot_create` — `src/channels.rs:902` — `_p`
- [ ] `channels::TokioChannelPlugin::call_tool` — `src/channels.rs:1706` — `_ctx`
- [ ] `io::TokioIoPlugin::call_tool` — `src/io.rs:329` — `_ctx`
- [ ] `io_copy::TokioIoCopyPlugin::call_tool` — `src/io_copy.rs:288` — `_ctx`
- [ ] `net::TokioNetPlugin::call_tool` — `src/net.rs:907` — `_ctx`
- [ ] `process::process_run` — `src/process.rs:361` — `_ctx`
- [ ] `process::TokioProcessPlugin::call_tool` — `src/process.rs:730` — `_ctx`
- [ ] `runtime::runtime_build_current_thread` — `src/runtime.rs:334` — `_p`
- [ ] `runtime::runtime_build_multi_thread` — `src/runtime.rs:349` — `_p`
- [ ] `runtime::runtime_block_on` — `src/runtime.rs:363` — `_p`
- [ ] `signal::signal_ctrl_c` — `src/signal.rs:272` — `_ctx`
- [ ] `signal::signal_ctrl_c` — `src/signal.rs:272` — `_p`
- [ ] `signal::TokioSignalPlugin::call_tool` — `src/signal.rs:403` — `_ctx`
- [ ] `spawn::TokioSpawnPlugin::call_tool` — `src/spawn.rs:585` — `_ctx`
- [ ] `sync::sync_notify_new` — `src/sync.rs:502` — `_p`
- [ ] `sync::TokioSyncPlugin::call_tool` — `src/sync.rs:676` — `_ctx`
- [ ] `task::task_yield_now` — `src/task.rs:198` — `_p`
- [ ] `task::task_spawn` — `src/task.rs:213` — `_p`
- [ ] `task::task_spawn_blocking` — `src/task.rs:230` — `_p`
- [ ] `task::task_block_in_place` — `src/task.rs:247` — `_p`
- [ ] `time::time_sleep` — `src/time.rs:254` — `_ctx`
- [ ] `time::time_sleep_until` — `src/time.rs:272` — `_ctx`
- [ ] `time::TokioTimePlugin::call_tool` — `src/time.rs:490` — `_ctx`
- [ ] `unix::TokioUnixPlugin::call_tool` — `src/unix.rs:893` — `_ctx`

## `elicit_toml`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `array_tools::array_new` — `src/array_tools.rs:24` — `_p`
- [ ] `datetime_tools::offset_utc` — `src/datetime_tools.rs:80` — `_p`
- [ ] `datetime_tools::datetime_variants_reference` — `src/datetime_tools.rs:338` — `_p`
- [ ] `document_tools::document_new` — `src/document_tools.rs:26` — `_p`
- [ ] `key_tools::key_dotted_reference` — `src/key_tools.rs:96` — `_p`
- [ ] `key_tools::key_mut_reference` — `src/key_tools.rs:168` — `_p`
- [ ] `key_tools::list_context` — `src/key_tools.rs:201` — `_p`
- [ ] `table_tools::table_new` — `src/table_tools.rs:24` — `_p`
- [ ] `table_tools::inline_table_new` — `src/table_tools.rs:385` — `_p`
- [ ] `value_tools::value_variants_reference` — `src/value_tools.rs:105` — `_p`
- [ ] `value_tools::formatted_explain` — `src/value_tools.rs:140` — `_p`

## `elicit_tower`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `balance::TowerBalancePlugin::call_tool` — `src/balance.rs:333` — `_ctx`
- [ ] `builder::TowerBuilderPlugin::call_tool` — `src/builder.rs:344` — `_ctx`
- [ ] `http::trace_layer_new` — `src/http.rs:422` — `_p`
- [ ] `http::catch_panic_layer_new` — `src/http.rs:443` — `_p`
- [ ] `http::TowerHttpPlugin::call_tool` — `src/http.rs:669` — `_ctx`
- [ ] `limit::load_shed_layer_new` — `src/limit.rs:333` — `_p`
- [ ] `limit::spawn_ready_layer_new` — `src/limit.rs:354` — `_p`
- [ ] `limit::TowerLimitPlugin::call_tool` — `src/limit.rs:465` — `_ctx`
- [ ] `retry::TowerRetryPlugin::call_tool` — `src/retry.rs:428` — `_ctx`
- [ ] `steer::TowerSteerPlugin::call_tool` — `src/steer.rs:211` — `_ctx`
- [ ] `util::TowerUtilPlugin::call_tool` — `src/util.rs:552` — `_ctx`

## `elicit_ui`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `color_contrast::ContrastMinimum::check` — `src/color_contrast.rs:189` — `_ctx`
- [ ] `color_contrast::ContrastMinimum::check` — `src/color_contrast.rs:189` — `_node_id`
- [ ] `color_contrast::ContrastEnhanced::check` — `src/color_contrast.rs:233` — `_ctx`
- [ ] `color_contrast::ContrastEnhanced::check` — `src/color_contrast.rs:233` — `_node_id`
- [ ] `color_contrast::NonTextContrast::check` — `src/color_contrast.rs:274` — `_ctx`
- [ ] `color_contrast::NonTextContrast::check` — `src/color_contrast.rs:274` — `_node_id`

## `elicit_uom`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `code::emit_conversion` — `src/code.rs:165` — `_bus`
- [ ] `code::emit_physics_formula` — `src/code.rs:233` — `_bus`
- [ ] `code::catalog_formula_list` — `src/code.rs:538` — `_p`
- [ ] `code::UomCodePlugin::call_tool` — `src/code.rs:826` — `_ctx`
- [ ] `quantity::UomQuantityPlugin::call_tool` — `src/quantity.rs:1903` — `_ctx`

## `elicit_url`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `workflow::ParsedUrl::validate_scheme` — `src/workflow.rs:138` — `_parsed`

## `elicit_wkt`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `workflow::types_plugin::point_empty` — `src/workflow/types_plugin.rs:164` — `_p`

## `elicitation`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `amenable::AsStandard::from` — `src/amenable.rs:192` — `_value`
- [ ] `amenable::AsObjective::from` — `src/amenable.rs:215` — `_value`
- [ ] `cli::generate::verus_gen::generate_verus_file` — `src/cli/generate/verus_gen.rs:28` — `_crate_root`
- [ ] `cli::generate::verus_gen::TransKind::post_pred` — `src/cli/generate/verus_gen.rs:525` — `_state_ty`
- [ ] `cli::prove::run_harness_timed` — `src/cli/prove.rs:604` — `_timeout_secs`
- [ ] `collections::btreemap::BTreeMapStyle::elicit` — `src/collections/btreemap.rs:23` — `_communicator`
- [ ] `collections::btreeset::BTreeSetStyle::elicit` — `src/collections/btreeset.rs:23` — `_communicator`
- [ ] `collections::hashmap::HashMapStyle::elicit` — `src/collections/hashmap.rs:24` — `_communicator`
- [ ] `collections::hashset::HashSetStyle::elicit` — `src/collections/hashset.rs:24` — `_communicator`
- [ ] `collections::linkedlist::LinkedListStyle::elicit` — `src/collections/linkedlist.rs:23` — `_communicator`
- [ ] `collections::vecdeque::VecDequeStyle::elicit` — `src/collections/vecdeque.rs:23` — `_communicator`
- [ ] `containers::array::ArrayStyle::elicit` — `src/containers/array.rs:22` — `_communicator`
- [ ] `containers::option::OptionStyle::elicit` — `src/containers/option.rs:22` — `_communicator`
- [ ] `containers::result::ResultStyle::elicit` — `src/containers/result.rs:22` — `_communicator`
- [ ] `containers::smart_pointers::BoxStyle::elicit` — `src/containers/smart_pointers.rs:24` — `_communicator`
- [ ] `containers::smart_pointers::RcStyle::elicit` — `src/containers/smart_pointers.rs:58` — `_communicator`
- [ ] `containers::smart_pointers::ArcStyle::elicit` — `src/containers/smart_pointers.rs:92` — `_communicator`
- [ ] `containers::vec::VecStyle::elicit` — `src/containers/vec.rs:22` — `_communicator`
- [ ] `contracts::Established::prove` — `src/contracts.rs:499` — `_credential`
- [ ] `contracts::Established::eq` — `src/contracts.rs:567` — `_other`
- [ ] `contracts::Established::json_schema` — `src/contracts.rs:675` — `_gen`
- [ ] `contracts::both` — `src/contracts.rs:822` — `_p`
- [ ] `contracts::both` — `src/contracts.rs:822` — `_q`
- [ ] `contracts::fst` — `src/contracts.rs:846` — `_both`
- [ ] `contracts::snd` — `src/contracts.rs:870` — `_both`
- [ ] `datetime_chrono::DaysWrap::json_schema` — `src/datetime_chrono.rs:1872` — `_gen`
- [ ] `datetime_chrono::MonthsWrap::json_schema` — `src/datetime_chrono.rs:2032` — `_gen`
- [ ] `datetime_chrono::Utc::elicit` — `src/datetime_chrono.rs:2114` — `_communicator`
- [ ] `datetime_chrono::UtcWrap::json_schema` — `src/datetime_chrono.rs:2168` — `_gen`
- [ ] `datetime_chrono::UtcWrap::from` — `src/datetime_chrono.rs:2184` — `_`
- [ ] `datetime_chrono::Local::elicit` — `src/datetime_chrono.rs:2247` — `_communicator`
- [ ] `datetime_chrono::LocalWrap::json_schema` — `src/datetime_chrono.rs:2301` — `_gen`
- [ ] `datetime_chrono::LocalWrap::from` — `src/datetime_chrono.rs:2317` — `_`
- [ ] `datetime_chrono::FixedOffsetWrap::json_schema` — `src/datetime_chrono.rs:2479` — `_gen`
- [ ] `datetime_chrono::IsoWeekWrap::json_schema` — `src/datetime_chrono.rs:2681` — `_gen`
- [ ] `datetime_chrono::WeekdaySetWrap::json_schema` — `src/datetime_chrono.rs:3110` — `_gen`
- [ ] `datetime_chrono::OutOfRange::elicit` — `src/datetime_chrono.rs:3448` — `_communicator`
- [ ] `datetime_chrono::OutOfRangeWrap::json_schema` — `src/datetime_chrono.rs:3536` — `_gen`
- [ ] `datetime_chrono::OutOfRangeError::elicit` — `src/datetime_chrono.rs:3643` — `_communicator`
- [ ] `datetime_chrono::OutOfRangeErrorWrap::json_schema` — `src/datetime_chrono.rs:3740` — `_gen`
- [ ] `datetime_chrono::ParseErrorWrap::json_schema` — `src/datetime_chrono.rs:4070` — `_gen`
- [ ] `datetime_chrono::ParseMonthError::elicit` — `src/datetime_chrono.rs:4191` — `_communicator`
- [ ] `datetime_chrono::ParseMonthErrorWrap::json_schema` — `src/datetime_chrono.rs:4283` — `_gen`
- [ ] `datetime_chrono::ParseWeekdayError::elicit` — `src/datetime_chrono.rs:4395` — `_communicator`
- [ ] `datetime_chrono::ParseWeekdayErrorWrap::json_schema` — `src/datetime_chrono.rs:4487` — `_gen`
- [ ] `datetime_chrono::InternalNumeric::elicit` — `src/datetime_chrono.rs:4608` — `_communicator`
- [ ] `datetime_chrono::InternalNumericWrap::serialize` — `src/datetime_chrono.rs:4685` — `_serializer`
- [ ] `datetime_chrono::InternalNumericWrap::json_schema` — `src/datetime_chrono.rs:4704` — `_gen`
- [ ] `datetime_chrono::ParsedWrap::json_schema` — `src/datetime_chrono.rs:5500` — `_gen`
- [ ] `datetime_chrono::LocalResultStyle::elicit` — `src/datetime_chrono.rs:6192` — `_communicator`
- [ ] `datetime_chrono::OwnedItem::json_schema` — `src/datetime_chrono.rs:6583` — `_generator`
- [ ] `datetime_time::ConversionRange::elicit` — `src/datetime_time.rs:1550` — `_communicator`
- [ ] `datetime_time::DifferentVariant::elicit` — `src/datetime_time.rs:1599` — `_communicator`
- [ ] `datetime_time::End::elicit` — `src/datetime_time.rs:1993` — `_communicator`
- [ ] `datetime_time::Rfc2822::elicit` — `src/datetime_time.rs:3121` — `_communicator`
- [ ] `datetime_time::Iso8601Style::elicit` — `src/datetime_time.rs:3192` — `_communicator`
- [ ] `datetime_time::Iso8601::elicit` — `src/datetime_time.rs:3225` — `_communicator`
- [ ] `datetime_time::Rfc3339::elicit` — `src/datetime_time.rs:3292` — `_communicator`
- [ ] `dynamic::DynamicToolRegistry::call_tool` — `src/dynamic/mod.rs:514` — `_ctx`
- [ ] `mcp_wrapper::ElicitToolOutputStyle::elicit` — `src/mcp_wrapper.rs:116` — `_`
- [ ] `plugin::P::call_tool` — `src/plugin/mod.rs:125` — `_ctx`
- [ ] `plugin_registry::PluginRegistry::list_tools` — `src/plugin_registry.rs:140` — `_request`
- [ ] `plugin_registry::PluginRegistry::list_tools` — `src/plugin_registry.rs:141` — `_context`
- [ ] `plugin_registry::Toolchain::list_tools` — `src/plugin_registry.rs:219` — `_request`
- [ ] `plugin_registry::Toolchain::list_tools` — `src/plugin_registry.rs:220` — `_context`
- [ ] `primitives::bevy_types::ui::elicit_val_float` — `src/primitives/bevy_types/ui.rs:559` — `_prompt`
- [ ] `primitives::georaster_types::geotiff_reader::GeoTiffReader::elicit` — `src/primitives/georaster_types/geotiff_reader.rs:30` — `_communicator`
- [ ] `primitives::http::client::Client::elicit` — `src/primitives/http/client.rs:24` — `_communicator`
- [ ] `primitives::http::redirect::status_code_schema` — `src/primitives/http/redirect.rs:374` — `_gen`
- [ ] `primitives::ratatui_types::trenchcoats::BordersSelect::json_schema` — `src/primitives/ratatui_types/trenchcoats.rs:53` — `_gen`
- [ ] `primitives::tower_types::http_layers::TowerCatchPanicLayer::elicit` — `src/primitives/tower_types/http_layers.rs:440` — `_communicator`
- [ ] `primitives::tower_types::http_layers::TowerTraceLayer::elicit` — `src/primitives/tower_types/http_layers.rs:848` — `_communicator`
- [ ] `primitives::tower_types::layers::LoadShedLayer::from` — `src/primitives/tower_types/layers.rs:378` — `_`
- [ ] `primitives::tower_types::layers::TowerLoadShedLayer::elicit` — `src/primitives/tower_types/layers.rs:395` — `_communicator`
- [ ] `primitives::tower_types::layers::SpawnReadyLayer::from` — `src/primitives/tower_types/layers.rs:452` — `_`
- [ ] `primitives::tower_types::layers::TowerSpawnReadyLayer::elicit` — `src/primitives/tower_types/layers.rs:469` — `_communicator`
- [ ] `primitives::tuples::UnitStyle::elicit` — `src/primitives/tuples.rs:145` — `_communicator`
- [ ] `primitives::tuples::?::elicit` — `src/primitives/tuples.rs:174` — `_communicator`
- [ ] `primitives::unit_structs::Validator::elicit` — `src/primitives/unit_structs.rs:169` — `_communicator`
- [ ] `primitives::unit_structs::Formatter::elicit` — `src/primitives/unit_structs.rs:199` — `_communicator`
- [ ] `primitives::unit_structs::Parser::elicit` — `src/primitives/unit_structs.rs:226` — `_communicator`
- [ ] `server::ElicitServer::call_tool` — `src/server.rs:111` — `_params`
- [ ] `style::DefaultStyle::prompt_for_field` — `src/style.rs:185` — `_context`
- [ ] `style::CompactStyle::prompt_for_field` — `src/style.rs:213` — `_field_type`
- [ ] `style::CompactStyle::prompt_for_field` — `src/style.rs:214` — `_context`
- [ ] `style::VerboseStyle::help_text` — `src/style.rs:258` — `_field_name`
- [ ] `style::WizardStyle::help_text` — `src/style.rs:311` — `_field_name`
- [ ] `type_graph::plugin::TypeGraphPlugin::call_tool` — `src/type_graph/plugin.rs:299` — `_ctx`
- [ ] `type_spec::type_spec_plugin::TypeSpecPlugin::call_tool` — `src/type_spec/type_spec_plugin.rs:212` — `_ctx`
- [ ] `verification::contracts::StringNonEmpty::ensures` — `src/verification/contracts/mod.rs:76` — `_input`
- [ ] `verification::contracts::I32Positive::ensures` — `src/verification/contracts/mod.rs:121` — `_input`
- [ ] `verification::contracts::BoolValid::requires` — `src/verification/contracts/mod.rs:161` — `_input`
- [ ] `verification::contracts::BoolValid::ensures` — `src/verification/contracts/mod.rs:165` — `_input`
- [ ] `verification::contracts::BoolValid::ensures` — `src/verification/contracts/mod.rs:165` — `_output`
- [ ] `verification::contracts::I32NonNegative::ensures` — `src/verification/contracts/mod.rs:192` — `_input`
- [ ] `verification::contracts::StringMaxLength::ensures` — `src/verification/contracts/mod.rs:211` — `_input`
- [ ] `verification::contracts::U32NonZero::ensures` — `src/verification/contracts/mod.rs:238` — `_input`
- [ ] `verification::contracts::U64NonZero::ensures` — `src/verification/contracts/mod.rs:257` — `_input`
- [ ] `verification::contracts::U128NonZero::ensures` — `src/verification/contracts/mod.rs:276` — `_input`
- [ ] `verification::contracts::UsizeNonZero::ensures` — `src/verification/contracts/mod.rs:295` — `_input`
- [ ] `verification::contracts::I64Positive::ensures` — `src/verification/contracts/mod.rs:318` — `_input`
- [ ] `verification::contracts::I128Positive::ensures` — `src/verification/contracts/mod.rs:337` — `_input`
- [ ] `verification::contracts::IsizePositive::ensures` — `src/verification/contracts/mod.rs:356` — `_input`
- [ ] `verification::contracts::F32Finite::ensures` — `src/verification/contracts/mod.rs:384` — `_input`
- [ ] `verification::contracts::F64Finite::ensures` — `src/verification/contracts/mod.rs:408` — `_input`
- [ ] `verification::contracts::OptionIsSome::ensures` — `src/verification/contracts/mod.rs:461` — `_input`
- [ ] `verification::contracts::OptionWithInner::ensures` — `src/verification/contracts/mod.rs:511` — `_input`
- [ ] `verification::contracts::ResultIsOk::ensures` — `src/verification/contracts/mod.rs:562` — `_input`
- [ ] `verification::contracts::ResultWithOk::ensures` — `src/verification/contracts/mod.rs:602` — `_input`
- [ ] `verification::contracts::VecNonEmpty::ensures` — `src/verification/contracts/mod.rs:652` — `_input`
- [ ] `verification::contracts::VecMaxLength::ensures` — `src/verification/contracts/mod.rs:691` — `_input`
- [ ] `verification::contracts::VecAllElements::ensures` — `src/verification/contracts/mod.rs:727` — `_input`
- [ ] `verification::contracts::prusti::PrustiStringNonEmpty::ensures` — `src/verification/contracts/prusti.rs:47` — `_input`
- [ ] `verification::contracts::prusti::PrustiI32Positive::ensures` — `src/verification/contracts/prusti.rs:77` — `_input`
- [ ] `verification::contracts::prusti::PrustiBoolValid::requires` — `src/verification/contracts/prusti.rs:97` — `_input`
- [ ] `verification::contracts::prusti::PrustiBoolValid::ensures` — `src/verification/contracts/prusti.rs:101` — `_input`
- [ ] `verification::contracts::prusti::PrustiBoolValid::ensures` — `src/verification/contracts/prusti.rs:101` — `_output`
- [ ] `verification::contracts::prusti::PrustiU32NonZero::ensures` — `src/verification/contracts/prusti.rs:125` — `_input`
- [ ] `verification::contracts::prusti::PrustiU64NonZero::ensures` — `src/verification/contracts/prusti.rs:141` — `_input`
- [ ] `verification::contracts::prusti::PrustiU128NonZero::ensures` — `src/verification/contracts/prusti.rs:157` — `_input`
- [ ] `verification::contracts::prusti::PrustiUsizeNonZero::ensures` — `src/verification/contracts/prusti.rs:173` — `_input`
- [ ] `verification::contracts::prusti::PrustiI64Positive::ensures` — `src/verification/contracts/prusti.rs:193` — `_input`
- [ ] `verification::contracts::prusti::PrustiI128Positive::ensures` — `src/verification/contracts/prusti.rs:209` — `_input`
- [ ] `verification::contracts::prusti::PrustiIsizePositive::ensures` — `src/verification/contracts/prusti.rs:225` — `_input`
- [ ] `verification::contracts::prusti::PrustiF32Finite::ensures` — `src/verification/contracts/prusti.rs:245` — `_input`
- [ ] `verification::contracts::prusti::PrustiF64Finite::ensures` — `src/verification/contracts/prusti.rs:261` — `_input`
- [ ] `verification::contracts::prusti::PrustiOptionIsSome::ensures` — `src/verification/contracts/prusti.rs:301` — `_input`
- [ ] `verification::contracts::prusti::PrustiResultIsOk::ensures` — `src/verification/contracts/prusti.rs:342` — `_input`
- [ ] `verification::contracts::prusti::PrustiVecNonEmpty::ensures` — `src/verification/contracts/prusti.rs:382` — `_input`
- [ ] `verification::contracts::verus::VerusStringNonEmpty::ensures` — `src/verification/contracts/verus.rs:50` — `_input`
- [ ] `verification::contracts::verus::VerusI32Positive::ensures` — `src/verification/contracts/verus.rs:81` — `_input`
- [ ] `verification::contracts::verus::VerusBoolValid::requires` — `src/verification/contracts/verus.rs:102` — `_input`
- [ ] `verification::contracts::verus::VerusBoolValid::ensures` — `src/verification/contracts/verus.rs:106` — `_input`
- [ ] `verification::contracts::verus::VerusBoolValid::ensures` — `src/verification/contracts/verus.rs:106` — `_output`
- [ ] `verification::contracts::verus::VerusU32NonZero::ensures` — `src/verification/contracts/verus.rs:130` — `_input`
- [ ] `verification::contracts::verus::VerusU64NonZero::ensures` — `src/verification/contracts/verus.rs:146` — `_input`
- [ ] `verification::contracts::verus::VerusU128NonZero::ensures` — `src/verification/contracts/verus.rs:162` — `_input`
- [ ] `verification::contracts::verus::VerusUsizeNonZero::ensures` — `src/verification/contracts/verus.rs:178` — `_input`
- [ ] `verification::contracts::verus::VerusI64Positive::ensures` — `src/verification/contracts/verus.rs:198` — `_input`
- [ ] `verification::contracts::verus::VerusI128Positive::ensures` — `src/verification/contracts/verus.rs:214` — `_input`
- [ ] `verification::contracts::verus::VerusIsizePositive::ensures` — `src/verification/contracts/verus.rs:230` — `_input`
- [ ] `verification::contracts::verus::VerusF32Finite::ensures` — `src/verification/contracts/verus.rs:250` — `_input`
- [ ] `verification::contracts::verus::VerusF64Finite::ensures` — `src/verification/contracts/verus.rs:266` — `_input`
- [ ] `verification::contracts::verus::VerusOptionIsSome::ensures` — `src/verification/contracts/verus.rs:306` — `_input`
- [ ] `verification::contracts::verus::VerusResultIsOk::ensures` — `src/verification/contracts/verus.rs:347` — `_input`
- [ ] `verification::contracts::verus::VerusVecNonEmpty::ensures` — `src/verification/contracts/verus.rs:387` — `_input`
- [ ] `verification::mechanisms::SurveyReturnsValidVariant::requires` — `src/verification/mechanisms.rs:71` — `_input`
- [ ] `verification::mechanisms::SurveyReturnsValidVariant::ensures` — `src/verification/mechanisms.rs:76` — `_input`
- [ ] `verification::mechanisms::AffirmReturnsBoolean::requires` — `src/verification/mechanisms.rs:121` — `_input`
- [ ] `verification::mechanisms::AffirmReturnsBoolean::ensures` — `src/verification/mechanisms.rs:125` — `_input`
- [ ] `verification::mechanisms::AffirmReturnsBoolean::ensures` — `src/verification/mechanisms.rs:125` — `_output`
- [ ] `verification::mechanisms::TextReturnsString::requires` — `src/verification/mechanisms.rs:160` — `_input`
- [ ] `verification::mechanisms::TextReturnsString::ensures` — `src/verification/mechanisms.rs:164` — `_input`
- [ ] `verification::mechanisms::TextReturnsNonEmpty::requires` — `src/verification/mechanisms.rs:185` — `_input`
- [ ] `verification::mechanisms::TextReturnsNonEmpty::ensures` — `src/verification/mechanisms.rs:189` — `_input`
- [ ] `verification::mechanisms::InputNonEmpty::requires` — `src/verification/mechanisms.rs:351` — `_input`
- [ ] `verification::mechanisms::InputNonEmpty::ensures` — `src/verification/mechanisms.rs:355` — `_input`
- [ ] `verification::types::collections::HashMapNonEmpty::new` — `src/verification/types/collections.rs:566` — `_map`
- [ ] `verification::types::collections::BTreeMapNonEmpty::new` — `src/verification/types/collections.rs:704` — `_map`
- [ ] `verification::types::collections::HashSetNonEmpty::new` — `src/verification/types/collections.rs:840` — `_set`
- [ ] `verification::types::collections::BTreeSetNonEmpty::new` — `src/verification/types/collections.rs:965` — `_set`
- [ ] `verification::types::collections::VecDequeNonEmpty::new` — `src/verification/types/collections.rs:1094` — `_deque`
- [ ] `verification::types::collections::LinkedListNonEmpty::new` — `src/verification/types/collections.rs:1219` — `_list`
- [ ] `verification::types::datetimes::DateTimeUtcAfter::new` — `src/verification/types/datetimes.rs:56` — `_threshold`
- [ ] `verification::types::datetimes::DateTimeUtcAfter::new` — `src/verification/types/datetimes.rs:56` — `_value`
- [ ] `verification::types::datetimes::DateTimeUtcBefore::new` — `src/verification/types/datetimes.rs:184` — `_threshold`
- [ ] `verification::types::datetimes::DateTimeUtcBefore::new` — `src/verification/types/datetimes.rs:184` — `_value`
- [ ] `verification::types::datetimes::NaiveDateTimeAfter::new` — `src/verification/types/datetimes.rs:313` — `_threshold`
- [ ] `verification::types::datetimes::NaiveDateTimeAfter::new` — `src/verification/types/datetimes.rs:313` — `_value`
- [ ] `verification::types::datetimes::TimestampAfter::new` — `src/verification/types/datetimes.rs:511` — `_threshold`
- [ ] `verification::types::datetimes::TimestampAfter::new` — `src/verification/types/datetimes.rs:511` — `_value`
- [ ] `verification::types::datetimes::TimestampBefore::new` — `src/verification/types/datetimes.rs:639` — `_threshold`
- [ ] `verification::types::datetimes::TimestampBefore::new` — `src/verification/types/datetimes.rs:639` — `_value`
- [ ] `verification::types::datetimes::OffsetDateTimeWrap::json_schema` — `src/verification/types/datetimes.rs:821` — `_generator`
- [ ] `verification::types::datetimes::PrimitiveDateTimeWrap::json_schema` — `src/verification/types/datetimes.rs:920` — `_generator`
- [ ] `verification::types::datetimes::TimeWrap::json_schema` — `src/verification/types/datetimes.rs:1016` — `_generator`
- [ ] `verification::types::datetimes::DateWrap::json_schema` — `src/verification/types/datetimes.rs:1107` — `_generator`
- [ ] `verification::types::datetimes::DurationWrap::json_schema` — `src/verification/types/datetimes.rs:1198` — `_generator`
- [ ] `verification::types::datetimes::MonthWrap::json_schema` — `src/verification/types/datetimes.rs:1292` — `_generator`
- [ ] `verification::types::datetimes::WeekdayWrap::json_schema` — `src/verification/types/datetimes.rs:1412` — `_generator`
- [ ] `verification::types::datetimes::UtcDateTimeWrap::json_schema` — `src/verification/types/datetimes.rs:1531` — `_generator`
- [ ] `verification::types::datetimes::ConversionRangeWrap::json_schema` — `src/verification/types/datetimes.rs:1643` — `_generator`
- [ ] `verification::types::datetimes::DifferentVariantWrap::json_schema` — `src/verification/types/datetimes.rs:1753` — `_generator`
- [ ] `verification::types::datetimes::FmtPaddingWrap::json_schema` — `src/verification/types/datetimes.rs:1875` — `_generator`
- [ ] `verification::types::datetimes::FmtDayWrap::json_schema` — `src/verification/types/datetimes.rs:2034` — `_generator`
- [ ] `verification::types::datetimes::FmtEndWrap::json_schema` — `src/verification/types/datetimes.rs:2165` — `_generator`
- [ ] `verification::types::datetimes::FmtTrailingInputWrap::json_schema` — `src/verification/types/datetimes.rs:2284` — `_generator`
- [ ] `verification::types::datetimes::FmtSubsecondDigitsWrap::json_schema` — `src/verification/types/datetimes.rs:3401` — `_generator`
- [ ] `verification::types::datetimes::FmtSubsecondWrap::json_schema` — `src/verification/types/datetimes.rs:3565` — `_generator`
- [ ] `verification::types::datetimes::FmtPeriodWrap::json_schema` — `src/verification/types/datetimes.rs:3712` — `_generator`
- [ ] `verification::types::datetimes::FmtOffsetHourWrap::json_schema` — `src/verification/types/datetimes.rs:3881` — `_generator`
- [ ] `verification::types::datetimes::WellKnownRfc2822Wrap::json_schema` — `src/verification/types/datetimes.rs:4022` — `_generator`
- [ ] `verification::types::datetimes::WellKnownRfc2822Wrap::elicit` — `src/verification/types/datetimes.rs:4042` — `_communicator`
- [ ] `verification::types::datetimes::WellKnownRfc3339Wrap::json_schema` — `src/verification/types/datetimes.rs:4132` — `_generator`
- [ ] `verification::types::datetimes::WellKnownRfc3339Wrap::elicit` — `src/verification/types/datetimes.rs:4155` — `_communicator`
- [ ] `verification::types::datetimes::Iso8601ConfigWrap::json_schema` — `src/verification/types/datetimes.rs:4407` — `_generator`
- [ ] `verification::types::datetimes::DateKindWrap::json_schema` — `src/verification/types/datetimes.rs:4772` — `_generator`
- [ ] `verification::types::datetimes::FmtIgnoreWrap::json_schema` — `src/verification/types/datetimes.rs:4919` — `_generator`
- [ ] `verification::types::datetimes::FmtMinuteWrap::json_schema` — `src/verification/types/datetimes.rs:5073` — `_generator`
- [ ] `verification::types::datetimes::ComponentRangeWrap::json_schema` — `src/verification/types/datetimes.rs:5221` — `_generator`
- [ ] `verification::types::datetimes::UtcOffsetWrap::json_schema` — `src/verification/types/datetimes.rs:5340` — `_generator`
- [ ] `verification::types::datetimes::OffsetDateTimeAfter::new` — `src/verification/types/datetimes.rs:5441` — `_value`
- [ ] `verification::types::datetimes::OffsetDateTimeAfter::new` — `src/verification/types/datetimes.rs:5442` — `_threshold`
- [ ] `verification::types::datetimes::OffsetDateTimeBefore::new` — `src/verification/types/datetimes.rs:5580` — `_value`
- [ ] `verification::types::datetimes::OffsetDateTimeBefore::new` — `src/verification/types/datetimes.rs:5581` — `_threshold`
- [ ] `verification::types::integers::I8RangeStyle::elicit` — `src/verification/types/integers.rs:600` — `_communicator`
- [ ] `verification::types::integers::I16RangeStyle::elicit` — `src/verification/types/integers.rs:1049` — `_communicator`
- [ ] `verification::types::integers::U8RangeStyle::elicit` — `src/verification/types/integers.rs:1362` — `_communicator`
- [ ] `verification::types::integers::U16RangeStyle::elicit` — `src/verification/types/integers.rs:1567` — `_communicator`
- [ ] `verification::types::regexes::RegexValid::new` — `src/verification/types/regexes.rs:89` — `_pattern`
- [ ] `verification::types::regexes::RegexValid::from_regex` — `src/verification/types/regexes.rs:99` — `_regex`
- [ ] `verification::types::regexes::RegexValid::is_match` — `src/verification/types/regexes.rs:114` — `_text`
- [ ] `verification::types::regexes::RegexSetValid::new` — `src/verification/types/regexes.rs:199` — `_patterns`
- [ ] `verification::types::regexes::RegexSetValid::from_regex_set` — `src/verification/types/regexes.rs:213` — `_regex_set`
- [ ] `verification::types::regexes::RegexSetValid::is_match` — `src/verification/types/regexes.rs:228` — `_text`
- [ ] `verification::types::regexes::RegexCaseInsensitive::new` — `src/verification/types/regexes.rs:306` — `_pattern`
- [ ] `verification::types::regexes::RegexCaseInsensitive::is_match` — `src/verification/types/regexes.rs:328` — `_text`
- [ ] `verification::types::regexes::RegexMultiline::new` — `src/verification/types/regexes.rs:404` — `_pattern`
- [ ] `verification::types::regexes::RegexMultiline::is_match` — `src/verification/types/regexes.rs:424` — `_text`
- [ ] `verification::types::regexes::RegexSetNonEmpty::is_match` — `src/verification/types/regexes.rs:545` — `_text`
- [ ] `verification::types::strings::StringNonEmpty::json_schema` — `src/verification/types/strings.rs:107` — `_gen`
- [ ] `verification::types::urls::UrlValid::new` — `src/verification/types/urls.rs:67` — `_value`
- [ ] `verification::types::urls::UrlValid::from_url` — `src/verification/types/urls.rs:77` — `_url`
- [ ] `verification::types::urls::UrlHttps::new` — `src/verification/types/urls.rs:156` — `_value`
- [ ] `verification::types::urls::UrlHttps::from_url` — `src/verification/types/urls.rs:172` — `_url`
- [ ] `verification::types::urls::UrlHttp::new` — `src/verification/types/urls.rs:255` — `_value`
- [ ] `verification::types::urls::UrlHttp::from_url` — `src/verification/types/urls.rs:271` — `_url`
- [ ] `verification::types::urls::UrlWithHost::new` — `src/verification/types/urls.rs:354` — `_value`
- [ ] `verification::types::urls::UrlWithHost::from_url` — `src/verification/types/urls.rs:370` — `_url`
- [ ] `verification::types::urls::UrlCanBeBase::new` — `src/verification/types/urls.rs:453` — `_value`
- [ ] `verification::types::urls::UrlCanBeBase::from_url` — `src/verification/types/urls.rs:469` — `_url`
- [ ] `verification::types::values::ValueObject::new` — `src/verification/types/values.rs:48` — `_value`
- [ ] `verification::types::values::ValueArray::new` — `src/verification/types/values.rs:196` — `_value`
- [ ] `verification::types::values::ValueNonNull::new` — `src/verification/types/values.rs:341` — `_value`

## `elicitation_creusot`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `egui_types::color32_r` — `src/egui_types.rs:38` — `_c`
- [ ] `egui_types::color32_g` — `src/egui_types.rs:45` — `_c`
- [ ] `egui_types::color32_b` — `src/egui_types.rs:52` — `_c`
- [ ] `egui_types::color32_a` — `src/egui_types.rs:59` — `_c`
- [ ] `egui_types::corner_radius_nw` — `src/egui_types.rs:68` — `_r`
- [ ] `egui_types::corner_radius_ne` — `src/egui_types.rs:75` — `_r`
- [ ] `egui_types::corner_radius_sw` — `src/egui_types.rs:82` — `_r`
- [ ] `egui_types::corner_radius_se` — `src/egui_types.rs:89` — `_r`
- [ ] `egui_types::margin_left` — `src/egui_types.rs:98` — `_m`
- [ ] `egui_types::margin_right` — `src/egui_types.rs:105` — `_m`
- [ ] `egui_types::margin_top` — `src/egui_types.rs:112` — `_m`
- [ ] `egui_types::margin_bottom` — `src/egui_types.rs:119` — `_m`
- [ ] `gallery::level1::c1_invariant` — `src/gallery/level1.rs:28` — `_`
- [ ] `gallery::level10::c10_begin` — `src/gallery/level10.rs:129` — `_s`
- [ ] `gallery::level11::c11_load` — `src/gallery/level11.rs:201` — `_s`
- [ ] `gallery::level21::c21_load` — `src/gallery/level21.rs:124` — `_s`
- [ ] `gallery::level22::c22_open_edit` — `src/gallery/level22.rs:109` — `_s`
- [ ] `gallery::level23::c23_start_loading` — `src/gallery/level23.rs:313` — `_s`
- [ ] `gallery::level23::c23_load_data_grid` — `src/gallery/level23.rs:326` — `_s`
- [ ] `gallery::level23::c23_open_sql_editor` — `src/gallery/level23.rs:343` — `_s`
- [ ] `gallery::level23::c23_open_connection_edit` — `src/gallery/level23.rs:373` — `_s`
- [ ] `gallery::level23::c23_show_error` — `src/gallery/level23.rs:383` — `_s`
- [ ] `gallery::level23::c23_close` — `src/gallery/level23.rs:390` — `_s`
- [ ] `gallery::level24::c24_at_limit` — `src/gallery/level24.rs:195` — `_leaf`
- [ ] `gallery::level25::c25_deactivate_stub` — `src/gallery/level25.rs:197` — `_state`
- [ ] `gallery::level29::c29a_inv` — `src/gallery/level29.rs:57` — `_s`
- [ ] `gallery::level29::c29b_inv` — `src/gallery/level29.rs:86` — `_s`
- [ ] `gallery::level30::c30_inv` — `src/gallery/level30.rs:73` — `_s`
- [ ] `gallery::level31::c31_raw_instrument` — `src/gallery/level31.rs:84` — `_step`
- [ ] `gallery::level31::c31_formal_only` — `src/gallery/level31.rs:95` — `_step`
- [ ] `gallery::level31::c31_formal_instrument` — `src/gallery/level31.rs:107` — `_step`
- [ ] `gallery::level32::c32_source_only` — `src/gallery/level32.rs:73` — `_step`
- [ ] `gallery::level32::generated::c32_consistent` — `src/gallery/level32.rs:88` — `_state`
- [ ] `gallery::level32::generated::c32_generated_wrapper` — `src/gallery/level32.rs:97` — `_step`
- [ ] `gallery::level33::c33_noop` — `src/gallery/level33.rs:137` — `_step`
- [ ] `gallery::level33::c33_initialize` — `src/gallery/level33.rs:152` — `_state`
- [ ] `gallery::level33::c33_initialize` — `src/gallery/level33.rs:155` — `_init`
- [ ] `gallery::level33::c33_begin_turn` — `src/gallery/level33.rs:178` — `_step`
- [ ] `gallery::level33::c33_apply_damage` — `src/gallery/level33.rs:191` — `_step`
- [ ] `gallery::level34::c34_consistent` — `src/gallery/level34.rs:44` — `_state`
- [ ] `gallery::level34::c34_finish` — `src/gallery/level34.rs:58` — `_state`
- [ ] `gallery::level34::c34_finish` — `src/gallery/level34.rs:60` — `_step`
- [ ] `gallery::level35::c35_consistent` — `src/gallery/level35.rs:42` — `_state`
- [ ] `gallery::level35::c35_finish` — `src/gallery/level35.rs:50` — `_state`
- [ ] `gallery::level35::c35_finish` — `src/gallery/level35.rs:52` — `_step`
- [ ] `gallery::level36::c36_consistent` — `src/gallery/level36.rs:43` — `_state`
- [ ] `gallery::level40::C40StateStyle::elicit` — `src/gallery/level40.rs:33` — `_communicator`
- [ ] `gallery::level40::C40State::elicit` — `src/gallery/level40.rs:74` — `_communicator`
- [ ] `gallery::level41::C41StateStyle::elicit` — `src/gallery/level41.rs:34` — `_communicator`
- [ ] `gallery::level41::C41State::elicit` — `src/gallery/level41.rs:75` — `_communicator`
- [ ] `gallery::level42::C42StateStyle::elicit` — `src/gallery/level42.rs:33` — `_communicator`
- [ ] `gallery::level42::C42State::elicit` — `src/gallery/level42.rs:75` — `_communicator`
- [ ] `gallery::level53::c53_conclude` — `src/gallery/level53.rs:45` — `_state`
- [ ] `gallery::level53::c53_conclude` — `src/gallery/level53.rs:48` — `_victory`
- [ ] `gallery::level53::generated::c53_consistent_creusot_logic` — `src/gallery/level53.rs:59` — `_state`
- [ ] `gallery::level53::generated::c53_conclude_creusot` — `src/gallery/level53.rs:75` — `_victory`
- [ ] `gallery::level54::c54_initialize` — `src/gallery/level54.rs:100` — `_state`
- [ ] `gallery::level54::c54_initialize` — `src/gallery/level54.rs:103` — `_init`
- [ ] `gallery::level54::c54_begin_turn` — `src/gallery/level54.rs:123` — `_step`
- [ ] `gallery::level54::c54_apply_damage` — `src/gallery/level54.rs:135` — `_step`
- [ ] `gallery::level54::c54_end_turn` — `src/gallery/level54.rs:169` — `_step`
- [ ] `gallery::level54::c54_conclude` — `src/gallery/level54.rs:202` — `_state`
- [ ] `gallery::level54::c54_conclude` — `src/gallery/level54.rs:205` — `_victory`
- [ ] `gallery::level54::generated::c54_consistent_creusot_logic` — `src/gallery/level54.rs:215` — `_state`
- [ ] `gallery::level54::generated::c54_initialize_creusot` — `src/gallery/level54.rs:231` — `_init`
- [ ] `gallery::level54::generated::c54_begin_turn_creusot` — `src/gallery/level54.rs:247` — `_step`
- [ ] `gallery::level54::generated::c54_apply_damage_creusot` — `src/gallery/level54.rs:265` — `_step`
- [ ] `gallery::level54::generated::c54_end_turn_creusot` — `src/gallery/level54.rs:281` — `_step`
- [ ] `gallery::level54::generated::c54_conclude_creusot` — `src/gallery/level54.rs:298` — `_victory`
- [ ] `gallery::level55::source::c55_conclude` — `src/gallery/level55.rs:48` — `_state`
- [ ] `gallery::level55::source::c55_conclude` — `src/gallery/level55.rs:51` — `_victory`
- [ ] `gallery::level55::generated::c55_consistent_creusot_logic` — `src/gallery/level55.rs:65` — `_state`
- [ ] `gallery::level55::generated::c55_conclude_creusot` — `src/gallery/level55.rs:81` — `_victory`
- [ ] `gallery::level57::vsm::combat::c57_begin` — `src/gallery/level57.rs:61` — `_step`
- [ ] `gallery::level57::proofs::creusot::generated::combat::c57_consistent_creusot_logic` — `src/gallery/level57.rs:89` — `_state`
- [ ] `gallery::level57::proofs::creusot::generated::combat::c57_begin_creusot` — `src/gallery/level57.rs:116` — `_step`
- [ ] `gallery::level58::proofs::creusot::generated::combat::c58_consistent_creusot_logic` — `src/gallery/level58/proofs/creusot/generated/combat.rs:8` — `_state`
- [ ] `gallery::level58::proofs::creusot::generated::combat::c58_begin_creusot` — `src/gallery/level58/proofs/creusot/generated/combat.rs:35` — `_step`
- [ ] `gallery::level58::vsm::combat::c58_begin` — `src/gallery/level58/vsm/combat.rs:40` — `_step`
- [ ] `gallery::level6::c6_start` — `src/gallery/level6.rs:70` — `_s`
- [ ] `gallery::level6::c6_step_a_to_b` — `src/gallery/level6.rs:133` — `_`
- [ ] `gallery::level7::c7_start` — `src/gallery/level7.rs:88` — `_s`
- [ ] `logic_fns::ipv4_octets` — `src/logic_fns.rs:31` — `_addr`
- [ ] `logic_fns::ipv4_is_loopback` — `src/logic_fns.rs:38` — `_addr`
- [ ] `logic_fns::ipv4_is_unspecified` — `src/logic_fns.rs:45` — `_addr`
- [ ] `logic_fns::ipv4_is_broadcast` — `src/logic_fns.rs:52` — `_addr`
- [ ] `logic_fns::ipv4_is_multicast` — `src/logic_fns.rs:59` — `_addr`
- [ ] `logic_fns::ipv6_octets` — `src/logic_fns.rs:70` — `_addr`
- [ ] `logic_fns::ipv6_is_loopback` — `src/logic_fns.rs:77` — `_addr`
- [ ] `logic_fns::ipv6_is_unspecified` — `src/logic_fns.rs:84` — `_addr`
- [ ] `logic_fns::mac_octets` — `src/logic_fns.rs:95` — `_addr`
- [ ] `logic_fns::mac_is_unicast` — `src/logic_fns.rs:102` — `_addr`
- [ ] `logic_fns::mac_is_multicast` — `src/logic_fns.rs:109` — `_addr`
- [ ] `logic_fns::mac_is_universal` — `src/logic_fns.rs:116` — `_addr`
- [ ] `logic_fns::mac_is_local` — `src/logic_fns.rs:123` — `_addr`
- [ ] `logic_fns::mac_is_broadcast` — `src/logic_fns.rs:130` — `_addr`
- [ ] `logic_fns::mac_is_null` — `src/logic_fns.rs:137` — `_addr`
- [ ] `logic_fns::v4_port` — `src/logic_fns.rs:148` — `_addr`
- [ ] `logic_fns::v6_port` — `src/logic_fns.rs:155` — `_addr`
- [ ] `logic_fns::utf8_len` — `src/logic_fns.rs:166` — `_u`
- [ ] `logic_fns::utf8_is_empty` — `src/logic_fns.rs:173` — `_u`
- [ ] `logic_fns::path_len` — `src/logic_fns.rs:184` — `_p`
- [ ] `logic_fns::path_is_empty` — `src/logic_fns.rs:191` — `_p`
- [ ] `logic_fns::i8pos_inner` — `src/logic_fns.rs:202` — `_p`
- [ ] `logic_fns::i8pos_get` — `src/logic_fns.rs:213` — `_p`
- [ ] `logic_fns::char_is_alphabetic` — `src/logic_fns.rs:224` — `_c`
- [ ] `logic_fns::char_is_numeric` — `src/logic_fns.rs:231` — `_c`
- [ ] `logic_fns::char_is_alphanumeric` — `src/logic_fns.rs:238` — `_c`
- [ ] `logic_fns::duration_is_positive` — `src/logic_fns.rs:249` — `_d`
- [ ] `logic_fns::ipv4addr_first_octet` — `src/logic_fns.rs:260` — `_addr`
- [ ] `logic_fns::ipv4addr_second_octet` — `src/logic_fns.rs:267` — `_addr`
- [ ] `logic_fns::ipv6addr_is_loopback` — `src/logic_fns.rs:274` — `_addr`
- [ ] `logic_fns::ipv6addr_is_private` — `src/logic_fns.rs:281` — `_addr`
- [ ] `ratatui_types::padding_left` — `src/ratatui_types.rs:43` — `_p`
- [ ] `ratatui_types::padding_right` — `src/ratatui_types.rs:50` — `_p`
- [ ] `ratatui_types::padding_top` — `src/ratatui_types.rs:57` — `_p`
- [ ] `ratatui_types::padding_bottom` — `src/ratatui_types.rs:64` — `_p`
- [ ] `ratatui_types::margin_horizontal` — `src/ratatui_types.rs:71` — `_m`
- [ ] `ratatui_types::margin_vertical` — `src/ratatui_types.rs:78` — `_m`
- [ ] `vsm::archive_panel_consistent` — `src/vsm.rs:34` — `_state`
- [ ] `vsm::archive_connection_consistent` — `src/vsm.rs:46` — `_state`
- [ ] `vsm::archive_nav_consistent` — `src/vsm.rs:58` — `_state`
- [ ] `vsm::archive_overlay_consistent` — `src/vsm.rs:70` — `_state`

## `elicitation_derive`

### ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001

- [ ] `instrumented_impl` — `src/lib.rs:727` — `_attr`
- [ ] `cfg_gallery_g` — `src/lib.rs:1177` — `_attr`
- [ ] `cfg_gallery_h` — `src/lib.rs:1191` — `_attr`
- [ ] `cfg_gallery_i` — `src/lib.rs:1205` — `_attr`
- [ ] `cfg_gallery_j` — `src/lib.rs:1222` — `_attr`
- [ ] `cfg_gallery_k` — `src/lib.rs:1240` — `_attr`
- [ ] `cfg_gallery_l` — `src/lib.rs:1265` — `_attr`
- [ ] `cfg_gallery_m` — `src/lib.rs:1296` — `_attr`
- [ ] `cfg_gallery_n` — `src/lib.rs:1323` — `_attr`
- [ ] `formal_method_test_v1` — `src/lib.rs:1341` — `_args`
- [ ] `formal_method_test_v2` — `src/lib.rs:1348` — `_args`
- [ ] `formal_method_test_v3` — `src/lib.rs:1367` — `_args`
- [ ] `formal_method_test_v4` — `src/lib.rs:1398` — `_args`
- [ ] `formal_method_test_v5` — `src/lib.rs:1431` — `_args`
- [ ] `formal_method_test_v6` — `src/lib.rs:1470` — `_args`
- [ ] `formal_method_test_v7` — `src/lib.rs:1493` — `_args`
- [ ] `formal_method_test_v8` — `src/lib.rs:1528` — `_args`
- [ ] `formal_method_test_v9` — `src/lib.rs:1550` — `_args`
- [ ] `method_reflection::expand` — `src/method_reflection/mod.rs:51` — `_attr`
- [ ] `rand_generator_impl::generate_named_struct_impl` — `src/rand_generator_impl.rs:263` — `_struct_contract`
- [ ] `rand_generator_impl::generate_enum_impl` — `src/rand_generator_impl.rs:337` — `_enum_contract`
- [ ] `trait_reflection::shadow_trait::bridge_method` — `src/trait_reflection/shadow_trait.rs:253` — `_real_trait_path`

