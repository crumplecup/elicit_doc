# Panic sources checklist

_Generated: 2026-07-09_

**Open items:** 596

Inventory of `panic!`, `unreachable!`, `.expect(…)`, and `compile_error!` sites. Resolution strategies are out of scope for this checklist.

## `elicit_bevy`

### PANIC-SOURCE-EXPECT

- [ ] `derive_plugin::attr_tokens` — `src/derive_plugin.rs:296` — `.expect("validated attributes must parse")`
- [ ] `derive_plugin::field_tokens` — `src/derive_plugin.rs:310` — `.expect("validated field types must parse")`
- [ ] `derive_plugin::variant_tokens` — `src/derive_plugin.rs:337` — `.expect("validated tuple types must parse")`
- [ ] `derive_plugin::emit_item` — `src/derive_plugin.rs:370` — `.expect("validated visibility must parse")`
- [ ] `derive_plugin::emit_item` — `src/derive_plugin.rs:374` — `.expect("static derive path must parse")`
- [ ] `derive_plugin::emit_item` — `src/derive_plugin.rs:378` — `.expect("validated derive path must parse")`
- [ ] `derive_plugin::emit_item` — `src/derive_plugin.rs:389` — `.expect("validated tuple types must parse")`
- [ ] `derive_plugin::ReflectDeriveParams::emit_code` — `src/derive_plugin.rs:488` — `.expect("validated reflect path must parse")`
- [ ] `ecs_plugin::expr_tokens` — `src/ecs_plugin.rs:280` — `.expect("validated expressions must parse")`
- [ ] `ecs_plugin::type_tokens` — `src/ecs_plugin.rs:284` — `.expect("validated types must parse")`
- [ ] `query_plugin::binding_tokens` — `src/query_plugin.rs:208` — `.expect("validated bindings must parse")`
- [ ] `query_plugin::type_tokens` — `src/query_plugin.rs:217` — `.expect("validated types must parse")`
- [ ] `query_plugin::visibility_tokens` — `src/query_plugin.rs:223` — `.expect("validated visibility must parse")`
- [ ] `query_plugin::fn_arg_tokens` — `src/query_plugin.rs:228` — `.expect("validated function args must parse")`
- [ ] `query_plugin::DefineHandleParams::emit_code` — `src/query_plugin.rs:341` — `.expect("validated field must parse")`
- [ ] `query_plugin::SystemSignatureParams::emit_code` — `src/query_plugin.rs:394` — `.expect("validated function name must parse")`
- [ ] `query_plugin::SystemSignatureParams::emit_code` — `src/query_plugin.rs:412` — `.expect("validated body must parse")`
- [ ] `render_plugin::expr_tokens` — `src/render_plugin.rs:2274` — `.expect("validated expressions must parse")`
- [ ] `render_plugin::type_tokens` — `src/render_plugin.rs:2278` — `.expect("validated types must parse")`
- [ ] `render_plugin::render_target_tokens` — `src/render_plugin.rs:2588` — `.expect("validated render target must have target expr")`
- [ ] `render_plugin::render_target_tokens` — `src/render_plugin.rs:2600` — `.expect("validated render target must have target expr")`
- [ ] `render_plugin::render_target_tokens` — `src/render_plugin.rs:2610` — `.expect("validated render target must have target expr")`
- [ ] `ui_plugin::expr_tokens` — `src/ui_plugin.rs:319` — `.expect("validated expressions must parse")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:370` — `.expect("validated span must exist")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:374` — `.expect("validated start must exist")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:378` — `.expect("validated end must exist")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:382` — `.expect("validated start must exist")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:383` — `.expect("validated span must exist")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:387` — `.expect("validated start must exist")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:388` — `.expect("validated end must exist")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:392` — `.expect("validated end must exist")`
- [ ] `ui_plugin::grid_placement_tokens` — `src/ui_plugin.rs:393` — `.expect("validated span must exist")`

### PANIC-SOURCE-PANIC

- [ ] `text::FontGenerator::generate` — `src/text.rs:1372` — `panic!("FontGenerator: failed to read '{}': {e}" , self . path)`

### PANIC-SOURCE-UNREACHABLE

- [ ] `render_plugin::exposure_tokens` — `src/render_plugin.rs:2855` — `unreachable!("validated exposure params")`

## `elicit_csv`

### PANIC-SOURCE-EXPECT

- [ ] `reader_builder_tools::reader_builder_new` — `src/reader_builder_tools.rs:30` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_delimiter` — `src/reader_builder_tools.rs:56` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_has_headers` — `src/reader_builder_tools.rs:82` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_flexible` — `src/reader_builder_tools.rs:108` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_trim` — `src/reader_builder_tools.rs:134` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_terminator` — `src/reader_builder_tools.rs:160` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_quote` — `src/reader_builder_tools.rs:186` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_double_quote` — `src/reader_builder_tools.rs:212` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_escape` — `src/reader_builder_tools.rs:238` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_comment` — `src/reader_builder_tools.rs:264` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_quoting` — `src/reader_builder_tools.rs:290` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_buffer_capacity` — `src/reader_builder_tools.rs:316` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_from_reader` — `src/reader_builder_tools.rs:343` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_from_reader` — `src/reader_builder_tools.rs:353` — `.expect("mem_readers lock")`
- [ ] `reader_builder_tools::reader_builder_from_path` — `src/reader_builder_tools.rs:379` — `.expect("reader_builders lock")`
- [ ] `reader_builder_tools::reader_builder_from_path` — `src/reader_builder_tools.rs:390` — `.expect("file_readers lock")`
- [ ] `reader_tools::reader_headers` — `src/reader_tools.rs:33` — `.expect("mem_readers lock")`
- [ ] `reader_tools::reader_headers` — `src/reader_tools.rs:42` — `.expect("file_readers lock")`
- [ ] `reader_tools::reader_seek` — `src/reader_tools.rs:307` — `.expect("mem_readers lock")`
- [ ] `reader_tools::reader_close` — `src/reader_tools.rs:333` — `.expect("mem_readers lock")`
- [ ] `reader_tools::reader_close` — `src/reader_tools.rs:339` — `.expect("file_readers lock")`
- [ ] `reader_tools::reader_list` — `src/reader_tools.rs:365` — `.expect("mem_readers lock")`
- [ ] `reader_tools::reader_list` — `src/reader_tools.rs:372` — `.expect("file_readers lock")`
- [ ] `writer_builder_tools::writer_builder_new` — `src/writer_builder_tools.rs:28` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_delimiter` — `src/writer_builder_tools.rs:53` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_has_headers` — `src/writer_builder_tools.rs:79` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_quote` — `src/writer_builder_tools.rs:105` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_quote_style` — `src/writer_builder_tools.rs:131` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_double_quote` — `src/writer_builder_tools.rs:157` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_escape` — `src/writer_builder_tools.rs:183` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_terminator` — `src/writer_builder_tools.rs:209` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_buffer_capacity` — `src/writer_builder_tools.rs:235` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_flexible` — `src/writer_builder_tools.rs:261` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_from_writer` — `src/writer_builder_tools.rs:286` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_from_writer` — `src/writer_builder_tools.rs:296` — `.expect("mem_writers lock")`
- [ ] `writer_builder_tools::writer_builder_from_path` — `src/writer_builder_tools.rs:322` — `.expect("writer_builders lock")`
- [ ] `writer_builder_tools::writer_builder_from_path` — `src/writer_builder_tools.rs:333` — `.expect("file_writers lock")`
- [ ] `writer_tools::writer_get_ref` — `src/writer_tools.rs:197` — `.expect("mem_writers lock")`
- [ ] `writer_tools::writer_into_inner` — `src/writer_tools.rs:227` — `.expect("mem_writers lock")`
- [ ] `writer_tools::writer_close` — `src/writer_tools.rs:260` — `.expect("mem_writers lock")`
- [ ] `writer_tools::writer_close` — `src/writer_tools.rs:266` — `.expect("file_writers lock")`
- [ ] `writer_tools::writer_list` — `src/writer_tools.rs:292` — `.expect("mem_writers lock")`
- [ ] `writer_tools::writer_list` — `src/writer_tools.rs:299` — `.expect("file_writers lock")`

## `elicit_doc`

### PANIC-SOURCE-EXPECT

- [ ] `pipeline::fingerprint::hash_json_value` — `src/pipeline/fingerprint.rs:441` — `.expect("BuildInputs should serialize")`
- [ ] `quality::scan::FileScanVisitor::record_fn` — `src/quality/scan.rs:168` — `.expect("valid FunctionRecord")`
- [ ] `quality::targets::list_scan_targets` — `src/quality/targets.rs:87` — `.expect("checked some")`

### PANIC-SOURCE-PANIC

- [ ] `testing::assertions::assert_fingerprints_valid` — `src/testing/assertions.rs:163` — `panic!("build fingerprint should be valid, got {other:?}")`
- [ ] `testing::assertions::assert_fingerprints_valid` — `src/testing/assertions.rs:171` — `panic!("inventory fingerprint should be valid, got {other:?}")`

## `elicit_geo_types`

### PANIC-SOURCE-EXPECT

- [ ] `collections::line_string_emit::LineString::to_code_literal` — `src/collections.rs:51` — `.expect("LineString is serializable")`
- [ ] `collections::multi_point_emit::MultiPoint::to_code_literal` — `src/collections.rs:95` — `.expect("MultiPoint is serializable")`
- [ ] `collections::multi_line_string_emit::MultiLineString::to_code_literal` — `src/collections.rs:133` — `.expect("MultiLineString is serializable")`
- [ ] `collections::multi_polygon_emit::MultiPolygon::to_code_literal` — `src/collections.rs:163` — `.expect("MultiPolygon is serializable")`
- [ ] `collections::geometry_collection_emit::GeometryCollection::to_code_literal` — `src/collections.rs:199` — `.expect("GeometryCollection is serializable")`
- [ ] `geometry::geometry_emit::Geometry::to_code_literal` — `src/geometry.rs:54` — `.expect("Geometry is serializable")`
- [ ] `primitives::coord_emit::Coord::to_code_literal` — `src/primitives.rs:40` — `.expect("Coord is serializable")`
- [ ] `primitives::line_emit::Line::to_code_literal` — `src/primitives.rs:100` — `.expect("Line is serializable")`
- [ ] `primitives::point_emit::Point::to_code_literal` — `src/primitives.rs:159` — `.expect("Point is serializable")`
- [ ] `primitives::triangle_emit::Triangle::to_code_literal` — `src/primitives.rs:214` — `.expect("Triangle is serializable")`
- [ ] `shapes::rect_emit::Rect::to_code_literal` — `src/shapes.rs:67` — `.expect("Rect is serializable")`
- [ ] `shapes::polygon_emit::Polygon::to_code_literal` — `src/shapes.rs:124` — `.expect("Polygon is serializable")`

## `elicit_geojson`

### PANIC-SOURCE-EXPECT

- [ ] `feature::emit_impls::Feature::to_code_literal` — `src/feature.rs:97` — `.expect("Feature is serializable")`
- [ ] `feature_collection::emit_impls::FeatureCollection::to_code_literal` — `src/feature_collection.rs:61` — `.expect("FeatureCollection is serializable")`
- [ ] `geojson::emit_impls::GeoJson::to_code_literal` — `src/geojson.rs:119` — `.expect("GeoJson is serializable")`
- [ ] `geometry::emit_impls::Geometry::to_code_literal` — `src/geometry.rs:60` — `.expect("Geometry is serializable")`
- [ ] `geometry_value::emit_impls::Value::to_code_literal` — `src/geometry_value.rs:228` — `.expect("Value is serializable")`
- [ ] `id::emit_impls::Id::to_code_literal` — `src/id.rs:61` — `.expect("Id is serializable")`

## `elicit_georaster`

### PANIC-SOURCE-EXPECT

- [ ] `reader::GeoTiffReader::images` — `src/reader.rs:177` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::image_info` — `src/reader.rs:185` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::origin` — `src/reader.rs:205` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::pixel_size` — `src/reader.rs:213` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::read_pixel` — `src/reader.rs:233` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::read_pixel_at_location` — `src/reader.rs:241` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::pixels` — `src/reader.rs:250` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::coord_to_pixel` — `src/reader.rs:263` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::pixel_to_coord` — `src/reader.rs:272` — `.expect("GeoTiffReader snapshot should always reconstruct")`
- [ ] `reader::GeoTiffReader::snapshot` — `src/reader.rs:286` — `.expect("GeoTiffReader snapshot lock poisoned")`
- [ ] `reader::GeoTiffReader::replace_snapshot` — `src/reader.rs:293` — `.expect("GeoTiffReader snapshot lock poisoned")`

### PANIC-SOURCE-PANIC

- [ ] `photometric_interpretation::PhotometricInterpretation::from` — `src/photometric_interpretation.rs:48` — `panic!("unsupported future PhotometricInterpretation variant")`
- [ ] `planar_configuration::PlanarConfiguration::from` — `src/planar_configuration.rs:30` — `panic!("unsupported future PlanarConfiguration variant")`
- [ ] `raster_value::RasterValue::from` — `src/raster_value.rs:61` — `panic!("unsupported future RasterValue variant")`

## `elicit_leptos`

### PANIC-SOURCE-UNREACHABLE

- [ ] `bridge::bridge_tool_definition` — `src/bridge.rs:357` — `unreachable!()`

## `elicit_proj`

### PANIC-SOURCE-EXPECT

- [ ] `transform::ProjTransform::to_code_literal` — `src/transform.rs:164` — `.expect("ProjTransform is always serializable")`

## `elicit_regex`

### PANIC-SOURCE-EXPECT

- [ ] `regex_type::Regex::type_spec` — `src/regex_type.rs:182` — `.expect("valid TypeSpec")`

## `elicit_rstar`

### PANIC-SOURCE-EXPECT

- [ ] `factory::RTreeObjectFactory::prime` — `src/factory.rs:123` — `.expect("rstar object factory lock poisoned")`
- [ ] `factory::PointDistanceFactory::prime` — `src/factory.rs:147` — `.expect("rstar point-distance factory lock poisoned")`
- [ ] `factory::RTreeObjectFactory::instantiate` — `src/factory.rs:172` — `.expect("rstar object factory lock poisoned")`
- [ ] `factory::PointDistanceFactory::instantiate` — `src/factory.rs:205` — `.expect("rstar point-distance factory lock poisoned")`

## `elicit_server`

### PANIC-SOURCE-EXPECT

- [ ] `archive::egui_frontend::ArchiveEguiApp::resumed` — `src/archive/egui_frontend.rs:718` — `.expect("create window")`
- [ ] `archive::egui_frontend::ArchiveEguiApp::resumed` — `src/archive/egui_frontend.rs:721` — `.expect("create wgpu surface")`
- [ ] `archive::egui_frontend::ArchiveEguiApp::resumed` — `src/archive/egui_frontend.rs:728` — `.expect("no suitable wgpu adapter — ensure Vulkan/Metal/DX12/GL drivers are installed")`
- [ ] `archive::egui_frontend::ArchiveEguiApp::resumed` — `src/archive/egui_frontend.rs:737` — `.expect("could not create wgpu device")`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1144` — `.expect("create event loop")`

### PANIC-SOURCE-UNREACHABLE

- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1043` — `unreachable!("UpdateUrl handled before this match")`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:635` — `unreachable!("UpdateUrl handled before this match")`
- [ ] `ledger::typestate::Transfer::from_balance` — `src/ledger/typestate.rs:207` — `unreachable!("Validated transfer must have ValidatedData")`
- [ ] `ledger::typestate::Transfer::committed_data` — `src/ledger/typestate.rs:305` — `unreachable!("Committed transfer must have CommittedData")`
- [ ] `ledger::typestate::Transfer::reason` — `src/ledger/typestate.rs:332` — `unreachable!("Rejected transfer must have RejectedData")`

## `elicit_sqlx`

### PANIC-SOURCE-EXPECT

- [ ] `drivers::pg_args_from_json` — `src/drivers/mod.rs:339` — `.expect("pg bind bool")`
- [ ] `drivers::pg_args_from_json` — `src/drivers/mod.rs:342` — `.expect("pg bind i64")`
- [ ] `drivers::pg_args_from_json` — `src/drivers/mod.rs:344` — `.expect("pg bind f64")`
- [ ] `drivers::pg_args_from_json` — `src/drivers/mod.rs:346` — `.expect("pg bind null")`
- [ ] `drivers::pg_args_from_json` — `src/drivers/mod.rs:349` — `.expect("pg bind string")`
- [ ] `drivers::pg_args_from_json` — `src/drivers/mod.rs:350` — `.expect("pg bind null")`
- [ ] `drivers::sqlite_args_from_json` — `src/drivers/mod.rs:362` — `.expect("sqlite bind bool")`
- [ ] `drivers::sqlite_args_from_json` — `src/drivers/mod.rs:365` — `.expect("sqlite bind i64")`
- [ ] `drivers::sqlite_args_from_json` — `src/drivers/mod.rs:367` — `.expect("sqlite bind f64")`
- [ ] `drivers::sqlite_args_from_json` — `src/drivers/mod.rs:369` — `.expect("sqlite bind null")`
- [ ] `drivers::sqlite_args_from_json` — `src/drivers/mod.rs:372` — `.expect("sqlite bind string")`
- [ ] `drivers::sqlite_args_from_json` — `src/drivers/mod.rs:373` — `.expect("sqlite bind null")`
- [ ] `drivers::mysql_args_from_json` — `src/drivers/mod.rs:385` — `.expect("mysql bind bool")`
- [ ] `drivers::mysql_args_from_json` — `src/drivers/mod.rs:388` — `.expect("mysql bind i64")`
- [ ] `drivers::mysql_args_from_json` — `src/drivers/mod.rs:390` — `.expect("mysql bind f64")`
- [ ] `drivers::mysql_args_from_json` — `src/drivers/mod.rs:392` — `.expect("mysql bind null")`
- [ ] `drivers::mysql_args_from_json` — `src/drivers/mod.rs:395` — `.expect("mysql bind string")`
- [ ] `drivers::mysql_args_from_json` — `src/drivers/mod.rs:396` — `.expect("mysql bind null")`
- [ ] `row::AnyRow::type_spec` — `src/row.rs:202` — `.expect("valid TypeSpec")`
- [ ] `workflow::any_args_from_json` — `src/workflow.rs:603` — `.expect("bind bool")`
- [ ] `workflow::any_args_from_json` — `src/workflow.rs:606` — `.expect("bind i64")`
- [ ] `workflow::any_args_from_json` — `src/workflow.rs:608` — `.expect("bind f64")`
- [ ] `workflow::any_args_from_json` — `src/workflow.rs:610` — `.expect("bind null")`
- [ ] `workflow::any_args_from_json` — `src/workflow.rs:613` — `.expect("bind string")`
- [ ] `workflow::any_args_from_json` — `src/workflow.rs:614` — `.expect("bind null")`

## `elicit_time`

### PANIC-SOURCE-EXPECT

- [ ] `offset_date_time::OffsetDateTime::type_spec` — `src/offset_date_time.rs:221` — `.expect("valid TypeSpec")`
- [ ] `offset_date_time::emit_impls::OffsetDateTime::to_code_literal` — `src/offset_date_time.rs:237` — `.expect("valid RFC 3339")`
- [ ] `primitive_date_time::PrimitiveDateTime::type_spec` — `src/primitive_date_time.rs:196` — `.expect("valid TypeSpec")`
- [ ] `primitive_date_time::emit_impls::PrimitiveDateTime::to_code_literal` — `src/primitive_date_time.rs:213` — `.expect("valid format")`

## `elicit_ui`

### PANIC-SOURCE-EXPECT

- [ ] `builder::LayoutBuilder::build` — `src/builder.rs:72` — `.expect("root must exist")`
- [ ] `builder::LayoutBuilder::close_container` — `src/builder.rs:370` — `.expect("stack underflow")`
- [ ] `typestate::Layout::viewport` — `src/typestate.rs:258` — `.expect("Verified layout must have viewport")`
- [ ] `typestate::Layout::report` — `src/typestate.rs:263` — `.expect("Verified layout must have report")`

### PANIC-SOURCE-PANIC

- [ ] `palette::PaletteBuilder::build_adjusted` — `src/palette.rs:544` — `panic!("PaletteBuilder::build_adjusted: unset roles: {}" , roles . iter () . ma…)`
- [ ] `palette::PaletteBuilder::build_adjusted` — `src/palette.rs:570` — `panic!("PaletteBuilder::build_adjusted: no suggestion for {} \
                …)`
- [ ] `palette::PaletteBuilder::build_adjusted` — `src/palette.rs:578` — `panic!("PaletteBuilder::build_adjusted: no progress made")`

## `elicit_wkt`

### PANIC-SOURCE-EXPECT

- [ ] `types::coord::emit_impls::Coord::to_code_literal` — `src/types/coord.rs:79` — `.expect("Coord is serializable")`
- [ ] `types::geometry_collection::emit_impls::GeometryCollection::to_code_literal` — `src/types/geometry_collection.rs:53` — `.expect("GeometryCollection is serializable")`
- [ ] `types::linestring::emit_impls::LineString::to_code_literal` — `src/types/linestring.rs:47` — `.expect("LineString is serializable")`
- [ ] `types::multilinestring::emit_impls::MultiLineString::to_code_literal` — `src/types/multilinestring.rs:47` — `.expect("MultiLineString is serializable")`
- [ ] `types::multipoint::emit_impls::MultiPoint::to_code_literal` — `src/types/multipoint.rs:47` — `.expect("MultiPoint is serializable")`
- [ ] `types::multipolygon::emit_impls::MultiPolygon::to_code_literal` — `src/types/multipolygon.rs:50` — `.expect("MultiPolygon is serializable")`
- [ ] `types::point::emit_impls::Point::to_code_literal` — `src/types/point.rs:47` — `.expect("Point is serializable")`
- [ ] `types::polygon::emit_impls::Polygon::to_code_literal` — `src/types/polygon.rs:52` — `.expect("Polygon is serializable")`
- [ ] `wkt_item::emit_impls::WktItem::to_code_literal` — `src/wkt_item.rs:57` — `.expect("WktItem is serializable")`

## `elicitation`

### PANIC-SOURCE-EXPECT

- [ ] `cli::prove::run_kani` — `src/cli/prove.rs:375` — `.expect("valid template")`
- [ ] `cli::prove::run_verus_dir` — `src/cli/prove.rs:776` — `.expect("valid template")`
- [ ] `cli::prove::spinner` — `src/cli/prove.rs:943` — `.expect("valid template")`
- [ ] `dynamic::DynamicToolRegistry::register_type` — `src/dynamic/mod.rs:187` — `.expect("slots lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::register_convert` — `src/dynamic/mod.rs:264` — `.expect("dynamic_tools lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::register_contextual` — `src/dynamic/mod.rs:308` — `.expect("contextual_entries lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::instantiate_for` — `src/dynamic/mod.rs:388` — `.expect("slots lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::instantiate_for` — `src/dynamic/mod.rs:413` — `.expect("dynamic_tools lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::invoke_dynamic` — `src/dynamic/mod.rs:448` — `.expect("dynamic_tools lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::invoke_dynamic` — `src/dynamic/mod.rs:457` — `.expect("contextual_entries lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::list_tools` — `src/dynamic/mod.rs:494` — `.expect("dynamic_tools lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::list_tools` — `src/dynamic/mod.rs:500` — `.expect("contextual_entries lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::call_tool` — `src/dynamic/mod.rs:538` — `.expect("dynamic_tools lock poisoned")`
- [ ] `dynamic::DynamicToolRegistry::call_tool` — `src/dynamic/mod.rs:546` — `.expect("contextual_entries lock poisoned")`
- [ ] `emit_code::CodeLiteralEmitter::type_tokens` — `src/emit_code.rs:45` — `.expect("valid type tokens")`
- [ ] `emit_code::CodeLiteralEmitter::enum_unit_variant_literal` — `src/emit_code.rs:50` — `.expect("valid unit variant literal")`
- [ ] `emit_code::BinaryScaffold::render` — `src/emit_code.rs:515` — `.expect("valid ident")`
- [ ] `primitives::bevy_types::ui::bevy_ui_enum_tok` — `src/primitives/bevy_types/ui.rs:1868` — `.expect("valid enum path")`
- [ ] `primitives::geojson_types::helpers::serde_json_code_literal` — `src/primitives/geojson_types/helpers.rs:74` — `.expect("GeoJSON value should serialize")`
- [ ] `primitives::ratatui_types::trenchcoats::BordersSelect::json_schema` — `src/primitives/ratatui_types/trenchcoats.rs:57` — `.expect("valid schema")`
- [ ] `primitives::wkb_types::wkb_bytes::WkbBytes::parsed` — `src/primitives/wkb_types/wkb_bytes.rs:35` — `.expect("WkbBytes is validated on construction")`
- [ ] `primitives::wkb_types::wkb_bytes::WkbBytes::endianness` — `src/primitives/wkb_types/wkb_bytes.rs:40` — `.expect("validated WKB starts with a valid endianness byte")`
- [ ] `type_spec::accesskit_specs::accesskit_impls::ActionData::type_spec` — `src/type_spec/accesskit_specs.rs:455` — `.expect("valid SpecCategory")`
- [ ] `type_spec::accesskit_specs::accesskit_impls::ActionData::type_spec` — `src/type_spec/accesskit_specs.rs:509` — `.expect("valid SpecCategory")`
- [ ] `type_spec::accesskit_specs::accesskit_impls::ActionData::type_spec` — `src/type_spec/accesskit_specs.rs:530` — `.expect("valid TypeSpec")`
- [ ] `type_spec::atomics::atomic_construction_category` — `src/type_spec/atomics.rs:22` — `.expect("valid construction category")`
- [ ] `type_spec::atomics::atomic_thread_safety_category` — `src/type_spec/atomics.rs:52` — `.expect("valid thread_safety category")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_select_type_spec` — `src/type_spec/bevy_specs.rs:34` — `.expect("valid SpecCategory")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_select_type_spec` — `src/type_spec/bevy_specs.rs:40` — `.expect("valid SpecEntry")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_select_type_spec` — `src/type_spec/bevy_specs.rs:50` — `.expect("valid SpecCategory")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_select_type_spec` — `src/type_spec/bevy_specs.rs:66` — `.expect("valid TypeSpec")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_survey_type_spec` — `src/type_spec/bevy_specs.rs:79` — `.expect("valid SpecCategory")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_survey_type_spec` — `src/type_spec/bevy_specs.rs:85` — `.expect("valid SpecEntry")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_survey_type_spec` — `src/type_spec/bevy_specs.rs:95` — `.expect("valid TypeSpec")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_select_type_spec_from_labels` — `src/type_spec/bevy_specs.rs:182` — `.expect("valid SpecCategory")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_select_type_spec_from_labels` — `src/type_spec/bevy_specs.rs:188` — `.expect("valid SpecEntry")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_select_type_spec_from_labels` — `src/type_spec/bevy_specs.rs:198` — `.expect("valid SpecCategory")`
- [ ] `type_spec::bevy_specs::bevy_impls::_bevy_select_type_spec_from_labels` — `src/type_spec/bevy_specs.rs:214` — `.expect("valid TypeSpec")`
- [ ] `type_spec::bool_contracts::BoolTrue::type_spec` — `src/type_spec/bool_contracts.rs:11` — `.expect("valid SpecCategory")`
- [ ] `type_spec::bool_contracts::BoolTrue::type_spec` — `src/type_spec/bool_contracts.rs:23` — `.expect("valid TypeSpec")`
- [ ] `type_spec::bool_contracts::BoolFalse::type_spec` — `src/type_spec/bool_contracts.rs:40` — `.expect("valid SpecCategory")`
- [ ] `type_spec::bool_contracts::BoolFalse::type_spec` — `src/type_spec/bool_contracts.rs:52` — `.expect("valid TypeSpec")`
- [ ] `type_spec::bool_contracts::BoolDefault::type_spec` — `src/type_spec/bool_contracts.rs:72` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collection_contracts::VecNonEmpty::type_spec` — `src/type_spec/collection_contracts.rs:60` — `.expect("valid SpecCategory")`
- [ ] `type_spec::collection_contracts::VecNonEmpty::type_spec` — `src/type_spec/collection_contracts.rs:72` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collection_contracts::OptionSome::type_spec` — `src/type_spec/collection_contracts.rs:132` — `.expect("valid SpecCategory")`
- [ ] `type_spec::collection_contracts::OptionSome::type_spec` — `src/type_spec/collection_contracts.rs:144` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collection_contracts::ResultOk::type_spec` — `src/type_spec/collection_contracts.rs:161` — `.expect("valid SpecCategory")`
- [ ] `type_spec::collection_contracts::ResultOk::type_spec` — `src/type_spec/collection_contracts.rs:173` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collection_contracts::Tuple2::type_spec` — `src/type_spec/collection_contracts.rs:209` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collection_contracts::Tuple3::type_spec` — `src/type_spec/collection_contracts.rs:226` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collection_contracts::Tuple4::type_spec` — `src/type_spec/collection_contracts.rs:245` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collections::VecSpec::type_spec` — `src/type_spec/collections.rs:16` — `.expect("valid ensures")`
- [ ] `type_spec::collections::VecSpec::type_spec` — `src/type_spec/collections.rs:28` — `.expect("valid fields")`
- [ ] `type_spec::collections::VecSpec::type_spec` — `src/type_spec/collections.rs:47` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collections::HashMapSpec::type_spec` — `src/type_spec/collections.rs:69` — `.expect("valid requires")`
- [ ] `type_spec::collections::HashMapSpec::type_spec` — `src/type_spec/collections.rs:82` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collections::HashSetSpec::type_spec` — `src/type_spec/collections.rs:103` — `.expect("valid requires")`
- [ ] `type_spec::collections::HashSetSpec::type_spec` — `src/type_spec/collections.rs:124` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collections::OptionSpec::type_spec` — `src/type_spec/collections.rs:148` — `.expect("valid values")`
- [ ] `type_spec::collections::OptionSpec::type_spec` — `src/type_spec/collections.rs:170` — `.expect("valid TypeSpec")`
- [ ] `type_spec::collections::ResultSpec::type_spec` — `src/type_spec/collections.rs:191` — `.expect("valid values")`
- [ ] `type_spec::collections::ResultSpec::type_spec` — `src/type_spec/collections.rs:214` — `.expect("valid TypeSpec")`
- [ ] `type_spec::csv_specs::csv_impls::CsvErrorKind::type_spec` — `src/type_spec/csv_specs.rs:235` — `.expect("valid SpecCategory")`
- [ ] `type_spec::csv_specs::csv_impls::CsvErrorKind::type_spec` — `src/type_spec/csv_specs.rs:276` — `.expect("valid SpecCategory")`
- [ ] `type_spec::csv_specs::csv_impls::CsvErrorKind::type_spec` — `src/type_spec/csv_specs.rs:294` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::Weekday::type_spec` — `src/type_spec/datetime_specs.rs:99` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::NaiveDate::type_spec` — `src/type_spec/datetime_specs.rs:119` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::NaiveTime::type_spec` — `src/type_spec/datetime_specs.rs:139` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::NaiveDateTime::type_spec` — `src/type_spec/datetime_specs.rs:159` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::DateTime::type_spec` — `src/type_spec/datetime_specs.rs:179` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::DateTime::type_spec` — `src/type_spec/datetime_specs.rs:199` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::TimeDelta::type_spec` — `src/type_spec/datetime_specs.rs:219` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::Month::type_spec` — `src/type_spec/datetime_specs.rs:242` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::OwnedItem::type_spec` — `src/type_spec/datetime_specs.rs:610` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::chrono_specs::OwnedStrftimeItems::type_spec` — `src/type_spec/datetime_specs.rs:629` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::jiff_specs::Timestamp::type_spec` — `src/type_spec/datetime_specs.rs:672` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::jiff_specs::Zoned::type_spec` — `src/type_spec/datetime_specs.rs:692` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::jiff_specs::DateTime::type_spec` — `src/type_spec/datetime_specs.rs:712` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::PrimitiveDateTimeWrap::type_spec` — `src/type_spec/datetime_specs.rs:761` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::OffsetDateTimeWrap::type_spec` — `src/type_spec/datetime_specs.rs:781` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::TimeWrap::type_spec` — `src/type_spec/datetime_specs.rs:801` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::OffsetDateTime::type_spec` — `src/type_spec/datetime_specs.rs:836` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::PrimitiveDateTime::type_spec` — `src/type_spec/datetime_specs.rs:853` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::Time::type_spec` — `src/type_spec/datetime_specs.rs:870` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::Date::type_spec` — `src/type_spec/datetime_specs.rs:887` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::DateWrap::type_spec` — `src/type_spec/datetime_specs.rs:904` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::Duration::type_spec` — `src/type_spec/datetime_specs.rs:924` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::DurationWrap::type_spec` — `src/type_spec/datetime_specs.rs:944` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::Month::type_spec` — `src/type_spec/datetime_specs.rs:964` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::MonthWrap::type_spec` — `src/type_spec/datetime_specs.rs:981` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::Weekday::type_spec` — `src/type_spec/datetime_specs.rs:1001` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::WeekdayWrap::type_spec` — `src/type_spec/datetime_specs.rs:1018` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::UtcDateTime::type_spec` — `src/type_spec/datetime_specs.rs:1038` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::UtcDateTimeWrap::type_spec` — `src/type_spec/datetime_specs.rs:1055` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::UtcOffset::type_spec` — `src/type_spec/datetime_specs.rs:1075` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::UtcOffsetWrap::type_spec` — `src/type_spec/datetime_specs.rs:1094` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::ComponentRange::type_spec` — `src/type_spec/datetime_specs.rs:1114` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::ComponentRangeWrap::type_spec` — `src/type_spec/datetime_specs.rs:1134` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::ConversionRange::type_spec` — `src/type_spec/datetime_specs.rs:1154` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::ConversionRangeWrap::type_spec` — `src/type_spec/datetime_specs.rs:1174` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::DifferentVariant::type_spec` — `src/type_spec/datetime_specs.rs:1194` — `.expect("valid TypeSpec")`
- [ ] `type_spec::datetime_specs::time_specs::DifferentVariantWrap::type_spec` — `src/type_spec/datetime_specs.rs:1214` — `.expect("valid TypeSpec")`
- [ ] `type_spec::egui_specs::egui_impls::_egui_type_spec` — `src/type_spec/egui_specs.rs:64` — `.expect("valid SpecCategory")`
- [ ] `type_spec::egui_specs::egui_impls::_egui_type_spec` — `src/type_spec/egui_specs.rs:70` — `.expect("valid SpecEntry")`
- [ ] `type_spec::egui_specs::egui_impls::_egui_type_spec` — `src/type_spec/egui_specs.rs:80` — `.expect("valid SpecCategory")`
- [ ] `type_spec::egui_specs::egui_impls::_egui_type_spec` — `src/type_spec/egui_specs.rs:96` — `.expect("valid TypeSpec")`
- [ ] `type_spec::egui_winit_specs::EguiWinitRenderer::type_spec` — `src/type_spec/egui_winit_specs.rs:15` — `.expect("valid SpecCategory")`
- [ ] `type_spec::egui_winit_specs::EguiWinitRenderer::type_spec` — `src/type_spec/egui_winit_specs.rs:37` — `.expect("valid SpecCategory")`
- [ ] `type_spec::egui_winit_specs::EguiWinitRenderer::type_spec` — `src/type_spec/egui_winit_specs.rs:48` — `.expect("valid TypeSpec")`
- [ ] `type_spec::egui_winit_specs::EguiWinitTheme::type_spec` — `src/type_spec/egui_winit_specs.rs:75` — `.expect("valid SpecCategory")`
- [ ] `type_spec::egui_winit_specs::EguiWinitTheme::type_spec` — `src/type_spec/egui_winit_specs.rs:96` — `.expect("valid SpecCategory")`
- [ ] `type_spec::egui_winit_specs::EguiWinitTheme::type_spec` — `src/type_spec/egui_winit_specs.rs:107` — `.expect("valid TypeSpec")`
- [ ] `type_spec::egui_winit_specs::EguiWinitDescriptor::type_spec` — `src/type_spec/egui_winit_specs.rs:134` — `.expect("valid SpecCategory")`
- [ ] `type_spec::egui_winit_specs::EguiWinitDescriptor::type_spec` — `src/type_spec/egui_winit_specs.rs:199` — `.expect("valid SpecCategory")`
- [ ] `type_spec::egui_winit_specs::EguiWinitDescriptor::type_spec` — `src/type_spec/egui_winit_specs.rs:212` — `.expect("valid TypeSpec")`
- [ ] `type_spec::float_contracts::F32Default::type_spec` — `src/type_spec/float_contracts.rs:133` — `.expect("valid TypeSpec")`
- [ ] `type_spec::float_contracts::F64Default::type_spec` — `src/type_spec/float_contracts.rs:151` — `.expect("valid TypeSpec")`
- [ ] `type_spec::georaster_specs::georaster_impls::GeoTiffReader::type_spec` — `src/type_spec/georaster_specs.rs:221` — `.expect("valid SpecCategory")`
- [ ] `type_spec::georaster_specs::georaster_impls::GeoTiffReader::type_spec` — `src/type_spec/georaster_specs.rs:236` — `.expect("valid SpecCategory")`
- [ ] `type_spec::georaster_specs::georaster_impls::GeoTiffReader::type_spec` — `src/type_spec/georaster_specs.rs:255` — `.expect("valid TypeSpec")`
- [ ] `type_spec::georaster_specs::georaster_impls::Pixels::type_spec` — `src/type_spec/georaster_specs.rs:269` — `.expect("valid SpecCategory")`
- [ ] `type_spec::georaster_specs::georaster_impls::Pixels::type_spec` — `src/type_spec/georaster_specs.rs:284` — `.expect("valid SpecCategory")`
- [ ] `type_spec::georaster_specs::georaster_impls::Pixels::type_spec` — `src/type_spec/georaster_specs.rs:303` — `.expect("valid TypeSpec")`
- [ ] `type_spec::http_specs::reqwest_specs::StatusCodeValid::type_spec` — `src/type_spec/http_specs.rs:58` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::StatusCodeValid::type_spec` — `src/type_spec/http_specs.rs:71` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::StatusCodeValid::type_spec` — `src/type_spec/http_specs.rs:83` — `.expect("valid TypeSpec")`
- [ ] `type_spec::http_specs::reqwest_specs::Client::type_spec` — `src/type_spec/http_specs.rs:103` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::Client::type_spec` — `src/type_spec/http_specs.rs:116` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::Client::type_spec` — `src/type_spec/http_specs.rs:130` — `.expect("valid TypeSpec")`
- [ ] `type_spec::http_specs::reqwest_specs::HeaderValue::type_spec` — `src/type_spec/http_specs.rs:214` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::HeaderValue::type_spec` — `src/type_spec/http_specs.rs:227` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::HeaderValue::type_spec` — `src/type_spec/http_specs.rs:242` — `.expect("valid TypeSpec")`
- [ ] `type_spec::http_specs::reqwest_specs::RequestBuilder::type_spec` — `src/type_spec/http_specs.rs:548` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::RequestBuilder::type_spec` — `src/type_spec/http_specs.rs:566` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::RequestBuilder::type_spec` — `src/type_spec/http_specs.rs:579` — `.expect("valid TypeSpec")`
- [ ] `type_spec::http_specs::reqwest_specs::Response::type_spec` — `src/type_spec/http_specs.rs:596` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::Response::type_spec` — `src/type_spec/http_specs.rs:620` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::Response::type_spec` — `src/type_spec/http_specs.rs:633` — `.expect("valid TypeSpec")`
- [ ] `type_spec::http_specs::reqwest_specs::Error::type_spec` — `src/type_spec/http_specs.rs:653` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::Error::type_spec` — `src/type_spec/http_specs.rs:676` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::Error::type_spec` — `src/type_spec/http_specs.rs:743` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::Error::type_spec` — `src/type_spec/http_specs.rs:771` — `.expect("valid SpecCategory")`
- [ ] `type_spec::http_specs::reqwest_specs::Error::type_spec` — `src/type_spec/http_specs.rs:795` — `.expect("valid TypeSpec")`
- [ ] `type_spec::TypeSpec::build_select` — `src/type_spec/mod.rs:198` — `.expect("valid SpecEntry")`
- [ ] `type_spec::TypeSpec::build_select` — `src/type_spec/mod.rs:206` — `.expect("valid SpecCategory")`
- [ ] `type_spec::TypeSpec::build_select` — `src/type_spec/mod.rs:212` — `.expect("valid TypeSpec")`
- [ ] `type_spec::proj_specs::proj_impls::ProjArea::type_spec` — `src/type_spec/proj_specs.rs:14` — `.expect("valid SpecCategory")`
- [ ] `type_spec::proj_specs::proj_impls::ProjArea::type_spec` — `src/type_spec/proj_specs.rs:43` — `.expect("valid SpecCategory")`
- [ ] `type_spec::proj_specs::proj_impls::ProjArea::type_spec` — `src/type_spec/proj_specs.rs:64` — `.expect("valid TypeSpec")`
- [ ] `type_spec::ratatui_specs::ratatui_impls::_ratatui_select_spec` — `src/type_spec/ratatui_specs.rs:115` — `.expect("valid SpecCategory")`
- [ ] `type_spec::ratatui_specs::ratatui_impls::_ratatui_select_spec` — `src/type_spec/ratatui_specs.rs:121` — `.expect("valid SpecEntry")`
- [ ] `type_spec::ratatui_specs::ratatui_impls::_ratatui_select_spec` — `src/type_spec/ratatui_specs.rs:131` — `.expect("valid SpecCategory")`
- [ ] `type_spec::ratatui_specs::ratatui_impls::_ratatui_select_spec` — `src/type_spec/ratatui_specs.rs:147` — `.expect("valid TypeSpec")`
- [ ] `type_spec::scalars::f32::type_spec` — `src/type_spec/scalars.rs:12` — `.expect("valid bounds")`
- [ ] `type_spec::scalars::f32::type_spec` — `src/type_spec/scalars.rs:31` — `.expect("valid special_values")`
- [ ] `type_spec::scalars::f32::type_spec` — `src/type_spec/scalars.rs:53` — `.expect("valid TypeSpec")`
- [ ] `type_spec::scalars::f64::type_spec` — `src/type_spec/scalars.rs:75` — `.expect("valid bounds")`
- [ ] `type_spec::scalars::f64::type_spec` — `src/type_spec/scalars.rs:96` — `.expect("valid special_values")`
- [ ] `type_spec::scalars::f64::type_spec` — `src/type_spec/scalars.rs:118` — `.expect("valid TypeSpec")`
- [ ] `type_spec::scalars::bool::type_spec` — `src/type_spec/scalars.rs:140` — `.expect("valid values")`
- [ ] `type_spec::scalars::bool::type_spec` — `src/type_spec/scalars.rs:163` — `.expect("valid TypeSpec")`
- [ ] `type_spec::scalars::char::type_spec` — `src/type_spec/scalars.rs:182` — `.expect("valid requires")`
- [ ] `type_spec::scalars::char::type_spec` — `src/type_spec/scalars.rs:197` — `.expect("valid bounds")`
- [ ] `type_spec::scalars::char::type_spec` — `src/type_spec/scalars.rs:216` — `.expect("valid TypeSpec")`
- [ ] `type_spec::std_extras::DurationPositive::type_spec` — `src/type_spec/std_extras.rs:16` — `.expect("valid SpecCategory")`
- [ ] `type_spec::std_extras::DurationPositive::type_spec` — `src/type_spec/std_extras.rs:30` — `.expect("valid TypeSpec")`
- [ ] `type_spec::string_contracts::StringNonEmpty::type_spec` — `src/type_spec/string_contracts.rs:11` — `.expect("valid SpecCategory")`
- [ ] `type_spec::string_contracts::StringNonEmpty::type_spec` — `src/type_spec/string_contracts.rs:31` — `.expect("valid SpecCategory")`
- [ ] `type_spec::string_contracts::StringNonEmpty::type_spec` — `src/type_spec/string_contracts.rs:45` — `.expect("valid TypeSpec")`
- [ ] `type_spec::string_contracts::StringDefault::type_spec` — `src/type_spec/string_contracts.rs:66` — `.expect("valid TypeSpec")`
- [ ] `type_spec::strings::String::type_spec` — `src/type_spec/strings.rs:12` — `.expect("valid ensures")`
- [ ] `type_spec::strings::String::type_spec` — `src/type_spec/strings.rs:30` — `.expect("valid fields")`
- [ ] `type_spec::strings::String::type_spec` — `src/type_spec/strings.rs:44` — `.expect("valid TypeSpec")`
- [ ] `type_spec::url_specs::url_impls::Url::type_spec` — `src/type_spec/url_specs.rs:111` — `.expect("valid TypeSpec")`
- [ ] `type_spec::url_specs::url_impls::SyntaxViolationSelect::type_spec` — `src/type_spec/url_specs.rs:143` — `.expect("valid TypeSpec")`
- [ ] `type_spec::uuid_specs::uuid_impls::Uuid::type_spec` — `src/type_spec/uuid_specs.rs:65` — `.expect("valid TypeSpec")`
- [ ] `type_spec::wgpu_specs::wgpu_impls::_wgpu_select_type_spec` — `src/type_spec/wgpu_specs.rs:23` — `.expect("valid SpecCategory")`
- [ ] `type_spec::wgpu_specs::wgpu_impls::_wgpu_select_type_spec` — `src/type_spec/wgpu_specs.rs:29` — `.expect("valid SpecEntry")`
- [ ] `type_spec::wgpu_specs::wgpu_impls::_wgpu_select_type_spec` — `src/type_spec/wgpu_specs.rs:39` — `.expect("valid SpecCategory")`
- [ ] `type_spec::wgpu_specs::wgpu_impls::_wgpu_select_type_spec` — `src/type_spec/wgpu_specs.rs:55` — `.expect("valid TypeSpec")`
- [ ] `type_spec::wgpu_specs::wgpu_impls::_wgpu_struct_fields_spec` — `src/type_spec/wgpu_specs.rs:283` — `.expect("valid SpecCategory")`
- [ ] `type_spec::wgpu_specs::wgpu_impls::_wgpu_struct_fields_spec` — `src/type_spec/wgpu_specs.rs:289` — `.expect("valid SpecEntry")`
- [ ] `type_spec::wgpu_specs::wgpu_impls::_wgpu_struct_fields_spec` — `src/type_spec/wgpu_specs.rs:299` — `.expect("valid TypeSpec")`
- [ ] `type_spec::winit_specs::winit_impls::_winit_select_type_spec` — `src/type_spec/winit_specs.rs:58` — `.expect("valid SpecCategory")`
- [ ] `type_spec::winit_specs::winit_impls::_winit_select_type_spec` — `src/type_spec/winit_specs.rs:64` — `.expect("valid SpecEntry")`
- [ ] `type_spec::winit_specs::winit_impls::_winit_select_type_spec` — `src/type_spec/winit_specs.rs:74` — `.expect("valid SpecCategory")`
- [ ] `type_spec::winit_specs::winit_impls::_winit_select_type_spec` — `src/type_spec/winit_specs.rs:92` — `.expect("valid TypeSpec")`
- [ ] `type_spec::winit_specs::winit_impls::WinitPhysicalSize::type_spec` — `src/type_spec/winit_specs.rs:157` — `.expect("valid TypeSpec")`
- [ ] `type_spec::winit_specs::winit_impls::WinitLogicalSize::type_spec` — `src/type_spec/winit_specs.rs:176` — `.expect("valid TypeSpec")`
- [ ] `type_spec::winit_specs::winit_impls::WinitLogicalPosition::type_spec` — `src/type_spec/winit_specs.rs:195` — `.expect("valid TypeSpec")`
- [ ] `type_spec::winit_specs::winit_impls::WinitWindowAttributes::type_spec` — `src/type_spec/winit_specs.rs:214` — `.expect("valid SpecCategory")`
- [ ] `type_spec::winit_specs::winit_impls::WinitWindowAttributes::type_spec` — `src/type_spec/winit_specs.rs:264` — `.expect("valid TypeSpec")`
- [ ] `type_spec::winit_specs::winit_impls::_winit_size_fields` — `src/type_spec/winit_specs.rs:286` — `.expect("valid SpecCategory")`
- [ ] `type_spec::winit_specs::winit_impls::_winit_position_fields` — `src/type_spec/winit_specs.rs:305` — `.expect("valid SpecCategory")`
- [ ] `value_impl::Value::type_spec` — `src/value_impl.rs:359` — `.expect("valid TypeSpec")`
- [ ] `verification::proof_helpers::kani_numeric_positive` — `src/verification/proof_helpers.rs:72` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::kani_numeric_positive` — `src/verification/proof_helpers.rs:73` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::kani_numeric_nonneg` — `src/verification/proof_helpers.rs:97` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::kani_numeric_nonneg` — `src/verification/proof_helpers.rs:98` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::kani_numeric_nonzero` — `src/verification/proof_helpers.rs:122` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::kani_numeric_nonzero` — `src/verification/proof_helpers.rs:123` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::kani_bool_true` — `src/verification/proof_helpers.rs:147` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::kani_bool_false` — `src/verification/proof_helpers.rs:171` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::kani_float_positive` — `src/verification/proof_helpers.rs:195` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::kani_float_positive` — `src/verification/proof_helpers.rs:196` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::kani_float_nonneg` — `src/verification/proof_helpers.rs:222` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::kani_float_nonneg` — `src/verification/proof_helpers.rs:223` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::kani_float_finite` — `src/verification/proof_helpers.rs:248` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::kani_float_finite` — `src/verification/proof_helpers.rs:249` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::verus_numeric_positive` — `src/verification/proof_helpers.rs:273` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::verus_numeric_positive` — `src/verification/proof_helpers.rs:274` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::verus_numeric_positive` — `src/verification/proof_helpers.rs:275` — `.expect("valid fn ident")`
- [ ] `verification::proof_helpers::verus_numeric_positive` — `src/verification/proof_helpers.rs:278` — `.expect("valid fn ident")`
- [ ] `verification::proof_helpers::verus_numeric_nonzero` — `src/verification/proof_helpers.rs:301` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::verus_numeric_nonzero` — `src/verification/proof_helpers.rs:302` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::verus_numeric_nonzero` — `src/verification/proof_helpers.rs:303` — `.expect("valid fn ident")`
- [ ] `verification::proof_helpers::verus_numeric_nonzero` — `src/verification/proof_helpers.rs:306` — `.expect("valid fn ident")`
- [ ] `verification::proof_helpers::creusot_numeric_positive` — `src/verification/proof_helpers.rs:333` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::creusot_numeric_positive` — `src/verification/proof_helpers.rs:334` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::creusot_numeric_positive` — `src/verification/proof_helpers.rs:335` — `.expect("valid fn ident")`
- [ ] `verification::proof_helpers::creusot_numeric_positive` — `src/verification/proof_helpers.rs:338` — `.expect("valid fn ident")`
- [ ] `verification::proof_helpers::creusot_numeric_nonzero` — `src/verification/proof_helpers.rs:360` — `.expect("valid type ident")`
- [ ] `verification::proof_helpers::creusot_numeric_nonzero` — `src/verification/proof_helpers.rs:361` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::creusot_numeric_nonzero` — `src/verification/proof_helpers.rs:362` — `.expect("valid fn ident")`
- [ ] `verification::proof_helpers::creusot_numeric_nonzero` — `src/verification/proof_helpers.rs:365` — `.expect("valid fn ident")`
- [ ] `verification::proof_helpers::kani_pointer_satisfies` — `src/verification/proof_helpers.rs:762` — `.expect("valid ident")`
- [ ] `verification::proof_helpers::kani_integer_default` — `src/verification/proof_helpers.rs:881` — `.expect("valid ident")`
- [ ] `verification::proof_helpers::kani_integer_default` — `src/verification/proof_helpers.rs:882` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::kani_float_default` — `src/verification/proof_helpers.rs:919` — `.expect("valid ident")`
- [ ] `verification::proof_helpers::kani_float_default` — `src/verification/proof_helpers.rs:920` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::kani_single_variant_enum` — `src/verification/proof_helpers.rs:973` — `.expect("valid enum name")`
- [ ] `verification::proof_helpers::kani_first_variant_constructible` — `src/verification/proof_helpers.rs:997` — `.expect("valid enum name")`
- [ ] `verification::proof_helpers::kani_first_variant_constructible` — `src/verification/proof_helpers.rs:998` — `.expect("valid variant path")`
- [ ] `verification::proof_helpers::verus_single_variant_enum` — `src/verification/proof_helpers.rs:1018` — `.expect("valid enum name")`
- [ ] `verification::proof_helpers::creusot_single_variant_enum` — `src/verification/proof_helpers.rs:1036` — `.expect("valid enum name")`
- [ ] `verification::proof_helpers::kani_unit_struct` — `src/verification/proof_helpers.rs:1058` — `.expect("valid struct name")`
- [ ] `verification::proof_helpers::verus_unit_struct` — `src/verification/proof_helpers.rs:1076` — `.expect("valid struct name")`
- [ ] `verification::proof_helpers::creusot_unit_struct` — `src/verification/proof_helpers.rs:1092` — `.expect("valid struct name")`
- [ ] `verification::proof_helpers::verus_integer_default` — `src/verification/proof_helpers.rs:1168` — `.expect("valid wrapper")`
- [ ] `verification::proof_helpers::verus_integer_default` — `src/verification/proof_helpers.rs:1169` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::creusot_integer_default` — `src/verification/proof_helpers.rs:1188` — `.expect("valid wrapper")`
- [ ] `verification::proof_helpers::creusot_integer_default` — `src/verification/proof_helpers.rs:1189` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::verus_float_default` — `src/verification/proof_helpers.rs:1204` — `.expect("valid wrapper")`
- [ ] `verification::proof_helpers::verus_float_default` — `src/verification/proof_helpers.rs:1205` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::creusot_float_default` — `src/verification/proof_helpers.rs:1223` — `.expect("valid wrapper")`
- [ ] `verification::proof_helpers::creusot_float_default` — `src/verification/proof_helpers.rs:1224` — `.expect("valid seed type")`
- [ ] `verification::proof_helpers::kani_multi_variant_enum` — `src/verification/proof_helpers.rs:1477` — `.expect("valid enum name")`
- [ ] `verification::proof_helpers::kani_multi_variant_enum` — `src/verification/proof_helpers.rs:1478` — `.expect("valid variant path")`
- [ ] `verification::proof_helpers::verus_multi_variant_enum` — `src/verification/proof_helpers.rs:1499` — `.expect("valid enum name")`
- [ ] `verification::proof_helpers::creusot_multi_variant_enum` — `src/verification/proof_helpers.rs:1515` — `.expect("valid enum name")`
- [ ] `verification::proof_helpers::kani_atomic` — `src/verification/proof_helpers.rs:1779` — `.expect("valid atomic path")`
- [ ] `verification::proof_helpers::kani_atomic` — `src/verification/proof_helpers.rs:1780` — `.expect("valid primitive type")`
- [ ] `verification::proof_helpers::verus_atomic` — `src/verification/proof_helpers.rs:1807` — `.expect("valid primitive type")`
- [ ] `verification::proof_helpers::verus_atomic` — `src/verification/proof_helpers.rs:1808` — `.expect("valid atomic path")`
- [ ] `verification::proof_helpers::creusot_atomic` — `src/verification/proof_helpers.rs:1831` — `.expect("valid primitive type")`
- [ ] `verification::proof_helpers::creusot_atomic` — `src/verification/proof_helpers.rs:1832` — `.expect("valid atomic path")`
- [ ] `verification::types::collections::VecNonEmpty::json_schema` — `src/verification/types/collections.rs:1552` — `.expect("schema to value")`
- [ ] `verification::types::tuples::Tuple2::json_schema` — `src/verification/types/tuples.rs:265` — `.expect("schema")`
- [ ] `verification::types::tuples::Tuple2::json_schema` — `src/verification/types/tuples.rs:266` — `.expect("schema")`
- [ ] `verification::types::tuples::Tuple3::json_schema` — `src/verification/types/tuples.rs:309` — `.expect("schema")`
- [ ] `verification::types::tuples::Tuple3::json_schema` — `src/verification/types/tuples.rs:310` — `.expect("schema")`
- [ ] `verification::types::tuples::Tuple3::json_schema` — `src/verification/types/tuples.rs:311` — `.expect("schema")`
- [ ] `verification::types::tuples::Tuple4::json_schema` — `src/verification/types/tuples.rs:367` — `.expect("schema")`
- [ ] `verification::types::tuples::Tuple4::json_schema` — `src/verification/types/tuples.rs:368` — `.expect("schema")`
- [ ] `verification::types::tuples::Tuple4::json_schema` — `src/verification/types/tuples.rs:369` — `.expect("schema")`
- [ ] `verification::types::tuples::Tuple4::json_schema` — `src/verification/types/tuples.rs:370` — `.expect("schema")`
- [ ] `verification::types::utf8::Utf8Bytes::as_str` — `src/verification/types/utf8.rs:83` — `.expect("UTF-8 validated in constructor")`

### PANIC-SOURCE-PANIC

- [ ] `emit_code::parse_expr_tokens` — `src/emit_code.rs:296` — `panic!("invalid {context} expression `{src}`: {error}")`
- [ ] `plugin::descriptor::make_descriptor_ctx` — `src/plugin/descriptor.rs:223` — `panic!("context type mismatch: expected {}" , std :: any :: type_name ::< Ctx >…)`
- [ ] `primitives::georaster_types::photometric_interpretation::PhotometricInterpretation::to_code_literal` — `src/primitives/georaster_types/photometric_interpretation.rs:153` — `panic!("unsupported future PhotometricInterpretation variant")`
- [ ] `primitives::georaster_types::planar_configuration::PlanarConfiguration::to_code_literal` — `src/primitives/georaster_types/planar_configuration.rs:117` — `panic!("unsupported future PlanarConfiguration variant")`
- [ ] `primitives::georaster_types::raster_value::RasterValue::to_code_literal` — `src/primitives/georaster_types/raster_value.rs:290` — `panic!("unsupported future RasterValue variant")`
- [ ] `verification::types::collections::HashMapNonEmpty::get` — `src/verification/types/collections.rs:588` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::collections::HashMapNonEmpty::into_inner` — `src/verification/types/collections.rs:601` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::collections::HashMapNonEmpty::len` — `src/verification/types/collections.rs:619` — `panic!("len() not supported in Kani verification")`
- [ ] `verification::types::collections::HashMapNonEmpty::is_empty` — `src/verification/types/collections.rs:625` — `panic!("is_empty() not supported in Kani verification")`
- [ ] `verification::types::collections::BTreeMapNonEmpty::get` — `src/verification/types/collections.rs:722` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::collections::BTreeMapNonEmpty::into_inner` — `src/verification/types/collections.rs:734` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::collections::BTreeMapNonEmpty::len` — `src/verification/types/collections.rs:752` — `panic!("len() not supported in Kani verification")`
- [ ] `verification::types::collections::BTreeMapNonEmpty::is_empty` — `src/verification/types/collections.rs:758` — `panic!("is_empty() not supported in Kani verification")`
- [ ] `verification::types::collections::HashSetNonEmpty::get` — `src/verification/types/collections.rs:857` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::collections::HashSetNonEmpty::into_inner` — `src/verification/types/collections.rs:868` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::collections::HashSetNonEmpty::len` — `src/verification/types/collections.rs:885` — `panic!("len() not supported in Kani verification")`
- [ ] `verification::types::collections::HashSetNonEmpty::is_empty` — `src/verification/types/collections.rs:890` — `panic!("is_empty() not supported in Kani verification")`
- [ ] `verification::types::collections::BTreeSetNonEmpty::get` — `src/verification/types/collections.rs:982` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::collections::BTreeSetNonEmpty::into_inner` — `src/verification/types/collections.rs:993` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::collections::BTreeSetNonEmpty::len` — `src/verification/types/collections.rs:1010` — `panic!("len() not supported in Kani verification")`
- [ ] `verification::types::collections::BTreeSetNonEmpty::is_empty` — `src/verification/types/collections.rs:1015` — `panic!("is_empty() not supported in Kani verification")`
- [ ] `verification::types::collections::VecDequeNonEmpty::get` — `src/verification/types/collections.rs:1111` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::collections::VecDequeNonEmpty::into_inner` — `src/verification/types/collections.rs:1122` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::collections::VecDequeNonEmpty::len` — `src/verification/types/collections.rs:1139` — `panic!("len() not supported in Kani verification")`
- [ ] `verification::types::collections::VecDequeNonEmpty::is_empty` — `src/verification/types/collections.rs:1144` — `panic!("is_empty() not supported in Kani verification")`
- [ ] `verification::types::collections::LinkedListNonEmpty::get` — `src/verification/types/collections.rs:1236` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::collections::LinkedListNonEmpty::into_inner` — `src/verification/types/collections.rs:1247` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::collections::LinkedListNonEmpty::len` — `src/verification/types/collections.rs:1264` — `panic!("len() not supported in Kani verification")`
- [ ] `verification::types::collections::LinkedListNonEmpty::is_empty` — `src/verification/types/collections.rs:1269` — `panic!("is_empty() not supported in Kani verification")`
- [ ] `verification::types::datetimes::DateTimeUtcAfter::get` — `src/verification/types/datetimes.rs:76` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::datetimes::DateTimeUtcAfter::threshold` — `src/verification/types/datetimes.rs:87` — `panic!("threshold() not supported in Kani verification")`
- [ ] `verification::types::datetimes::DateTimeUtcAfter::into_inner` — `src/verification/types/datetimes.rs:98` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::datetimes::DateTimeUtcBefore::get` — `src/verification/types/datetimes.rs:204` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::datetimes::DateTimeUtcBefore::threshold` — `src/verification/types/datetimes.rs:215` — `panic!("threshold() not supported in Kani verification")`
- [ ] `verification::types::datetimes::DateTimeUtcBefore::into_inner` — `src/verification/types/datetimes.rs:226` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::datetimes::NaiveDateTimeAfter::get` — `src/verification/types/datetimes.rs:333` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::datetimes::NaiveDateTimeAfter::threshold` — `src/verification/types/datetimes.rs:344` — `panic!("threshold() not supported in Kani verification")`
- [ ] `verification::types::datetimes::NaiveDateTimeAfter::into_inner` — `src/verification/types/datetimes.rs:355` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::datetimes::TimestampAfter::get` — `src/verification/types/datetimes.rs:531` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::datetimes::TimestampAfter::threshold` — `src/verification/types/datetimes.rs:542` — `panic!("threshold() not supported in Kani verification")`
- [ ] `verification::types::datetimes::TimestampAfter::into_inner` — `src/verification/types/datetimes.rs:553` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::datetimes::TimestampBefore::get` — `src/verification/types/datetimes.rs:659` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::datetimes::TimestampBefore::threshold` — `src/verification/types/datetimes.rs:670` — `panic!("threshold() not supported in Kani verification")`
- [ ] `verification::types::datetimes::TimestampBefore::into_inner` — `src/verification/types/datetimes.rs:681` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::datetimes::OffsetDateTimeAfter::get` — `src/verification/types/datetimes.rs:5463` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::datetimes::OffsetDateTimeAfter::threshold` — `src/verification/types/datetimes.rs:5474` — `panic!("threshold() not supported in Kani verification")`
- [ ] `verification::types::datetimes::OffsetDateTimeAfter::into_inner` — `src/verification/types/datetimes.rs:5485` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::datetimes::OffsetDateTimeBefore::get` — `src/verification/types/datetimes.rs:5602` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::datetimes::OffsetDateTimeBefore::threshold` — `src/verification/types/datetimes.rs:5613` — `panic!("threshold() not supported in Kani verification")`
- [ ] `verification::types::datetimes::OffsetDateTimeBefore::into_inner` — `src/verification/types/datetimes.rs:5624` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::http::status_code::StatusCodeValid::get` — `src/verification/types/http/status_code.rs:64` — `panic!("StatusCodeValid::get() not available in Kani mode")`
- [ ] `verification::types::http::status_code::StatusCodeValid::into_inner` — `src/verification/types/http/status_code.rs:69` — `panic!("StatusCodeValid::into_inner() not available in Kani mode")`
- [ ] `verification::types::regexes::RegexValid::get` — `src/verification/types/regexes.rs:105` — `panic!("RegexValid::get() not available in Kani mode - use symbolic validation")`
- [ ] `verification::types::regexes::RegexValid::into_inner` — `src/verification/types/regexes.rs:110` — `panic!("RegexValid::into_inner() not available in Kani mode - use symbolic vali…)`
- [ ] `verification::types::regexes::RegexValid::as_str` — `src/verification/types/regexes.rs:120` — `panic!("RegexValid::as_str() not available in Kani mode - use symbolic validati…)`
- [ ] `verification::types::regexes::RegexSetValid::get` — `src/verification/types/regexes.rs:219` — `panic!("RegexSetValid::get() not available in Kani mode - use symbolic validati…)`
- [ ] `verification::types::regexes::RegexSetValid::into_inner` — `src/verification/types/regexes.rs:224` — `panic!("RegexSetValid::into_inner() not available in Kani mode - use symbolic v…)`
- [ ] `verification::types::regexes::RegexCaseInsensitive::get` — `src/verification/types/regexes.rs:317` — `panic!("RegexCaseInsensitive::get() not available in Kani mode - use symbolic v…)`
- [ ] `verification::types::regexes::RegexCaseInsensitive::into_inner` — `src/verification/types/regexes.rs:322` — `panic!("RegexCaseInsensitive::into_inner() not available in Kani mode - use sym…)`
- [ ] `verification::types::regexes::RegexCaseInsensitive::as_str` — `src/verification/types/regexes.rs:334` — `panic!("RegexCaseInsensitive::as_str() not available in Kani mode - use symboli…)`
- [ ] `verification::types::regexes::RegexMultiline::get` — `src/verification/types/regexes.rs:415` — `panic!("RegexMultiline::get() not available in Kani mode - use symbolic validat…)`
- [ ] `verification::types::regexes::RegexMultiline::into_inner` — `src/verification/types/regexes.rs:420` — `panic!("RegexMultiline::into_inner() not available in Kani mode - use symbolic …)`
- [ ] `verification::types::regexes::RegexMultiline::as_str` — `src/verification/types/regexes.rs:430` — `panic!("RegexMultiline::as_str() not available in Kani mode - use symbolic vali…)`
- [ ] `verification::types::regexes::RegexSetNonEmpty::get` — `src/verification/types/regexes.rs:534` — `panic!("RegexSetNonEmpty::get() not available in Kani mode - use symbolic valid…)`
- [ ] `verification::types::regexes::RegexSetNonEmpty::into_inner` — `src/verification/types/regexes.rs:539` — `panic!("RegexSetNonEmpty::into_inner() not available in Kani mode - use symboli…)`
- [ ] `verification::types::urls::UrlValid::get` — `src/verification/types/urls.rs:83` — `panic!("UrlValid::get() not available in Kani mode - use symbolic validation")`
- [ ] `verification::types::urls::UrlValid::into_inner` — `src/verification/types/urls.rs:88` — `panic!("UrlValid::into_inner() not available in Kani mode - use symbolic valida…)`
- [ ] `verification::types::urls::UrlHttps::get` — `src/verification/types/urls.rs:183` — `panic!("UrlHttps::get() not available in Kani mode - use symbolic validation")`
- [ ] `verification::types::urls::UrlHttps::into_inner` — `src/verification/types/urls.rs:188` — `panic!("UrlHttps::into_inner() not available in Kani mode - use symbolic valida…)`
- [ ] `verification::types::urls::UrlHttp::get` — `src/verification/types/urls.rs:282` — `panic!("UrlHttp::get() not available in Kani mode - use symbolic validation")`
- [ ] `verification::types::urls::UrlHttp::into_inner` — `src/verification/types/urls.rs:287` — `panic!("UrlHttp::into_inner() not available in Kani mode - use symbolic validat…)`
- [ ] `verification::types::urls::UrlWithHost::get` — `src/verification/types/urls.rs:381` — `panic!("UrlWithHost::get() not available in Kani mode - use symbolic validation…)`
- [ ] `verification::types::urls::UrlWithHost::into_inner` — `src/verification/types/urls.rs:386` — `panic!("UrlWithHost::into_inner() not available in Kani mode - use symbolic val…)`
- [ ] `verification::types::urls::UrlCanBeBase::get` — `src/verification/types/urls.rs:480` — `panic!("UrlCanBeBase::get() not available in Kani mode - use symbolic validatio…)`
- [ ] `verification::types::urls::UrlCanBeBase::into_inner` — `src/verification/types/urls.rs:485` — `panic!("UrlCanBeBase::into_inner() not available in Kani mode - use symbolic va…)`
- [ ] `verification::types::values::ValueObject::get` — `src/verification/types/values.rs:68` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::values::ValueObject::into_inner` — `src/verification/types/values.rs:79` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::values::ValueArray::get` — `src/verification/types/values.rs:216` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::values::ValueArray::into_inner` — `src/verification/types/values.rs:227` — `panic!("into_inner() not supported in Kani verification")`
- [ ] `verification::types::values::ValueNonNull::get` — `src/verification/types/values.rs:358` — `panic!("get() not supported in Kani verification")`
- [ ] `verification::types::values::ValueNonNull::into_inner` — `src/verification/types/values.rs:369` — `panic!("into_inner() not supported in Kani verification")`

### PANIC-SOURCE-UNREACHABLE

- [ ] `datetime_chrono::InternalNumeric::to_code_literal` — `src/datetime_chrono.rs:4660` — `unreachable!("chrono::format::InternalNumeric is uninhabited; to_code_literal is unre…)`
- [ ] `datetime_chrono::InternalNumericWrap::serialize` — `src/datetime_chrono.rs:4687` — `unreachable!("InternalNumericWrap is uninhabited — serialize is unreachable")`
- [ ] `datetime_chrono::InternalNumericWrap::to_code_literal` — `src/datetime_chrono.rs:4797` — `unreachable!("InternalNumericWrap is uninhabited — to_code_literal is unreachable")`
- [ ] `emit_code::SyntaxViolation::to_code_literal` — `src/emit_code.rs:1181` — `unreachable!("unknown SyntaxViolation variant")`
- [ ] `primitives::bevy_types::ui::BevyMinTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1316` — `unreachable!()`
- [ ] `primitives::bevy_types::ui::BevyMaxTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1603` — `unreachable!()`
- [ ] `type_graph::plugin::make_list_tool` — `src/type_graph/plugin.rs:215` — `unreachable!()`
- [ ] `type_graph::plugin::make_graph_tool` — `src/type_graph/plugin.rs:248` — `unreachable!()`
- [ ] `type_graph::plugin::make_describe_edges_tool` — `src/type_graph/plugin.rs:273` — `unreachable!()`
- [ ] `type_spec::type_spec_plugin::make_describe_tool` — `src/type_spec/type_spec_plugin.rs:162` — `unreachable!()`
- [ ] `type_spec::type_spec_plugin::make_explore_tool` — `src/type_spec/type_spec_plugin.rs:190` — `unreachable!()`

## `elicitation_creusot`

### PANIC-SOURCE-EXPECT

- [ ] `datetimes_chrono::verify_datetime_utc_after_valid` — `src/datetimes_chrono.rs:17` — `.expect("Valid threshold")`
- [ ] `datetimes_chrono::verify_datetime_utc_after_valid` — `src/datetimes_chrono.rs:20` — `.expect("Valid datetime")`
- [ ] `datetimes_chrono::verify_datetime_utc_after_invalid` — `src/datetimes_chrono.rs:33` — `.expect("Valid threshold")`
- [ ] `datetimes_chrono::verify_datetime_utc_after_invalid` — `src/datetimes_chrono.rs:36` — `.expect("Valid datetime")`
- [ ] `datetimes_chrono::verify_datetime_utc_before_valid` — `src/datetimes_chrono.rs:49` — `.expect("Valid threshold")`
- [ ] `datetimes_chrono::verify_datetime_utc_before_valid` — `src/datetimes_chrono.rs:52` — `.expect("Valid datetime")`
- [ ] `datetimes_chrono::verify_datetime_utc_before_invalid` — `src/datetimes_chrono.rs:65` — `.expect("Valid threshold")`
- [ ] `datetimes_chrono::verify_datetime_utc_before_invalid` — `src/datetimes_chrono.rs:68` — `.expect("Valid datetime")`
- [ ] `datetimes_chrono::verify_naive_datetime_after_valid` — `src/datetimes_chrono.rs:81` — `.expect("Valid threshold")`
- [ ] `datetimes_chrono::verify_naive_datetime_after_valid` — `src/datetimes_chrono.rs:83` — `.expect("Valid datetime")`
- [ ] `datetimes_chrono::verify_naive_datetime_after_invalid` — `src/datetimes_chrono.rs:95` — `.expect("Valid threshold")`
- [ ] `datetimes_chrono::verify_naive_datetime_after_invalid` — `src/datetimes_chrono.rs:97` — `.expect("Valid datetime")`
- [ ] `datetimes_jiff::verify_timestamp_after_valid` — `src/datetimes_jiff.rs:17` — `.expect("Valid threshold")`
- [ ] `datetimes_jiff::verify_timestamp_after_valid` — `src/datetimes_jiff.rs:18` — `.expect("Valid timestamp")`
- [ ] `datetimes_jiff::verify_timestamp_after_invalid` — `src/datetimes_jiff.rs:28` — `.expect("Valid threshold")`
- [ ] `datetimes_jiff::verify_timestamp_after_invalid` — `src/datetimes_jiff.rs:29` — `.expect("Valid timestamp")`
- [ ] `datetimes_jiff::verify_timestamp_before_valid` — `src/datetimes_jiff.rs:39` — `.expect("Valid threshold")`
- [ ] `datetimes_jiff::verify_timestamp_before_valid` — `src/datetimes_jiff.rs:40` — `.expect("Valid timestamp")`
- [ ] `datetimes_jiff::verify_timestamp_before_invalid` — `src/datetimes_jiff.rs:50` — `.expect("Valid threshold")`
- [ ] `datetimes_jiff::verify_timestamp_before_invalid` — `src/datetimes_jiff.rs:51` — `.expect("Valid timestamp")`
- [ ] `uuids::verify_uuid_non_nil_valid` — `src/uuids.rs:17` — `.expect("Valid UUID")`
- [ ] `uuids::verify_uuid_v4_valid` — `src/uuids.rs:36` — `.expect("Valid v4 UUID")`
- [ ] `uuids::verify_uuid_v4_invalid` — `src/uuids.rs:47` — `.expect("Valid v1 UUID")`
- [ ] `wkb_types::verify_wkb_geometry_type_roundtrip` — `src/wkb_types.rs:36` — `.expect("supported geometry type")`
- [ ] `wkb_types::verify_wkb_bytes_known_point_metadata` — `src/wkb_types.rs:60` — `.expect("known point WKB")`
- [ ] `wkb_types::verify_wkb_bytes_known_point_metadata` — `src/wkb_types.rs:64` — `.expect("known point geometry")`

## `elicitation_derive`

### PANIC-SOURCE-EXPECT

- [ ] `derive_kani_compose::pick_base_variant` — `src/derive_kani_compose.rs:406` — `.expect("enum must have at least one variant")`
- [ ] `derive_to_code_literal::gen_transparent_body` — `src/derive_to_code_literal.rs:614` — `.expect("named field")`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:840` — `.expect("named field")`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:913` — `.expect("named field")`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1117` — `.expect("named field")`
- [ ] `enum_impl::parse_variant` — `src/enum_impl.rs:391` — `.expect("Named field must have ident")`
- [ ] `formal_method::expand` — `src/formal_method.rs:449` — `.expect("is_established_type guarantees an inner type")`
- [ ] `formal_method::expand` — `src/formal_method.rs:635` — `.expect("derived ident is valid")`
- [ ] `formal_method::expand` — `src/formal_method.rs:637` — `.expect("state_pat_s is valid tokens")`
- [ ] `formal_method::expand` — `src/formal_method.rs:646` — `.expect("kani_requires expr is valid Rust")`
- [ ] `formal_method::expand` — `src/formal_method.rs:718` — `.expect("valid ident")`
- [ ] `formal_method::expand` — `src/formal_method.rs:719` — `.expect("valid tokens")`
- [ ] `formal_method::expand` — `src/formal_method.rs:724` — `.expect("kani_requires expr")`
- [ ] `struct_impl::parse_field_info` — `src/struct_impl.rs:817` — `.expect("Named field has ident")`
- [ ] `trait_reflection::shadow_trait::bridge_method` — `src/trait_reflection/shadow_trait.rs:298` — `.expect("is_mut_ref_to_mapped guarantees a map entry")`
- [ ] `trait_reflection::shadow_trait::bridge_method` — `src/trait_reflection/shadow_trait.rs:310` — `.expect("is_ref_to_mapped guarantees a map entry")`

### PANIC-SOURCE-PANIC

- [ ] `trait_reflection::shadow_trait::inner_ref_type` — `src/trait_reflection/shadow_trait.rs:403` — `panic!("inner_ref_type called on non-reference type: {}" , ty . to_token_stream…)`

### PANIC-SOURCE-UNREACHABLE

- [ ] `derive_kani_compose::expand` — `src/derive_kani_compose.rs:502` — `unreachable!("union already handled above")`
- [ ] `enum_impl::expand_enum` — `src/enum_impl.rs:121` — `unreachable!("expand_enum called on non-enum")`
- [ ] `enum_impl::bisect_parse` — `src/enum_impl.rs:932` — `unreachable!()`
- [ ] `struct_impl::expand_struct` — `src/struct_impl.rs:45` — `unreachable!("expand_struct called on non-struct")`
- [ ] `struct_impl::expand_struct` — `src/struct_impl.rs:70` — `unreachable!("expand_struct called on non-struct")`
- [ ] `struct_impl::expand_struct` — `src/struct_impl.rs:76` — `unreachable!("Unnamed already dispatched")`
- [ ] `struct_impl::expand_struct` — `src/struct_impl.rs:77` — `unreachable!("Unit already dispatched")`
- [ ] `trait_reflection::vtable::vtable_tokens` — `src/trait_reflection/vtable.rs:150` — `unreachable!("is_mut_ref_to_mapped guarantees a reference type")`

## `elicitation_kani`

### PANIC-SOURCE-EXPECT

- [ ] `ratatui_types::verify_ratatui_style_empty_roundtrip` — `src/ratatui_types.rs:317` — `.expect("valid style")`
- [ ] `ratatui_types::verify_ratatui_style_all_modifiers` — `src/ratatui_types.rs:340` — `.expect("valid style")`
- [ ] `wkb_types::verify_wkb_geometry_type_roundtrip` — `src/wkb_types.rs:54` — `.expect("supported variant")`

### PANIC-SOURCE-PANIC

- [ ] `chars::verify_char_alphabetic_rejects` — `src/chars.rs:36` — `panic!("Wrong error type")`
- [ ] `chars::verify_char_numeric_rejects` — `src/chars.rs:66` — `panic!("Wrong error type")`
- [ ] `sqlx_types::verify_column_value_big_int_roundtrip` — `src/sqlx_types.rs:173` — `panic!("ColumnValue::BigInt did not match")`

### PANIC-SOURCE-UNREACHABLE

- [ ] `durations::verify_option_some` — `src/durations.rs:75` — `unreachable!("OptionSome::new(Some) should never fail")`
- [ ] `durations::verify_option_some_rejects_none` — `src/durations.rs:86` — `unreachable!("OptionSome::new(None) should never succeed")`

## `elicitation_rand`

### PANIC-SOURCE-EXPECT

- [ ] `distributions::UniformGenerator::new` — `src/distributions.rs:64` — `.expect("Invalid range for Uniform distribution")`

