# Foreign error candidates checklist

_Generated: 2026-07-06_

**Open items:** 6473

Derived from Phase 2 partition of error sites. Rows classified **other** (std / third-party before conversion) or **edge** (unresolved callee) form the pool for foreign-error typing. Resolution strategies are out of scope.

## `elicit_axum`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `handler::parse_handler_id` — `src/handler.rs:191` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `handler::add_extractor` — `src/handler.rs:320` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `handler::set_body` — `src/handler.rs:348` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `handler::describe` — `src/handler.rs:368` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `handler::emit` — `src/handler.rs:384` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `response::parse_response_id` — `src/response.rs:168` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `response::describe` — `src/response.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `response::emit` — `src/response.rs:394` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `router::parse_router_id` — `src/router.rs:246` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `router::add_route` — `src/router.rs:341` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `router::add_layer` — `src/router.rs:367` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `router::set_fallback` — `src/router.rs:388` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `router::set_db_slot` — `src/router.rs:413` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `router::set_custom_state` — `src/router.rs:441` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `router::describe` — `src/router.rs:464` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `router::emit` — `src/router.rs:480` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `serve::parse_serve_id` — `src/serve.rs:135` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `serve::with_graceful_shutdown` — `src/serve.rs:207` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `serve::describe` — `src/serve.rs:227` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `serve::emit_main_tool` — `src/serve.rs:246` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`

### ERROR-ORIGIN-OTHER

#### `elicitation`

- [ ] `handler::AxumHandlerPlugin::call_tool` — `src/handler.rs:436` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `response::AxumResponsePlugin::call_tool` — `src/response.rs:446` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `router::AxumRouterPlugin::invoke_tool` — `src/router.rs:525` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `router::AxumRouterPlugin::call_tool` — `src/router.rs:569` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `serve::AxumServePlugin::call_tool` — `src/serve.rs:298` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `serde_json`

- [ ] `handler::json_result` — `src/handler.rs:184` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `response::json_result` — `src/response.rs:161` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `router::json_result` — `src/router.rs:239` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `serve::json_result` — `src/serve.rs:128` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

## `elicit_bevy`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `anti_alias::Fxaa::serialize` — `src/anti_alias.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `anti_alias::Fxaa::serialize` — `src/anti_alias.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `anti_alias::Fxaa::serialize` — `src/anti_alias.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `anti_alias::Fxaa::serialize` — `src/anti_alias.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `anti_alias::Smaa::serialize` — `src/anti_alias.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `anti_alias::Smaa::serialize` — `src/anti_alias.rs:220` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `anti_alias::ContrastAdaptiveSharpening::serialize` — `src/anti_alias.rs:284` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `anti_alias::ContrastAdaptiveSharpening::serialize` — `src/anti_alias.rs:285` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `anti_alias::ContrastAdaptiveSharpening::serialize` — `src/anti_alias.rs:286` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `anti_alias::ContrastAdaptiveSharpening::serialize` — `src/anti_alias.rs:287` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `app::App::serialize` — `src/app.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `app::AppVisitor::deserialize::visit_map` — `src/app.rs:134` — `ERROR-SITE-QUESTION-MARK` — source `map.next_entry(…)`
- [ ] `app::AppExit::serialize` — `src/app.rs:198` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `app::AppExit::serialize` — `src/app.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `app::AppExit::serialize` — `src/app.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `app::AppExit::serialize` — `src/app.rs:205` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `app::AppExitVisitor::deserialize::visit_map` — `src/app.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `app::AppExitVisitor::deserialize::visit_map` — `src/app.rs:226` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `app::AppExitVisitor::deserialize::visit_map` — `src/app.rs:227` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `app::AppExitVisitor::deserialize::visit_map` — `src/app.rs:229` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `app::AppExitVisitor::deserialize::visit_map` — `src/app.rs:233` — `ERROR-SITE-QUESTION-MARK` — source `ty.ok_or_else(…)`
- [ ] `app_plugin::BevyAppCtx::lock_items` — `src/app_plugin.rs:81` — `ERROR-SITE-MAP-ERR` — source `self.items.lock(…)`
- [ ] `app_plugin::parse_id` — `src/app_plugin.rs:225` — `ERROR-SITE-MAP-ERR` — source `id.parse(…)`
- [ ] `app_plugin::parse_tokens` — `src/app_plugin.rs:250` — `ERROR-SITE-MAP-ERR` — source `src.parse(…).map(…)`
- [ ] `app_plugin::new_app` — `src/app_plugin.rs:478` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `app_plugin::add_default_plugins` — `src/app_plugin.rs:508` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `app_plugin::add_default_plugins` — `src/app_plugin.rs:509` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `app_plugin::add_plugin` — `src/app_plugin.rs:531` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `app_plugin::add_plugin` — `src/app_plugin.rs:532` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `app_plugin::add_schedule` — `src/app_plugin.rs:552` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `app_plugin::add_schedule` — `src/app_plugin.rs:553` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `app_plugin::set_runner` — `src/app_plugin.rs:578` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `app_plugin::set_runner` — `src/app_plugin.rs:579` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `app_plugin::describe` — `src/app_plugin.rs:598` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `app_plugin::describe` — `src/app_plugin.rs:599` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `app_plugin::emit` — `src/app_plugin.rs:614` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `app_plugin::emit` — `src/app_plugin.rs:615` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `asset::LoadState::serialize` — `src/asset.rs:28` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `asset::LoadState::serialize` — `src/asset.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::LoadState::serialize` — `src/asset.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::LoadState::serialize` — `src/asset.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::LoadState::serialize` — `src/asset.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::LoadState::serialize` — `src/asset.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::LoadStateVisitor::deserialize::visit_map` — `src/asset.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `asset::LoadStateVisitor::deserialize::visit_map` — `src/asset.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `asset::LoadStateVisitor::deserialize::visit_map` — `src/asset.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `asset::LoadStateVisitor::deserialize::visit_map` — `src/asset.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `variant.ok_or_else(…)`
- [ ] `asset::RecursiveDependencyLoadState::serialize` — `src/asset.rs:173` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `asset::RecursiveDependencyLoadState::serialize` — `src/asset.rs:176` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::RecursiveDependencyLoadState::serialize` — `src/asset.rs:179` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::RecursiveDependencyLoadState::serialize` — `src/asset.rs:182` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::RecursiveDependencyLoadState::serialize` — `src/asset.rs:185` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::RecursiveDependencyLoadState::serialize` — `src/asset.rs:186` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `asset::Vis::deserialize::visit_map` — `src/asset.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `asset::Vis::deserialize::visit_map` — `src/asset.rs:212` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `asset::Vis::deserialize::visit_map` — `src/asset.rs:214` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `asset::Vis::deserialize::visit_map` — `src/asset.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `variant.ok_or_else(…)`
- [ ] `audio::Volume::serialize` — `src/audio.rs:115` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `audio::Volume::serialize` — `src/audio.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::Volume::serialize` — `src/audio.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::Volume::serialize` — `src/audio.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::Volume::serialize` — `src/audio.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:145` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:148` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:154` — `ERROR-SITE-QUESTION-MARK` — source `variant.ok_or_else(…)`
- [ ] `audio::PlaybackSettings::serialize` — `src/audio.rs:269` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `audio::PlaybackSettings::serialize` — `src/audio.rs:270` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::PlaybackSettings::serialize` — `src/audio.rs:271` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::PlaybackSettings::serialize` — `src/audio.rs:272` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::PlaybackSettings::serialize` — `src/audio.rs:273` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::PlaybackSettings::serialize` — `src/audio.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:297` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:299` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:300` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:301` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:302` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:303` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:305` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::SpatialScale::serialize` — `src/audio.rs:437` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `audio::SpatialScale::serialize` — `src/audio.rs:438` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::SpatialScale::serialize` — `src/audio.rs:439` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::SpatialScale::serialize` — `src/audio.rs:440` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:458` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:460` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:461` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:462` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:464` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `bevy_accesskit_convert::tree_update_to_bevy_ui_node` — `src/bevy_accesskit_convert.rs:574` — `ERROR-SITE-QUESTION-MARK` — source `update.tree.as_ref(…)`
- [ ] `bevy_accesskit_convert::decode_node` — `src/bevy_accesskit_convert.rs:580` — `ERROR-SITE-QUESTION-MARK` — source `map.get(…)`
- [ ] `camera::OrthographicProjection::serialize` — `src/camera.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `camera::OrthographicProjection::serialize` — `src/camera.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::OrthographicProjection::serialize` — `src/camera.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::OrthographicProjection::serialize` — `src/camera.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::OrthographicProjection::serialize` — `src/camera.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:104` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::PerspectiveProjection::serialize` — `src/camera.rs:198` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `camera::PerspectiveProjection::serialize` — `src/camera.rs:199` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::PerspectiveProjection::serialize` — `src/camera.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::PerspectiveProjection::serialize` — `src/camera.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::PerspectiveProjection::serialize` — `src/camera.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:221` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:226` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:228` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:301` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:302` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:303` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:308` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:309` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:315` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::Projection::serialize` — `src/camera.rs:317` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:337` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:339` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:340` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:341` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:343` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::Camera::serialize` — `src/camera.rs:688` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `camera::Camera::serialize` — `src/camera.rs:689` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::Camera::serialize` — `src/camera.rs:690` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:706` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:708` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:709` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `camera::V::deserialize::visit_map` — `src/camera.rs:711` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `derive_plugin::parse_attr_tokens` — `src/derive_plugin.rs:214` — `ERROR-SITE-MAP-ERR` — source `src.parse(…)`
- [ ] `gis_vector_layer_plugin::tessellate_polygon` — `src/gis_vector_layer_plugin.rs:147` — `ERROR-SITE-MATCH-ERR` — source `polygon.constrained_triangulation(…)`
- [ ] `gizmos::GizmoLineStyle::serialize` — `src/gizmos.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `gizmos::GizmoLineStyle::serialize` — `src/gizmos.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `gizmos::GizmoLineJoint::serialize` — `src/gizmos.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `gizmos::GizmoLineJoint::serialize` — `src/gizmos.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `gizmos::GizmoLineConfig::serialize` — `src/gizmos.rs:236` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `gizmos::GizmoLineConfig::serialize` — `src/gizmos.rs:237` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `gizmos::GizmoLineConfig::serialize` — `src/gizmos.rs:238` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `gizmos::GizmoLineConfig::serialize` — `src/gizmos.rs:239` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `gizmos::GizmoLineConfig::serialize` — `src/gizmos.rs:240` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `gizmos::GizmoConfig::serialize` — `src/gizmos.rs:325` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `gizmos::GizmoConfig::serialize` — `src/gizmos.rs:326` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `gizmos::GizmoConfig::serialize` — `src/gizmos.rs:327` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `gizmos::GizmoConfig::serialize` — `src/gizmos.rs:328` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `light::AmbientLight::serialize` — `src/light.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `light::AmbientLight::serialize` — `src/light.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::AmbientLight::serialize` — `src/light.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::DirectionalLight::serialize` — `src/light.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `light::DirectionalLight::serialize` — `src/light.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::DirectionalLight::serialize` — `src/light.rs:226` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::DirectionalLight::serialize` — `src/light.rs:227` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::DirectionalLight::serialize` — `src/light.rs:228` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:249` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:251` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:252` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:254` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:257` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::PointLight::serialize` — `src/light.rs:361` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `light::PointLight::serialize` — `src/light.rs:362` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::PointLight::serialize` — `src/light.rs:363` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::PointLight::serialize` — `src/light.rs:364` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::PointLight::serialize` — `src/light.rs:365` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::PointLight::serialize` — `src/light.rs:366` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::PointLight::serialize` — `src/light.rs:367` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:386` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:388` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:389` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:390` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:392` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:395` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:517` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:518` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:519` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:520` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:521` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:522` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:523` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::SpotLight::serialize` — `src/light.rs:525` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:546` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:548` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:549` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:550` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:552` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:554` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:555` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:557` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::GlobalAmbientLight::serialize` — `src/light.rs:888` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `light::GlobalAmbientLight::serialize` — `src/light.rs:889` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::GlobalAmbientLight::serialize` — `src/light.rs:890` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:910` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:912` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:913` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:915` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::EnvironmentMapLight::serialize` — `src/light.rs:994` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `light::EnvironmentMapLight::serialize` — `src/light.rs:995` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::EnvironmentMapLight::serialize` — `src/light.rs:996` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::EnvironmentMapLight::serialize` — `src/light.rs:1000` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1024` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1026` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1027` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1028` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1030` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::GeneratedEnvironmentMapLight::serialize` — `src/light.rs:1120` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `light::GeneratedEnvironmentMapLight::serialize` — `src/light.rs:1121` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::GeneratedEnvironmentMapLight::serialize` — `src/light.rs:1122` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::GeneratedEnvironmentMapLight::serialize` — `src/light.rs:1126` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1150` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1152` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1153` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1154` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `light::V::deserialize::visit_map` — `src/light.rs:1156` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `math::dir::Dir2::serialize` — `src/math/dir.rs:14` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `math::dir::Dir2::serialize` — `src/math/dir.rs:15` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::dir::Dir2::serialize` — `src/math/dir.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::dir::Dir3::serialize` — `src/math/dir.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `math::dir::Dir3::serialize` — `src/math/dir.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::dir::Dir3::serialize` — `src/math/dir.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::dir::Dir3::serialize` — `src/math/dir.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::dir::Dir3A::serialize` — `src/math/dir.rs:187` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `math::dir::Dir3A::serialize` — `src/math/dir.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::dir::Dir3A::serialize` — `src/math/dir.rs:189` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::dir::Dir3A::serialize` — `src/math/dir.rs:190` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry2d::serialize` — `src/math/isometry.rs:14` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `math::isometry::Isometry2d::serialize` — `src/math/isometry.rs:15` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry2d::serialize` — `src/math/isometry.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry2d::serialize` — `src/math/isometry.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry2d::serialize` — `src/math/isometry.rs:18` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry3d::serialize` — `src/math/isometry.rs:115` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `math::isometry::Isometry3d::serialize` — `src/math/isometry.rs:116` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry3d::serialize` — `src/math/isometry.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry3d::serialize` — `src/math/isometry.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry3d::serialize` — `src/math/isometry.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry3d::serialize` — `src/math/isometry.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry3d::serialize` — `src/math/isometry.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::isometry::Isometry3d::serialize` — `src/math/isometry.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray2d::serialize` — `src/math/ray.rs:14` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `math::ray::Ray2d::serialize` — `src/math/ray.rs:15` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray2d::serialize` — `src/math/ray.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray2d::serialize` — `src/math/ray.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray2d::serialize` — `src/math/ray.rs:18` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray3d::serialize` — `src/math/ray.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `math::ray::Ray3d::serialize` — `src/math/ray.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray3d::serialize` — `src/math/ray.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray3d::serialize` — `src/math/ray.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray3d::serialize` — `src/math/ray.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray3d::serialize` — `src/math/ray.rs:124` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `math::ray::Ray3d::serialize` — `src/math/ray.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `m.serialize_entry(…)`
- [ ] `mesh::Indices::serialize` — `src/mesh.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `mesh::Indices::serialize` — `src/mesh.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `mesh::Indices::serialize` — `src/mesh.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `mesh::Indices::serialize` — `src/mesh.rs:134` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `mesh::V::deserialize::visit_map` — `src/mesh.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `mesh::V::deserialize::visit_map` — `src/mesh.rs:152` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `mesh::V::deserialize::visit_map` — `src/mesh.rs:154` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `mesh::V::deserialize::visit_map` — `src/mesh.rs:158` — `ERROR-SITE-QUESTION-MARK` — source `ty.ok_or_else(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::AlphaMode::serialize` — `src/pbr.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::AlphaModeVisitor::deserialize::visit_map` — `src/pbr.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `pbr::AlphaModeVisitor::deserialize::visit_map` — `src/pbr.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::AlphaModeVisitor::deserialize::visit_map` — `src/pbr.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::AlphaModeVisitor::deserialize::visit_map` — `src/pbr.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::ParallaxMappingMethod::serialize` — `src/pbr.rs:426` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `pbr::ParallaxMappingMethod::serialize` — `src/pbr.rs:429` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::ParallaxMappingMethod::serialize` — `src/pbr.rs:432` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::ParallaxMappingMethod::serialize` — `src/pbr.rs:433` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:455` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:457` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:458` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:460` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:464` — `ERROR-SITE-QUESTION-MARK` — source `variant.ok_or_else(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:639` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:640` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:641` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:642` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:643` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:644` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:645` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:646` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:647` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::StandardMaterial::serialize` — `src/pbr.rs:648` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:671` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:673` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:674` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:675` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:676` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:677` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:679` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:872` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:873` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:874` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:875` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:879` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:880` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:881` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:885` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:886` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:887` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:894` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:895` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:896` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloff::serialize` — `src/pbr.rs:897` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:925` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:927` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:928` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:929` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:930` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:931` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:932` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:934` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:938` — `ERROR-SITE-QUESTION-MARK` — source `variant.ok_or_else(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:941` — `ERROR-SITE-QUESTION-MARK` — source `start.ok_or_else(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:942` — `ERROR-SITE-QUESTION-MARK` — source `end.ok_or_else(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:945` — `ERROR-SITE-QUESTION-MARK` — source `density.ok_or_else(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:948` — `ERROR-SITE-QUESTION-MARK` — source `density.ok_or_else(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:951` — `ERROR-SITE-QUESTION-MARK` — source `extinction.ok_or_else(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:953` — `ERROR-SITE-QUESTION-MARK` — source `inscattering.ok_or_else(…)`
- [ ] `pbr::DistanceFog::serialize` — `src/pbr.rs:1455` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `pbr::DistanceFog::serialize` — `src/pbr.rs:1456` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::DistanceFog::serialize` — `src/pbr.rs:1457` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::DistanceFog::serialize` — `src/pbr.rs:1461` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::DistanceFog::serialize` — `src/pbr.rs:1462` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:1479` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:1482` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:1484` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:1486` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `picking::Pickable::serialize` — `src/picking.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `picking::Pickable::serialize` — `src/picking.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `picking::Pickable::serialize` — `src/picking.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `picking::V::deserialize::visit_map` — `src/picking.rs:116` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `picking::V::deserialize::visit_map` — `src/picking.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `picking::V::deserialize::visit_map` — `src/picking.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `picking::V::deserialize::visit_map` — `src/picking.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `plugin_group::PluginGroupBuilder::serialize` — `src/plugin_group.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `plugin_group::V::deserialize::visit_map` — `src/plugin_group.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `map.next_entry(…)`
- [ ] `plugin_group::DefaultPlugins::serialize` — `src/plugin_group.rs:135` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `plugin_group::V::deserialize::visit_map` — `src/plugin_group.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `map.next_entry(…)`
- [ ] `post_process::BloomPrefilter::serialize` — `src/post_process.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `post_process::BloomPrefilter::serialize` — `src/post_process.rs:103` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::BloomPrefilter::serialize` — `src/post_process.rs:104` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:172` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:173` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:174` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:175` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:179` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:180` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:181` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:182` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Bloom::serialize` — `src/post_process.rs:184` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::DepthOfField::serialize` — `src/post_process.rs:371` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `post_process::DepthOfField::serialize` — `src/post_process.rs:372` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::DepthOfField::serialize` — `src/post_process.rs:373` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::DepthOfField::serialize` — `src/post_process.rs:374` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::DepthOfField::serialize` — `src/post_process.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::DepthOfField::serialize` — `src/post_process.rs:376` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::DepthOfField::serialize` — `src/post_process.rs:380` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::MotionBlur::serialize` — `src/post_process.rs:476` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `post_process::MotionBlur::serialize` — `src/post_process.rs:477` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::MotionBlur::serialize` — `src/post_process.rs:478` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::AutoExposure::serialize` — `src/post_process.rs:545` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `post_process::AutoExposure::serialize` — `src/post_process.rs:546` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::AutoExposure::serialize` — `src/post_process.rs:547` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::AutoExposure::serialize` — `src/post_process.rs:548` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::AutoExposure::serialize` — `src/post_process.rs:549` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::AutoExposure::serialize` — `src/post_process.rs:550` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::AutoExposure::serialize` — `src/post_process.rs:551` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::AutoExposure::serialize` — `src/post_process.rs:552` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::ChromaticAberration::serialize` — `src/post_process.rs:643` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `post_process::ChromaticAberration::serialize` — `src/post_process.rs:644` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::ChromaticAberration::serialize` — `src/post_process.rs:645` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Vignette::serialize` — `src/post_process.rs:707` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `post_process::Vignette::serialize` — `src/post_process.rs:708` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Vignette::serialize` — `src/post_process.rs:709` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Vignette::serialize` — `src/post_process.rs:710` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Vignette::serialize` — `src/post_process.rs:711` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Vignette::serialize` — `src/post_process.rs:712` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Vignette::serialize` — `src/post_process.rs:713` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::Vignette::serialize` — `src/post_process.rs:714` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::LensDistortion::serialize` — `src/post_process.rs:815` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `post_process::LensDistortion::serialize` — `src/post_process.rs:816` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::LensDistortion::serialize` — `src/post_process.rs:817` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::LensDistortion::serialize` — `src/post_process.rs:818` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::LensDistortion::serialize` — `src/post_process.rs:819` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::LensDistortion::serialize` — `src/post_process.rs:820` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::LensDistortion::serialize` — `src/post_process.rs:821` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `post_process::LensDistortion::serialize` — `src/post_process.rs:822` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `render_atmosphere_workflow_plugin::BevyRenderAtmosphereWorkflowCtx::lock_items` — `src/render_atmosphere_workflow_plugin.rs:38` — `ERROR-SITE-MAP-ERR` — source `self.items.lock(…)`
- [ ] `render_atmosphere_workflow_plugin::parse_id` — `src/render_atmosphere_workflow_plugin.rs:186` — `ERROR-SITE-MAP-ERR` — source `id.parse(…)`
- [ ] `render_atmosphere_workflow_plugin::new_atmosphere` — `src/render_atmosphere_workflow_plugin.rs:277` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::set_scattering_media_var` — `src/render_atmosphere_workflow_plugin.rs:295` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::set_atmosphere` — `src/render_atmosphere_workflow_plugin.rs:317` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::set_medium_label` — `src/render_atmosphere_workflow_plugin.rs:339` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::set_resolutions` — `src/render_atmosphere_workflow_plugin.rs:361` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::set_density_multiplier` — `src/render_atmosphere_workflow_plugin.rs:384` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::add_term` — `src/render_atmosphere_workflow_plugin.rs:406` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::replace_term_tool` — `src/render_atmosphere_workflow_plugin.rs:428` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::remove_term_tool` — `src/render_atmosphere_workflow_plugin.rs:447` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::clear_terms` — `src/render_atmosphere_workflow_plugin.rs:466` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::describe` — `src/render_atmosphere_workflow_plugin.rs:488` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_atmosphere_workflow_plugin::emit_code_tool` — `src/render_atmosphere_workflow_plugin.rs:506` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::BevyRenderMeshWorkflowCtx::lock_items` — `src/render_mesh_workflow_plugin.rs:72` — `ERROR-SITE-MAP-ERR` — source `self.items.lock(…)`
- [ ] `render_mesh_workflow_plugin::parse_id` — `src/render_mesh_workflow_plugin.rs:170` — `ERROR-SITE-MAP-ERR` — source `id.parse(…)`
- [ ] `render_mesh_workflow_plugin::emit_mesh_spawn_tuple` — `src/render_mesh_workflow_plugin.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `mesh.mesh_expr.as_ref(…).ok_or_else(…)`
- [ ] `render_mesh_workflow_plugin::new_mesh_3d` — `src/render_mesh_workflow_plugin.rs:290` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::new_mesh_2d` — `src/render_mesh_workflow_plugin.rs:318` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::set_mesh` — `src/render_mesh_workflow_plugin.rs:347` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::set_mesh` — `src/render_mesh_workflow_plugin.rs:348` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_mesh_workflow_plugin::set_material` — `src/render_mesh_workflow_plugin.rs:368` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::set_material` — `src/render_mesh_workflow_plugin.rs:369` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_mesh_workflow_plugin::set_wireframe_material` — `src/render_mesh_workflow_plugin.rs:389` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::set_wireframe_material` — `src/render_mesh_workflow_plugin.rs:390` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_mesh_workflow_plugin::set_transform` — `src/render_mesh_workflow_plugin.rs:410` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::set_transform` — `src/render_mesh_workflow_plugin.rs:411` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_mesh_workflow_plugin::describe` — `src/render_mesh_workflow_plugin.rs:430` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::describe` — `src/render_mesh_workflow_plugin.rs:431` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `render_mesh_workflow_plugin::emit_spawn_code_tool` — `src/render_mesh_workflow_plugin.rs:450` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_mesh_workflow_plugin::emit_spawn_code_tool` — `src/render_mesh_workflow_plugin.rs:451` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `render_plugin::validate_render_target` — `src/render_plugin.rs:2381` — `ERROR-SITE-QUESTION-MARK` — source `params.fields.target_expr.as_deref(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::BevyRenderWorkflowCtx::lock_items` — `src/render_workflow_plugin.rs:86` — `ERROR-SITE-MAP-ERR` — source `self.items.lock(…)`
- [ ] `render_workflow_plugin::parse_id` — `src/render_workflow_plugin.rs:202` — `ERROR-SITE-MAP-ERR` — source `id.parse(…)`
- [ ] `render_workflow_plugin::new_camera_3d` — `src/render_workflow_plugin.rs:346` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::new_camera_2d` — `src/render_workflow_plugin.rs:376` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::set_transform` — `src/render_workflow_plugin.rs:407` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::set_transform` — `src/render_workflow_plugin.rs:408` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::set_hdr` — `src/render_workflow_plugin.rs:427` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::set_hdr` — `src/render_workflow_plugin.rs:428` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::set_render_target` — `src/render_workflow_plugin.rs:448` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::set_render_target` — `src/render_workflow_plugin.rs:449` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::set_tonemapping` — `src/render_workflow_plugin.rs:469` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::set_tonemapping` — `src/render_workflow_plugin.rs:470` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::set_perspective_projection` — `src/render_workflow_plugin.rs:490` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::set_perspective_projection` — `src/render_workflow_plugin.rs:491` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::set_orthographic_projection` — `src/render_workflow_plugin.rs:519` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::set_orthographic_projection` — `src/render_workflow_plugin.rs:520` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::describe` — `src/render_workflow_plugin.rs:544` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::describe` — `src/render_workflow_plugin.rs:545` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::emit_spawn_code_tool` — `src/render_workflow_plugin.rs:564` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `render_workflow_plugin::emit_spawn_code_tool` — `src/render_workflow_plugin.rs:565` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `scene::WorldInstanceReady::serialize` — `src/scene.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `scene::WorldInstanceReady::serialize` — `src/scene.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `scene::WorldInstanceReady::serialize` — `src/scene.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `scene_plugin::BevySceneCtx::lock_items` — `src/scene_plugin.rs:68` — `ERROR-SITE-MAP-ERR` — source `self.items.lock(…)`
- [ ] `scene_plugin::parse_id` — `src/scene_plugin.rs:146` — `ERROR-SITE-MAP-ERR` — source `id.parse(…)`
- [ ] `scene_plugin::new_scene` — `src/scene_plugin.rs:289` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `scene_plugin::add_entity` — `src/scene_plugin.rs:308` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `scene_plugin::add_entity` — `src/scene_plugin.rs:309` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `scene_plugin::add_resource` — `src/scene_plugin.rs:332` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `scene_plugin::add_resource` — `src/scene_plugin.rs:333` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `scene_plugin::emit_ron` — `src/scene_plugin.rs:352` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `scene_plugin::emit_ron` — `src/scene_plugin.rs:353` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `scene_plugin::emit_spawn_code_tool` — `src/scene_plugin.rs:372` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_items(…)`
- [ ] `scene_plugin::emit_spawn_code_tool` — `src/scene_plugin.rs:373` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `sprite::Anchor::serialize` — `src/sprite.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `sprite::Anchor::serialize` — `src/sprite.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::Anchor::serialize` — `src/sprite.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `x.ok_or_else(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `y.ok_or_else(…)`
- [ ] `sprite::Sprite::serialize` — `src/sprite.rs:174` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `sprite::Sprite::serialize` — `src/sprite.rs:175` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::Sprite::serialize` — `src/sprite.rs:176` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::Sprite::serialize` — `src/sprite.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::Sprite::serialize` — `src/sprite.rs:179` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::Sprite::serialize` — `src/sprite.rs:180` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:205` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:207` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::SpriteScalingMode::serialize` — `src/sprite.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `sprite::SpriteScalingMode::serialize` — `src/sprite.rs:325` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:347` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:349` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:351` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `variant.ok_or_else(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:452` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:453` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:457` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:458` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:459` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:467` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:468` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:469` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:470` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:471` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:475` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `sprite::SpriteImageMode::serialize` — `src/sprite.rs:476` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:498` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:500` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:501` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:502` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:503` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:504` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:506` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:510` — `ERROR-SITE-QUESTION-MARK` — source `variant.ok_or_else(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:514` — `ERROR-SITE-QUESTION-MARK` — source `mode.ok_or_else(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:520` — `ERROR-SITE-QUESTION-MARK` — source `tile_x.ok_or_else(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:521` — `ERROR-SITE-QUESTION-MARK` — source `tile_y.ok_or_else(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:522` — `ERROR-SITE-QUESTION-MARK` — source `stretch_value.ok_or_else(…)`
- [ ] `sprite::SliceScaleMode::serialize` — `src/sprite.rs:629` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `sprite::SliceScaleMode::serialize` — `src/sprite.rs:630` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::SliceScaleMode::serialize` — `src/sprite.rs:631` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::BorderRect::serialize` — `src/sprite.rs:720` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `sprite::BorderRect::serialize` — `src/sprite.rs:721` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::BorderRect::serialize` — `src/sprite.rs:722` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::BorderRect::serialize` — `src/sprite.rs:723` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::BorderRect::serialize` — `src/sprite.rs:724` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:746` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:748` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:749` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:750` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:751` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:753` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::TextureSlicer::serialize` — `src/sprite.rs:831` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `sprite::TextureSlicer::serialize` — `src/sprite.rs:832` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::TextureSlicer::serialize` — `src/sprite.rs:833` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::TextureSlicer::serialize` — `src/sprite.rs:837` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::TextureSlicer::serialize` — `src/sprite.rs:841` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:860` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:862` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:863` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:864` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:865` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:867` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::Text2dShadow::serialize` — `src/sprite.rs:990` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `sprite::Text2dShadow::serialize` — `src/sprite.rs:991` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::Text2dShadow::serialize` — `src/sprite.rs:992` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::Text2dShadow::serialize` — `src/sprite.rs:993` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:1011` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:1013` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:1014` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:1015` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:1017` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `text::TextFont::serialize` — `src/text.rs:334` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `text::TextFont::serialize` — `src/text.rs:343` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `text::TextFont::serialize` — `src/text.rs:344` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `text::V::deserialize::visit_map` — `src/text.rs:364` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `text::V::deserialize::visit_map` — `src/text.rs:366` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `text::V::deserialize::visit_map` — `src/text.rs:367` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `text::V::deserialize::visit_map` — `src/text.rs:369` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `text::TextLayout::serialize` — `src/text.rs:518` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `text::TextLayout::serialize` — `src/text.rs:533` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `text::TextLayout::serialize` — `src/text.rs:534` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `text::V::deserialize::visit_map` — `src/text.rs:554` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `text::V::deserialize::visit_map` — `src/text.rs:556` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `text::V::deserialize::visit_map` — `src/text.rs:557` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `text::V::deserialize::visit_map` — `src/text.rs:559` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `time::Timer::serialize` — `src/time.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `time::Timer::serialize` — `src/time.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `time::Timer::serialize` — `src/time.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `time::Timer::serialize` — `src/time.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `time::V::deserialize::visit_map` — `src/time.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `time::V::deserialize::visit_map` — `src/time.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `time::V::deserialize::visit_map` — `src/time.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `time::V::deserialize::visit_map` — `src/time.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `time::Stopwatch::serialize` — `src/time.rs:187` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `time::Stopwatch::serialize` — `src/time.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `time::Stopwatch::serialize` — `src/time.rs:189` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `time::V::deserialize::visit_map` — `src/time.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `_map.next_key(…)`
- [ ] `time::V::deserialize::visit_map` — `src/time.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `_map.next_value(…)`
- [ ] `transform::GlobalTransform::serialize` — `src/transform.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_seq(…)`
- [ ] `transform::GlobalTransform::serialize` — `src/transform.rs:309` — `ERROR-SITE-QUESTION-MARK` — source `seq.serialize_element(…)`
- [ ] `ui::Overflow::serialize` — `src/ui.rs:1325` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `ui::Overflow::serialize` — `src/ui.rs:1326` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `ui::Overflow::serialize` — `src/ui.rs:1327` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:1347` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:1349` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:1350` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:1352` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::RepeatedGridTrack::get_count` — `src/ui.rs:2192` — `ERROR-SITE-QUESTION-MARK` — source `val.get(…)`
- [ ] `ui::ScrollPosition::serialize` — `src/ui.rs:2279` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `ui::ScrollPosition::serialize` — `src/ui.rs:2280` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `ui::ScrollPosition::serialize` — `src/ui.rs:2281` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:2298` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:2300` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:2301` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:2303` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::IgnoreScroll::serialize` — `src/ui.rs:2367` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `ui::IgnoreScroll::serialize` — `src/ui.rs:2368` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `ui::IgnoreScroll::serialize` — `src/ui.rs:2369` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:2386` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:2388` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:2389` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:2391` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::TextShadow::serialize` — `src/ui.rs:3535` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `ui::TextShadow::serialize` — `src/ui.rs:3536` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `ui::TextShadow::serialize` — `src/ui.rs:3537` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `ui::TextShadow::serialize` — `src/ui.rs:3538` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:3556` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:3558` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:3559` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:3560` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `ui::V::deserialize::visit_map` — `src/ui.rs:3562` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::WindowResolution::serialize` — `src/window.rs:315` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `window::WindowResolution::serialize` — `src/window.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::WindowResolution::serialize` — `src/window.rs:317` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:336` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:338` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:339` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:341` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::Window::serialize` — `src/window.rs:434` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `window::Window::serialize` — `src/window.rs:435` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::Window::serialize` — `src/window.rs:436` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::Window::serialize` — `src/window.rs:437` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::Window::serialize` — `src/window.rs:438` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:456` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:458` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:459` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:460` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:461` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:463` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::WindowResizeConstraints::serialize` — `src/window.rs:613` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_struct(…)`
- [ ] `window::WindowResizeConstraints::serialize` — `src/window.rs:614` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `window::WindowResizeConstraints::serialize` — `src/window.rs:615` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `window::WindowResizeConstraints::serialize` — `src/window.rs:616` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `window::WindowResizeConstraints::serialize` — `src/window.rs:617` — `ERROR-SITE-QUESTION-MARK` — source `st.serialize_field(…)`
- [ ] `window::VideoMode::serialize` — `src/window.rs:1285` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `window::VideoMode::serialize` — `src/window.rs:1286` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::VideoMode::serialize` — `src/window.rs:1287` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::VideoMode::serialize` — `src/window.rs:1288` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:1306` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:1308` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:1309` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:1311` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `window::V::deserialize::visit_map` — `src/window.rs:1314` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`

#### `opaque`

- [ ] `gizmos::GizmoLineStyle::deserialize` — `src/gizmos.rs:54` — `ERROR-SITE-OK-OR` — source `….as_f64(…)`
- [ ] `gizmos::GizmoLineStyle::deserialize` — `src/gizmos.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `….as_f64(…).ok_or_else(…)`
- [ ] `gizmos::GizmoLineStyle::deserialize` — `src/gizmos.rs:58` — `ERROR-SITE-OK-OR` — source `….as_f64(…)`
- [ ] `gizmos::GizmoLineStyle::deserialize` — `src/gizmos.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `….as_f64(…).ok_or_else(…)`
- [ ] `gizmos::GizmoLineJoint::deserialize` — `src/gizmos.rs:160` — `ERROR-SITE-OK-OR` — source `….as_u64(…)`
- [ ] `gizmos::GizmoLineJoint::deserialize` — `src/gizmos.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `….as_u64(…).ok_or_else(…)`

#### `unknown-return`

- [ ] `animation::RepeatAnimation::deserialize` — `src/animation.rs:106` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `anti_alias::Sensitivity::deserialize` — `src/anti_alias.rs:39` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::unknown_variant(…)`
- [ ] `anti_alias::SmaaPreset::deserialize` — `src/anti_alias.rs:176` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::unknown_variant(…)`
- [ ] `app::AppExitVisitor::deserialize::visit_map` — `src/app.rs:241` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `app_plugin::validate_schedule_params` — `src/app_plugin.rs:266` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `app_plugin::validate_state_machine_params` — `src/app_plugin.rs:281` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `app_plugin::validate_state_machine_params` — `src/app_plugin.rs:292` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `app_plugin::validate_state_machine_params` — `src/app_plugin.rs:301` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `asset::LoadStateVisitor::deserialize::visit_map` — `src/asset.rs:76` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `asset::Vis::deserialize::visit_map` — `src/asset.rs:224` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `audio::PlaybackMode::deserialize` — `src/audio.rs:36` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `audio::V::deserialize::visit_map` — `src/audio.rs:160` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `camera::Visibility::deserialize` — `src/camera.rs:487` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::unknown_variant(…)`
- [ ] `derive_plugin::validate_reflect_params` — `src/derive_plugin.rs:283` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `ecs_plugin::validate_add_systems` — `src/ecs_plugin.rs:664` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `ecs_plugin::validate_chain` — `src/ecs_plugin.rs:774` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `gis_render_backend::factories_layer::validate_layer_spec` — `src/gis_render_backend/factories_layer.rs:70` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::validate_layer_spec` — `src/gis_render_backend/factories_layer.rs:73` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::validate_layer_spec` — `src/gis_render_backend/factories_layer.rs:76` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_view` — `src/gis_render_backend/factories_layer.rs:124` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_view` — `src/gis_render_backend/factories_layer.rs:127` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_view` — `src/gis_render_backend/factories_layer.rs:130` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_view` — `src/gis_render_backend/factories_layer.rs:133` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_view` — `src/gis_render_backend/factories_layer.rs:136` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_view` — `src/gis_render_backend/factories_layer.rs:139` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_view` — `src/gis_render_backend/factories_layer.rs:142` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_vector_layer_from_feature_records` — `src/gis_render_backend/factories_layer.rs:263` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_tile_layer` — `src/gis_render_backend/factories_layer.rs:362` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_model_layer` — `src/gis_render_backend/factories_layer.rs:507` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_model_layer` — `src/gis_render_backend/factories_layer.rs:510` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_model_layer` — `src/gis_render_backend/factories_layer.rs:515` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_layer_group` — `src/gis_render_backend/factories_layer.rs:572` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_layer_group` — `src/gis_render_backend/factories_layer.rs:575` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_layer_group` — `src/gis_render_backend/factories_layer.rs:578` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene` — `src/gis_render_backend/factories_layer.rs:614` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_environment_replace` — `src/gis_render_backend/factories_layer.rs:761` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_environment_clear` — `src/gis_render_backend/factories_layer.rs:795` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_view_replace` — `src/gis_render_backend/factories_layer.rs:830` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_auxiliary_view_insert` — `src/gis_render_backend/factories_layer.rs:863` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_auxiliary_view_replace` — `src/gis_render_backend/factories_layer.rs:897` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_auxiliary_view_replace` — `src/gis_render_backend/factories_layer.rs:900` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_auxiliary_view_remove` — `src/gis_render_backend/factories_layer.rs:936` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_auxiliary_view_remove` — `src/gis_render_backend/factories_layer.rs:939` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_insert` — `src/gis_render_backend/factories_layer.rs:978` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_replace` — `src/gis_render_backend/factories_layer.rs:1016` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_replace` — `src/gis_render_backend/factories_layer.rs:1019` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_remove` — `src/gis_render_backend/factories_layer.rs:1057` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_remove` — `src/gis_render_backend/factories_layer.rs:1060` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_move_before` — `src/gis_render_backend/factories_layer.rs:1098` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_move_before` — `src/gis_render_backend/factories_layer.rs:1101` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_visibility_update` — `src/gis_render_backend/factories_layer.rs:1142` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_visibility_update` — `src/gis_render_backend/factories_layer.rs:1145` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_opacity_update` — `src/gis_render_backend/factories_layer.rs:1185` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_opacity_update` — `src/gis_render_backend/factories_layer.rs:1188` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_opacity_update` — `src/gis_render_backend/factories_layer.rs:1191` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_draw_order_update` — `src/gis_render_backend/factories_layer.rs:1231` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_draw_order_update` — `src/gis_render_backend/factories_layer.rs:1234` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_view_participation_update` — `src/gis_render_backend/factories_layer.rs:1276` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_layer::BevyGisBackend::build_render_scene_layer_view_participation_update` — `src/gis_render_backend/factories_layer.rs:1279` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_clear_policy` — `src/gis_render_backend/factories_leaf.rs:188` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_viewport` — `src/gis_render_backend/factories_leaf.rs:209` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_auto_exposure` — `src/gis_render_backend/factories_leaf.rs:298` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_auto_exposure` — `src/gis_render_backend/factories_leaf.rs:305` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_world_space` — `src/gis_render_backend/factories_leaf.rs:439` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_world_space` — `src/gis_render_backend/factories_leaf.rs:444` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_skybox` — `src/gis_render_backend/factories_leaf.rs:496` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_atmosphere` — `src/gis_render_backend/factories_leaf.rs:545` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_atmosphere` — `src/gis_render_backend/factories_leaf.rs:552` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_fog` — `src/gis_render_backend/factories_leaf.rs:575` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_fog_volume` — `src/gis_render_backend/factories_leaf.rs:643` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_cascade_shadows` — `src/gis_render_backend/factories_leaf.rs:663` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gis_render_backend::factories_leaf::BevyGisBackend::build_render_cascade_shadows` — `src/gis_render_backend/factories_leaf.rs:677` — `ERROR-SITE-RETURN-ERR` — source `invalid(…)`
- [ ] `gizmos::GizmoLineStyle::deserialize` — `src/gizmos.rs:50` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `gizmos::GizmoLineStyle::deserialize` — `src/gizmos.rs:67` — `ERROR-SITE-RETURN-ERR` — source `D::Error::custom(…)`
- [ ] `gizmos::GizmoLineJoint::deserialize` — `src/gizmos.rs:153` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `gizmos::GizmoLineJoint::deserialize` — `src/gizmos.rs:166` — `ERROR-SITE-RETURN-ERR` — source `D::Error::custom(…)`
- [ ] `light::ShadowFilteringMethod::deserialize` — `src/light.rs:43` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `mesh::PrimitiveTopology::deserialize` — `src/mesh.rs:40` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `mesh::V::deserialize::visit_map` — `src/mesh.rs:163` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `pbr::AlphaModeVisitor::deserialize::visit_map` — `src/pbr.rs:95` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `pbr::AlphaModeVisitor::deserialize::visit_map` — `src/pbr.rs:108` — `ERROR-SITE-RETURN-ERR` — source `de::Error::missing_field(…)`
- [ ] `pbr::Tonemapping::deserialize` — `src/pbr.rs:256` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `pbr::UvChannel::deserialize` — `src/pbr.rs:361` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `pbr::V::deserialize::visit_map` — `src/pbr.rs:471` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `pbr::OpaqueRendererMethod::deserialize` — `src/pbr.rs:570` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `pbr::FogFalloffVisitor::deserialize::visit_map` — `src/pbr.rs:957` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `picking::PickingInteraction::deserialize` — `src/picking.rs:206` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `post_process::BloomCompositeMode::deserialize` — `src/post_process.rs:42` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `post_process::DepthOfFieldMode::deserialize` — `src/post_process.rs:319` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `render_atmosphere_workflow_plugin::replace_term` — `src/render_atmosphere_workflow_plugin.rs:232` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `render_atmosphere_workflow_plugin::remove_term` — `src/render_atmosphere_workflow_plugin.rs:251` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `render_plugin::validate_render_target` — `src/render_plugin.rs:2373` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_order_independent_transparency_settings` — `src/render_plugin.rs:2398` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_order_independent_transparency_settings` — `src/render_plugin.rs:2404` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_order_independent_transparency_settings` — `src/render_plugin.rs:2409` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_exposure` — `src/render_plugin.rs:2489` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_main_pass_resolution_override` — `src/render_plugin.rs:2515` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_sub_camera_view` — `src/render_plugin.rs:2524` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_sub_camera_view` — `src/render_plugin.rs:2527` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_sub_camera_view` — `src/render_plugin.rs:2530` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_visibility_range` — `src/render_plugin.rs:2555` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_visibility_range` — `src/render_plugin.rs:2558` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_visibility_range` — `src/render_plugin.rs:2562` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_visibility_range` — `src/render_plugin.rs:2567` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_visibility_range` — `src/render_plugin.rs:2572` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_parallax_mapping_method` — `src/render_plugin.rs:3560` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_alpha_mode_2d` — `src/render_plugin.rs:3573` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_volumetric_fog` — `src/render_plugin.rs:3674` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cluster_config` — `src/render_plugin.rs:3755` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cluster_config` — `src/render_plugin.rs:3768` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_screen_space_reflections` — `src/render_plugin.rs:3784` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_screen_space_reflections` — `src/render_plugin.rs:3792` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_shadow_map_usize_size` — `src/render_plugin.rs:3883` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_shadow_map_usize_size` — `src/render_plugin.rs:3888` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_shadow_map_u32_size` — `src/render_plugin.rs:3895` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_shadow_map_u32_size` — `src/render_plugin.rs:3898` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_optional_non_negative_f32` — `src/render_plugin.rs:3907` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_optional_finite_f32` — `src/render_plugin.rs:3918` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_viewport` — `src/render_plugin.rs:3947` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_bloom_settings` — `src/render_plugin.rs:3968` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_ssao_quality` — `src/render_plugin.rs:3997` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_ssao_quality` — `src/render_plugin.rs:4002` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_ssao` — `src/render_plugin.rs:4017` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config` — `src/render_plugin.rs:4034` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config` — `src/render_plugin.rs:4041` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config` — `src/render_plugin.rs:4049` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config` — `src/render_plugin.rs:4056` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config_builder` — `src/render_plugin.rs:4075` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config_builder` — `src/render_plugin.rs:4082` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config_builder` — `src/render_plugin.rs:4090` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config_builder` — `src/render_plugin.rs:4101` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config_builder` — `src/render_plugin.rs:4110` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_cascade_shadow_config_builder` — `src/render_plugin.rs:4118` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_atmosphere` — `src/render_plugin.rs:4129` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_atmosphere` — `src/render_plugin.rs:4132` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_atmosphere` — `src/render_plugin.rs:4137` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_plugin::validate_fullscreen_material` — `src/render_plugin.rs:4145` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `render_workflow_plugin::ensure_camera_kind` — `src/render_workflow_plugin.rs:254` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `scene_plugin::validate_add_entity_params` — `src/scene_plugin.rs:173` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:363` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `sprite::V::deserialize::visit_map` — `src/sprite.rs:526` — `ERROR-SITE-RETURN-ERR` — source `de::Error::unknown_variant(…)`
- [ ] `sprite::SliceScaleMode::deserialize` — `src/sprite.rs:646` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `sprite::SliceScaleMode::deserialize` — `src/sprite.rs:662` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `text::LineBreak::deserialize` — `src/text.rs:188` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `text::FontSmoothing::deserialize` — `src/text.rs:272` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `time::TimerMode::deserialize` — `src/time.rs:24` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `transform::GlobalTransform::deserialize` — `src/transform.rs:318` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::custom(…)`
- [ ] `ui::Display::deserialize` — `src/ui.rs:370` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::PositionType::deserialize` — `src/ui.rs:459` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::FlexDirection::deserialize` — `src/ui.rs:539` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::FlexWrap::deserialize` — `src/ui.rs:624` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::JustifyContent::deserialize` — `src/ui.rs:709` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::AlignItems::deserialize` — `src/ui.rs:810` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::AlignContent::deserialize` — `src/ui.rs:915` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::AlignSelf::deserialize` — `src/ui.rs:1010` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::JustifyItems::deserialize` — `src/ui.rs:1099` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::JustifySelf::deserialize` — `src/ui.rs:1177` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `ui::OverflowAxis::deserialize` — `src/ui.rs:1253` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`

### ERROR-ORIGIN-OTHER

#### `Fields`

- [ ] `math::isometry::Isometry2d::deserialize` — `src/math/isometry.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `Fields::deserialize(…)`
- [ ] `math::isometry::Isometry3d::deserialize` — `src/math/isometry.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `Fields::deserialize(…)`
- [ ] `math::ray::Ray2d::deserialize` — `src/math/ray.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `Fields::deserialize(…)`
- [ ] `math::ray::Ray3d::deserialize` — `src/math/ray.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `Fields::deserialize(…)`

#### `Option`

- [ ] `render_plugin::deserialize_optional_cascade_bounds` — `src/render_plugin.rs:2332` — `ERROR-SITE-QUESTION-MARK` — source `Option::deserialize(…)`

#### `String`

- [ ] `animation::RepeatAnimation::deserialize` — `src/animation.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `animation::AnimationTargetId::deserialize` — `src/animation.rs:187` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `anti_alias::Sensitivity::deserialize` — `src/anti_alias.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `anti_alias::SmaaPreset::deserialize` — `src/anti_alias.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `audio::PlaybackMode::deserialize` — `src/audio.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `camera::Visibility::deserialize` — `src/camera.rs:481` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `light::ShadowFilteringMethod::deserialize` — `src/light.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `mesh::PrimitiveTopology::deserialize` — `src/mesh.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `pbr::Tonemapping::deserialize` — `src/pbr.rs:242` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `pbr::UvChannel::deserialize` — `src/pbr.rs:357` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `pbr::OpaqueRendererMethod::deserialize` — `src/pbr.rs:564` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `picking::PickingInteraction::deserialize` — `src/picking.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `post_process::BloomCompositeMode::deserialize` — `src/post_process.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `post_process::DepthOfFieldMode::deserialize` — `src/post_process.rs:315` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `sprite::Text2d::deserialize` — `src/sprite.rs:945` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `text::LineBreak::deserialize` — `src/text.rs:181` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `text::FontSmoothing::deserialize` — `src/text.rs:267` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `text::TextSpan::deserialize` — `src/text.rs:652` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `time::TimerMode::deserialize` — `src/time.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::Display::deserialize` — `src/ui.rs:363` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::PositionType::deserialize` — `src/ui.rs:455` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::FlexDirection::deserialize` — `src/ui.rs:532` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::FlexWrap::deserialize` — `src/ui.rs:618` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::JustifyContent::deserialize` — `src/ui.rs:696` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::AlignItems::deserialize` — `src/ui.rs:799` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::AlignContent::deserialize` — `src/ui.rs:902` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::AlignSelf::deserialize` — `src/ui.rs:999` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::JustifyItems::deserialize` — `src/ui.rs:1090` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::JustifySelf::deserialize` — `src/ui.rs:1168` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `ui::OverflowAxis::deserialize` — `src/ui.rs:1246` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `window::PrimaryWindow::deserialize` — `src/window.rs:582` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`

#### `XY`

- [ ] `math::dir::Dir2::deserialize` — `src/math/dir.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `XY::deserialize(…)`

#### `Xyz`

- [ ] `math::dir::Dir3::deserialize` — `src/math/dir.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `Xyz::deserialize(…)`
- [ ] `math::dir::Dir3A::deserialize` — `src/math/dir.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `Xyz::deserialize(…)`

#### `bevy`

- [ ] `math::dir::Dir2::deserialize` — `src/math/dir.rs:28` — `ERROR-SITE-MAP-ERR` — source `bevy::math::Dir2::new(…)`
- [ ] `math::dir::Dir3::deserialize` — `src/math/dir.rs:110` — `ERROR-SITE-MAP-ERR` — source `bevy::math::Dir3::new(…)`
- [ ] `math::dir::Dir3A::deserialize` — `src/math/dir.rs:203` — `ERROR-SITE-MAP-ERR` — source `bevy::math::Dir3A::new(…)`
- [ ] `math::ray::Ray2d::deserialize` — `src/math/ray.rs:32` — `ERROR-SITE-MAP-ERR` — source `bevy::math::Dir2::new(…)`
- [ ] `math::ray::Ray3d::deserialize` — `src/math/ray.rs:141` — `ERROR-SITE-MAP-ERR` — source `bevy::math::Dir3::new(…)`

#### `bool`

- [ ] `camera::InheritedVisibility::deserialize` — `src/camera.rs:569` — `ERROR-SITE-QUESTION-MARK` — source `bool::deserialize(…)`
- [ ] `camera::ViewVisibility::deserialize` — `src/camera.rs:639` — `ERROR-SITE-QUESTION-MARK` — source `bool::deserialize(…)`

#### `elicitation`

- [ ] `app_plugin::BevyAppPlugin::invoke_tool` — `src/app_plugin.rs:690` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `render_atmosphere_workflow_plugin::BevyRenderAtmosphereWorkflowPlugin::invoke_tool` — `src/render_atmosphere_workflow_plugin.rs:545` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `render_mesh_workflow_plugin::BevyRenderMeshWorkflowPlugin::invoke_tool` — `src/render_mesh_workflow_plugin.rs:490` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `render_workflow_plugin::BevyRenderWorkflowPlugin::invoke_tool` — `src/render_workflow_plugin.rs:604` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `scene_plugin::BevyScenePlugin::invoke_tool` — `src/scene_plugin.rs:412` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `i32`

- [ ] `ui::ZIndex::deserialize` — `src/ui.rs:1583` — `ERROR-SITE-QUESTION-MARK` — source `i32::deserialize(…)`
- [ ] `ui::GlobalZIndex::deserialize` — `src/ui.rs:1633` — `ERROR-SITE-QUESTION-MARK` — source `i32::deserialize(…)`

#### `serde`

- [ ] `transform::GlobalTransform::deserialize` — `src/transform.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `serde::Deserialize::deserialize(…)`

#### `serde_json`

- [ ] `anti_alias::Fxaa::deserialize` — `src/anti_alias.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `anti_alias::Smaa::deserialize` — `src/anti_alias.rs:226` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `anti_alias::ContrastAdaptiveSharpening::deserialize` — `src/anti_alias.rs:293` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `app_plugin::json_result` — `src/app_plugin.rs:212` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `gizmos::GizmoLineStyle::deserialize` — `src/gizmos.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `gizmos::GizmoLineJoint::deserialize` — `src/gizmos.rs:146` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `gizmos::GizmoLineConfig::deserialize` — `src/gizmos.rs:246` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `gizmos::GizmoConfig::deserialize` — `src/gizmos.rs:334` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `post_process::BloomPrefilter::deserialize` — `src/post_process.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `post_process::Bloom::deserialize` — `src/post_process.rs:191` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `post_process::DepthOfField::deserialize` — `src/post_process.rs:387` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `post_process::MotionBlur::deserialize` — `src/post_process.rs:484` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `post_process::AutoExposure::deserialize` — `src/post_process.rs:561` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `post_process::ChromaticAberration::deserialize` — `src/post_process.rs:651` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `post_process::Vignette::deserialize` — `src/post_process.rs:721` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `post_process::LensDistortion::deserialize` — `src/post_process.rs:829` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `render_atmosphere_workflow_plugin::json_result` — `src/render_atmosphere_workflow_plugin.rs:173` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `render_mesh_workflow_plugin::json_result` — `src/render_mesh_workflow_plugin.rs:157` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `render_workflow_plugin::json_result` — `src/render_workflow_plugin.rs:189` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `scene_plugin::json_result` — `src/scene_plugin.rs:133` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `sprite::SliceScaleMode::deserialize` — `src/sprite.rs:641` — `ERROR-SITE-MAP-ERR` — source `serde_json::Value::deserialize(…)`
- [ ] `transform_plugin::transform_result` — `src/transform_plugin.rs:52` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `window::WindowResizeConstraints::deserialize` — `src/window.rs:623` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`

#### `syn`

- [ ] `app_plugin::parse_ident` — `src/app_plugin.rs:230` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `app_plugin::parse_visibility` — `src/app_plugin.rs:236` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `app_plugin::parse_expr` — `src/app_plugin.rs:242` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)`
- [ ] `derive_plugin::parse_ident` — `src/derive_plugin.rs:194` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `derive_plugin::parse_visibility` — `src/derive_plugin.rs:199` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `derive_plugin::parse_type` — `src/derive_plugin.rs:204` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `derive_plugin::parse_path` — `src/derive_plugin.rs:209` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `ecs_plugin::parse_expr` — `src/ecs_plugin.rs:255` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `ecs_plugin::parse_type` — `src/ecs_plugin.rs:260` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `query_plugin::parse_ident` — `src/query_plugin.rs:173` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `query_plugin::parse_type` — `src/query_plugin.rs:178` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `query_plugin::parse_visibility` — `src/query_plugin.rs:183` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `query_plugin::parse_param_fragment` — `src/query_plugin.rs:188` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `query_plugin::parse_body_statements` — `src/query_plugin.rs:194` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)`
- [ ] `render_mesh_workflow_plugin::parse_expr` — `src/render_mesh_workflow_plugin.rs:175` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)`
- [ ] `render_plugin::parse_expr` — `src/render_plugin.rs:2264` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `render_plugin::parse_type` — `src/render_plugin.rs:2269` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `render_workflow_plugin::parse_expr` — `src/render_workflow_plugin.rs:207` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)`
- [ ] `scene_plugin::parse_path` — `src/scene_plugin.rs:151` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)`
- [ ] `scene_plugin::parse_expr` — `src/scene_plugin.rs:159` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…).map(…)`
- [ ] `ui_plugin::parse_expr` — `src/ui_plugin.rs:314` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`

#### `u16`

- [ ] `text::FontWeight::deserialize` — `src/text.rs:702` — `ERROR-SITE-QUESTION-MARK` — source `u16::deserialize(…)`

#### `uuid`

- [ ] `animation::AnimationTargetId::deserialize` — `src/animation.rs:188` — `ERROR-SITE-MAP-ERR` — source `uuid::Uuid::parse_str(…)`

## `elicit_chrono`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `date_iters::NaiveDateDaysIterator::next` — `src/date_iters.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `self.current.succ_opt(…)`
- [ ] `date_iters::NaiveDateDaysIterator::next_back` — `src/date_iters.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `self.current.pred_opt(…)`
- [ ] `date_iters::NaiveDateWeeksIterator::next` — `src/date_iters.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `self.current.checked_add_days(…)`
- [ ] `date_iters::NaiveDateWeeksIterator::next_back` — `src/date_iters.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `self.current.checked_sub_days(…)`
- [ ] `date_time::DateTime::from_str` — `src/date_time.rs:530` — `ERROR-SITE-MAP-ERR` — source `s.parse(…).map(…)`
- [ ] `date_time_registry::parse_uuid` — `src/date_time_registry.rs:55` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `date_time_registry::parse_utc` — `src/date_time_registry.rs:60` — `ERROR-SITE-MAP-ERR` — source `s.parse(…).or_else(…)`
- [ ] `date_time_registry::chrono_utc_get` — `src/date_time_registry.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `date_time_registry::chrono_utc_add_assign` — `src/date_time_registry.rs:171` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `date_time_registry::chrono_utc_sub_assign` — `src/date_time_registry.rs:192` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `fixed_offset::FixedOffset::from_str` — `src/fixed_offset.rs:35` — `ERROR-SITE-MAP-ERR` — source `s.parse(…).map(…)`
- [ ] `naive_date::NaiveDate::week` — `src/naive_date.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `start.parse(…).ok(…)`
- [ ] `naive_date::NaiveDate::from_isoywd_opt` — `src/naive_date.rs:323` — `ERROR-SITE-QUESTION-MARK` — source `weekday.parse(…).ok(…)`
- [ ] `naive_date::NaiveDate::from_weekday_of_month_opt` — `src/naive_date.rs:330` — `ERROR-SITE-QUESTION-MARK` — source `weekday.parse(…).ok(…)`
- [ ] `naive_date_iter::parse_uuid` — `src/naive_date_iter.rs:81` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `naive_date_iter::chrono_date_iter_next` — `src/naive_date_iter.rs:198` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `naive_date_registry::parse_uuid` — `src/naive_date_registry.rs:55` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `naive_date_registry::chrono_date_get` — `src/naive_date_registry.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `naive_date_registry::chrono_date_add_assign` — `src/naive_date_registry.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `naive_date_registry::chrono_date_sub_assign` — `src/naive_date_registry.rs:190` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `naive_date_time_registry::parse_uuid` — `src/naive_date_time_registry.rs:55` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `naive_date_time_registry::chrono_dt_get` — `src/naive_date_time_registry.rs:155` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `naive_date_time_registry::chrono_dt_add_assign` — `src/naive_date_time_registry.rs:175` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `naive_date_time_registry::chrono_dt_sub_assign` — `src/naive_date_time_registry.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `naive_time_registry::parse_uuid` — `src/naive_time_registry.rs:55` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `naive_time_registry::chrono_time_get` — `src/naive_time_registry.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `naive_time_registry::chrono_time_add_assign` — `src/naive_time_registry.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `naive_time_registry::chrono_time_sub_assign` — `src/naive_time_registry.rs:190` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `parsed::Parsed::set_year` — `src/parsed.rs:65` — `ERROR-SITE-MAP-ERR` — source `p.set_year(…).map(…)`
- [ ] `parsed::Parsed::set_year_div_100` — `src/parsed.rs:74` — `ERROR-SITE-MAP-ERR` — source `p.set_year_div_100(…).map(…)`
- [ ] `parsed::Parsed::set_year_mod_100` — `src/parsed.rs:83` — `ERROR-SITE-MAP-ERR` — source `p.set_year_mod_100(…).map(…)`
- [ ] `parsed::Parsed::set_isoyear` — `src/parsed.rs:92` — `ERROR-SITE-MAP-ERR` — source `p.set_isoyear(…).map(…)`
- [ ] `parsed::Parsed::set_isoyear_div_100` — `src/parsed.rs:101` — `ERROR-SITE-MAP-ERR` — source `p.set_isoyear_div_100(…).map(…)`
- [ ] `parsed::Parsed::set_isoyear_mod_100` — `src/parsed.rs:110` — `ERROR-SITE-MAP-ERR` — source `p.set_isoyear_mod_100(…).map(…)`
- [ ] `parsed::Parsed::set_month` — `src/parsed.rs:119` — `ERROR-SITE-MAP-ERR` — source `p.set_month(…).map(…)`
- [ ] `parsed::Parsed::set_quarter` — `src/parsed.rs:128` — `ERROR-SITE-MAP-ERR` — source `p.set_quarter(…).map(…)`
- [ ] `parsed::Parsed::set_week_from_sun` — `src/parsed.rs:137` — `ERROR-SITE-MAP-ERR` — source `p.set_week_from_sun(…).map(…)`
- [ ] `parsed::Parsed::set_week_from_mon` — `src/parsed.rs:146` — `ERROR-SITE-MAP-ERR` — source `p.set_week_from_mon(…).map(…)`
- [ ] `parsed::Parsed::set_isoweek` — `src/parsed.rs:155` — `ERROR-SITE-MAP-ERR` — source `p.set_isoweek(…).map(…)`
- [ ] `parsed::Parsed::set_weekday` — `src/parsed.rs:164` — `ERROR-SITE-MAP-ERR` — source `p.set_weekday(…).map(…)`
- [ ] `parsed::Parsed::set_ordinal` — `src/parsed.rs:173` — `ERROR-SITE-MAP-ERR` — source `p.set_ordinal(…).map(…)`
- [ ] `parsed::Parsed::set_day` — `src/parsed.rs:182` — `ERROR-SITE-MAP-ERR` — source `p.set_day(…).map(…)`
- [ ] `parsed::Parsed::set_ampm` — `src/parsed.rs:189` — `ERROR-SITE-MAP-ERR` — source `p.set_ampm(…).map(…)`
- [ ] `parsed::Parsed::set_hour12` — `src/parsed.rs:198` — `ERROR-SITE-MAP-ERR` — source `p.set_hour12(…).map(…)`
- [ ] `parsed::Parsed::set_hour` — `src/parsed.rs:207` — `ERROR-SITE-MAP-ERR` — source `p.set_hour(…).map(…)`
- [ ] `parsed::Parsed::set_minute` — `src/parsed.rs:214` — `ERROR-SITE-MAP-ERR` — source `p.set_minute(…).map(…)`
- [ ] `parsed::Parsed::set_second` — `src/parsed.rs:223` — `ERROR-SITE-MAP-ERR` — source `p.set_second(…).map(…)`
- [ ] `parsed::Parsed::set_nanosecond` — `src/parsed.rs:232` — `ERROR-SITE-MAP-ERR` — source `p.set_nanosecond(…).map(…)`
- [ ] `parsed::Parsed::set_timestamp` — `src/parsed.rs:241` — `ERROR-SITE-MAP-ERR` — source `p.set_timestamp(…).map(…)`
- [ ] `parsed::Parsed::set_offset` — `src/parsed.rs:250` — `ERROR-SITE-MAP-ERR` — source `p.set_offset(…).map(…)`
- [ ] `parsed::Parsed::to_naive_date` — `src/parsed.rs:388` — `ERROR-SITE-MAP-ERR` — source `self.0.to_naive_date(…).map(…)`
- [ ] `parsed::Parsed::to_naive_time` — `src/parsed.rs:397` — `ERROR-SITE-MAP-ERR` — source `self.0.to_naive_time(…).map(…)`
- [ ] `parsed::Parsed::to_naive_datetime_with_offset` — `src/parsed.rs:406` — `ERROR-SITE-MAP-ERR` — source `self.0.to_naive_datetime_with_offset(…).map(…)`
- [ ] `parsed::Parsed::to_fixed_offset` — `src/parsed.rs:415` — `ERROR-SITE-MAP-ERR` — source `self.0.to_fixed_offset(…).map(…)`
- [ ] `parsed::Parsed::to_datetime` — `src/parsed.rs:424` — `ERROR-SITE-MAP-ERR` — source `self.0.to_datetime(…).map(…)`
- [ ] `parsed::Parsed::to_datetime_with_timezone` — `src/parsed.rs:437` — `ERROR-SITE-MAP-ERR` — source `self.0.to_datetime_with_timezone(…).map(…)`
- [ ] `strftime_registry::parse_uuid` — `src/strftime_registry.rs:57` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `strftime_registry::chrono_strftime_next` — `src/strftime_registry.rs:124` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `workflow::UnvalidatedDateStr::parse` — `src/workflow.rs:102` — `ERROR-SITE-MAP-ERR` — source `self.src.parse(…).map(…)`
- [ ] `workflow::parse_rfc3339` — `src/workflow.rs:175` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `workflow::ChronoWorkflowPlugin::assert_future` — `src/workflow.rs:242` — `ERROR-SITE-MAP-ERR` — source `parsed.assert_future(…)`
- [ ] `workflow::ChronoWorkflowPlugin::assert_in_range` — `src/workflow.rs:269` — `ERROR-SITE-MAP-ERR` — source `parsed.assert_in_range(…)`

#### `unknown-return`

- [ ] `weekday::Weekday::from_str` — `src/weekday.rs:29` — `ERROR-SITE-RETURN-ERR` — source `format!(…)`

### ERROR-ORIGIN-OTHER

#### `StrftimeItems`

- [ ] `constructors::strftime_items_parse` — `src/constructors.rs:746` — `ERROR-SITE-MAP-ERR` — source `StrftimeItems::parse(…)`
- [ ] `constructors::strftime_items_parse_to_owned` — `src/constructors.rs:766` — `ERROR-SITE-MAP-ERR` — source `StrftimeItems::parse_to_owned(…)`

#### `UnvalidatedDateStr`

- [ ] `workflow::ChronoWorkflowPlugin::parse_datetime` — `src/workflow.rs:206` — `ERROR-SITE-MAP-ERR` — source `UnvalidatedDateStr::new(…).parse(…)`
- [ ] `workflow::ChronoWorkflowPlugin::assert_future` — `src/workflow.rs:239` — `ERROR-SITE-MAP-ERR` — source `UnvalidatedDateStr::new(…).parse(…)`
- [ ] `workflow::ChronoWorkflowPlugin::assert_in_range` — `src/workflow.rs:266` — `ERROR-SITE-MAP-ERR` — source `UnvalidatedDateStr::new(…).parse(…)`

#### `chrono`

- [ ] `format_fns::parse` — `src/format_fns.rs:18` — `ERROR-SITE-MAP-ERR` — source `chrono::format::parse(…)`
- [ ] `format_fns::parse_and_remainder` — `src/format_fns.rs:33` — `ERROR-SITE-MAP-ERR` — source `chrono::format::parse_and_remainder(…)`
- [ ] `month::Month::try_from` — `src/month.rs:14` — `ERROR-SITE-MAP-ERR` — source `chrono::Month::try_from(…).map(…)`
- [ ] `naive_date::NaiveDate::from_str` — `src/naive_date.rs:365` — `ERROR-SITE-MAP-ERR` — source `chrono::NaiveDate::parse_from_str(…).map(…)`
- [ ] `naive_date_iter::parse_date` — `src/naive_date_iter.rs:86` — `ERROR-SITE-MAP-ERR` — source `chrono::NaiveDate::parse_from_str(…).or_else(…)`
- [ ] `naive_date_registry::parse_date` — `src/naive_date_registry.rs:60` — `ERROR-SITE-MAP-ERR` — source `chrono::NaiveDate::parse_from_str(…).or_else(…)`
- [ ] `naive_date_time::NaiveDateTime::from_str` — `src/naive_date_time.rs:413` — `ERROR-SITE-MAP-ERR` — source `chrono::NaiveDateTime::parse_from_str(…).or_else(…).map(…)`
- [ ] `naive_date_time_registry::parse_dt` — `src/naive_date_time_registry.rs:60` — `ERROR-SITE-MAP-ERR` — source `chrono::NaiveDateTime::parse_from_str(…).or_else(…).or_else(…).or_else(……`
- [ ] `naive_time::NaiveTime::from_str` — `src/naive_time.rs:178` — `ERROR-SITE-MAP-ERR` — source `chrono::NaiveTime::parse_from_str(…).or_else(…).map(…)`
- [ ] `naive_time_registry::parse_time` — `src/naive_time_registry.rs:60` — `ERROR-SITE-MAP-ERR` — source `chrono::NaiveTime::parse_from_str(…).or_else(…)`
- [ ] `parsed::Parsed::to_datetime_with_timezone` — `src/parsed.rs:435` — `ERROR-SITE-QUESTION-MARK` — source `chrono::FixedOffset::east_opt(…).ok_or_else(…)`
- [ ] `strftime_items::StrftimeItems::parse` — `src/strftime_items.rs:76` — `ERROR-SITE-MAP-ERR` — source `chrono::format::StrftimeItems::new(…).parse(…)`
- [ ] `strftime_items::StrftimeItems::parse_to_owned` — `src/strftime_items.rs:89` — `ERROR-SITE-MAP-ERR` — source `chrono::format::StrftimeItems::new(…).parse_to_owned(…)`

#### `elicitation`

- [ ] `date_time_registry::DateTimeRegistryPlugin::call_tool` — `src/date_time_registry.rs:267` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `naive_date_iter::NaiveDateIterPlugin::call_tool` — `src/naive_date_iter.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `naive_date_registry::NaiveDateRegistryPlugin::call_tool` — `src/naive_date_registry.rs:265` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `naive_date_time_registry::NaiveDateTimeRegistryPlugin::call_tool` — `src/naive_date_time_registry.rs:272` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `naive_time_registry::NaiveTimeRegistryPlugin::call_tool` — `src/naive_time_registry.rs:265` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `strftime_registry::StrftimeItemsPlugin::call_tool` — `src/strftime_registry.rs:199` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `i64`

- [ ] `duration::Duration::deserialize` — `src/duration.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `i64::deserialize(…)`

#### `serde_json`

- [ ] `date_time_registry::chrono_utc_create` — `src/date_time_registry.rs:130` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `naive_date_iter::chrono_date_iter_iter_days` — `src/naive_date_iter.rs:149` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `naive_date_iter::chrono_date_iter_iter_weeks` — `src/naive_date_iter.rs:177` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `naive_date_registry::chrono_date_create` — `src/naive_date_registry.rs:128` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `naive_date_time_registry::chrono_dt_create` — `src/naive_date_time_registry.rs:134` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `naive_time_registry::chrono_time_create` — `src/naive_time_registry.rs:128` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `strftime_registry::chrono_strftime_create` — `src/strftime_registry.rs:106` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `strftime_registry::chrono_strftime_next` — `src/strftime_registry.rs:128` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`

## `elicit_clap`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `arg::Arg::serialize` — `src/arg.rs:13` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `arg::Arg::serialize` — `src/arg.rs:14` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `arg::Arg::serialize` — `src/arg.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `arg::Arg::serialize` — `src/arg.rs:19` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `arg::Arg::serialize` — `src/arg.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `arg::ArgVisitor::deserialize::visit_map` — `src/arg.rs:39` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `arg::ArgVisitor::deserialize::visit_map` — `src/arg.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `arg::ArgVisitor::deserialize::visit_map` — `src/arg.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `arg::ArgVisitor::deserialize::visit_map` — `src/arg.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `id.ok_or_else(…)`
- [ ] `arg_group::ArgGroup::serialize` — `src/arg_group.rs:13` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `arg_group::ArgGroup::serialize` — `src/arg_group.rs:14` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `arg_group::ArgGroup::serialize` — `src/arg_group.rs:15` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `arg_group::ArgGroup::serialize` — `src/arg_group.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `arg_group::ArgGroupVisitor::deserialize::visit_map` — `src/arg_group.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `arg_group::ArgGroupVisitor::deserialize::visit_map` — `src/arg_group.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `arg_group::ArgGroupVisitor::deserialize::visit_map` — `src/arg_group.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `arg_group::ArgGroupVisitor::deserialize::visit_map` — `src/arg_group.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `id.ok_or_else(…)`
- [ ] `command::Command::serialize` — `src/command.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `command::Command::serialize` — `src/command.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `command::Command::serialize` — `src/command.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `command::Command::serialize` — `src/command.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `command::CommandVisitor::deserialize::visit_map` — `src/command.rs:47` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `command::CommandVisitor::deserialize::visit_map` — `src/command.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `command::CommandVisitor::deserialize::visit_map` — `src/command.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `command::CommandVisitor::deserialize::visit_map` — `src/command.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `name.ok_or_else(…)`
- [ ] `possible_value::PossibleValue::serialize` — `src/possible_value.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `possible_value::PossibleValue::serialize` — `src/possible_value.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `possible_value::PossibleValue::serialize` — `src/possible_value.rs:23` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `possible_value::PossibleValueVisitor::deserialize::visit_map` — `src/possible_value.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `possible_value::PossibleValueVisitor::deserialize::visit_map` — `src/possible_value.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `possible_value::PossibleValueVisitor::deserialize::visit_map` — `src/possible_value.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `possible_value::PossibleValueVisitor::deserialize::visit_map` — `src/possible_value.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `possible_value::PossibleValueVisitor::deserialize::visit_map` — `src/possible_value.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `name.ok_or_else(…)`
- [ ] `value_range::ValueRange::serialize` — `src/value_range.rs:12` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `value_range::ValueRange::serialize` — `src/value_range.rs:13` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `value_range::ValueRange::serialize` — `src/value_range.rs:14` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `value_range::ValueRangeVisitor::deserialize::visit_map` — `src/value_range.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `map.next_key(…)`
- [ ] `value_range::ValueRangeVisitor::deserialize::visit_map` — `src/value_range.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `value_range::ValueRangeVisitor::deserialize::visit_map` — `src/value_range.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `value_range::ValueRangeVisitor::deserialize::visit_map` — `src/value_range.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `map.next_value(…)`
- [ ] `value_range::ValueRangeVisitor::deserialize::visit_map` — `src/value_range.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `min.ok_or_else(…)`
- [ ] `value_range::ValueRangeVisitor::deserialize::visit_map` — `src/value_range.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `max.ok_or_else(…)`

#### `unknown-return`

- [ ] `arg_action::ArgAction::deserialize` — `src/arg_action.rs:28` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::unknown_variant(…)`
- [ ] `color_choice::ColorChoice::deserialize` — `src/color_choice.rs:23` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::unknown_variant(…)`
- [ ] `error_kind::ErrorKind::deserialize` — `src/error_kind.rs:61` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::unknown_variant(…)`
- [ ] `value_hint::ValueHint::deserialize` — `src/value_hint.rs:33` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::unknown_variant(…)`
- [ ] `value_source::ValueSource::deserialize` — `src/value_source.rs:23` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::unknown_variant(…)`

### ERROR-ORIGIN-OTHER

#### `String`

- [ ] `arg_action::ArgAction::deserialize` — `src/arg_action.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `color_choice::ColorChoice::deserialize` — `src/color_choice.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `error_kind::ErrorKind::deserialize` — `src/error_kind.rs:39` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `id::Id::deserialize` — `src/id.rs:18` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `value_hint::ValueHint::deserialize` — `src/value_hint.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `value_source::ValueSource::deserialize` — `src/value_source.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`

## `elicit_csv`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `plugin::parse_uuid` — `src/plugin.rs:110` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `reader_builder_tools::reader_builder_from_path` — `src/reader_builder_tools.rs:387` — `ERROR-SITE-MATCH-ERR` — source `builder.from_path(…)`
- [ ] `reader_tools::reader_headers` — `src/reader_tools.rs:35` — `ERROR-SITE-MATCH-ERR` — source `r.headers(…)`
- [ ] `reader_tools::reader_headers` — `src/reader_tools.rs:44` — `ERROR-SITE-MATCH-ERR` — source `r.headers(…)`
- [ ] `reader_tools::reader_seek` — `src/reader_tools.rs:309` — `ERROR-SITE-MATCH-ERR` — source `r.seek(…)`
- [ ] `writer_builder_tools::writer_builder_from_path` — `src/writer_builder_tools.rs:330` — `ERROR-SITE-MATCH-ERR` — source `builder.from_path(…)`
- [ ] `writer_tools::writer_get_ref` — `src/writer_tools.rs:199` — `ERROR-SITE-IF-LET-ERR` — source `w.flush(…)`
- [ ] `writer_tools::writer_into_inner` — `src/writer_tools.rs:235` — `ERROR-SITE-MATCH-ERR` — source `writer.into_inner(…)`

### ERROR-ORIGIN-OTHER

#### `String`

- [ ] `writer_tools::writer_get_ref` — `src/writer_tools.rs:202` — `ERROR-SITE-MATCH-ERR` — source `String::from_utf8(…)`
- [ ] `writer_tools::writer_into_inner` — `src/writer_tools.rs:236` — `ERROR-SITE-MATCH-ERR` — source `String::from_utf8(…)`

#### `csv`

- [ ] `record_tools::byte_record_to_string_record` — `src/record_tools.rs:221` — `ERROR-SITE-MATCH-ERR` — source `csv::StringRecord::from_byte_record(…)`

#### `serde_json`

- [ ] `plugin::ok_json` — `src/plugin.rs:121` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

## `elicit_db`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `types::DbValue::try_json_to_geo_geometry` — `src/types.rs:182` — `ERROR-SITE-QUESTION-MARK` — source `self.try_to_geojson(…)`

### ERROR-ORIGIN-OTHER

#### `DbSpatialValue`

- [ ] `types::DbValue::geometry_from_geo_as_wkb` — `src/types.rs:130` — `ERROR-SITE-QUESTION-MARK` — source `DbSpatialValue::from_geo_as_wkb(…)`
- [ ] `types::DbValue::geography_from_geo_as_wkb` — `src/types.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `DbSpatialValue::from_geo_as_wkb(…)`

#### `GeoTypesGeometry`

- [ ] `types::DbValue::try_json_to_geo_geometry` — `src/types.rs:184` — `ERROR-SITE-MAP-ERR` — source `GeoTypesGeometry::try_from(…)`

#### `ShadowGeoJson`

- [ ] `types::DbValue::try_to_geojson` — `src/types.rs:173` — `ERROR-SITE-MAP-ERR` — source `ShadowGeoJson::from_json_value(…)`

#### `TryFromWktF64`

- [ ] `types::DbSpatialValue::try_to_geo_geometry` — `src/types.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `TryFromWktF64::try_from_wkt_str(…)`

## `elicit_doc`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `collect::cargo::run_cargo_rustdoc` — `src/collect/cargo.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `cmd.status(…)`
- [ ] `collect::dep::run_dep_cargo_rustdoc` — `src/collect/dep.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `cmd.status(…)`
- [ ] `collect::dep::resolve_resolved_dependency_package` — `src/collect/dep.rs:214` — `ERROR-SITE-QUESTION-MARK` — source `meta.packages.iter(…).find(…).ok_or_else(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `update_cmd.status(…)`
- [ ] `collect::dep::resolve_probe_package_spec` — `src/collect/dep.rs:370` — `ERROR-SITE-QUESTION-MARK` — source `meta.packages.iter(…).find(…).ok_or_else(…)`
- [ ] `collect::dep::collect_member_dep_build_config` — `src/collect/dep.rs:406` — `ERROR-SITE-QUESTION-MARK` — source `meta.packages.iter(…).find(…).ok_or_else(…)`
- [ ] `collect::dep::collect_member_dep_build_config` — `src/collect/dep.rs:417` — `ERROR-SITE-QUESTION-MARK` — source `member_pkg.dependencies.iter(…).find(…).ok_or_else(…)`
- [ ] `collect::dep::collect_dep_serde_features` — `src/collect/dep.rs:479` — `ERROR-SITE-QUESTION-MARK` — source `meta.packages.iter(…).find(…).ok_or_else(…)`
- [ ] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:612` — `ERROR-SITE-QUESTION-MARK` — source `meta.packages.iter(…).find(…).ok_or_else(…)`
- [ ] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:621` — `ERROR-SITE-QUESTION-MARK` — source `meta.resolve.as_ref(…).ok_or_else(…)`
- [ ] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:626` — `ERROR-SITE-QUESTION-MARK` — source `resolve.nodes.iter(…).find(…).ok_or_else(…)`
- [ ] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:635` — `ERROR-SITE-QUESTION-MARK` — source `member_pkg.dependencies.iter(…).find(…).ok_or_else(…)`
- [ ] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:645` — `ERROR-SITE-QUESTION-MARK` — source `member_node.deps.iter(…).find(…).map(…).or_else(…).ok_or_else(…)`
- [ ] `collect::inventory::collect_public_module_paths` — `src/collect/inventory.rs:379` — `ERROR-SITE-QUESTION-MARK` — source `krate.index.get(…)`
- [ ] `collect::proof_harness::extract_turbofish_arg` — `src/collect/proof_harness.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `line.find(…)`
- [ ] `collect::proof_harness::extract_kani_contains` — `src/collect/proof_harness.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `line.find(…)`
- [ ] `digest::write_inventory_digest` — `src/digest/mod.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::write_shadow_mirror_compare_digest` — `src/digest/mod.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::write_trenchcoat_overlay_digest` — `src/digest/mod.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:235` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::write_snapshot_index` — `src/digest/mod.rs:407` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `digest::shadow_compare::find_mirror_match` — `src/digest/shadow_compare.rs:101` — `ERROR-SITE-QUESTION-MARK` — source `shadow_by_name.get(…)`
- [ ] `digest::shadow_compare::count_bare_name_kind_mismatches` — `src/digest/shadow_compare.rs:116` — `ERROR-SITE-QUESTION-MARK` — source `shadow_kinds.get(…)`
- [ ] `gaps::impl::classify_impl_gap` — `src/gaps/impl.rs:398` — `ERROR-SITE-QUESTION-MARK` — source `assessment.primary_gap_kind.clone(…)`
- [ ] `pipeline::fingerprint::resolve_build_inputs` — `src/pipeline/fingerprint.rs:235` — `ERROR-SITE-QUESTION-MARK` — source `reference_member.ok_or_else(…)`
- [ ] `pipeline::fingerprint::resolve_workspace_package_identity` — `src/pipeline/fingerprint.rs:324` — `ERROR-SITE-QUESTION-MARK` — source `meta.packages.iter(…).find(…).ok_or_else(…)`
- [ ] `pipeline::snapshot::write_fingerprint_snapshot` — `src/pipeline/snapshot.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `pipeline::snapshot::write_fingerprint_snapshot` — `src/pipeline/snapshot.rs:114` — `ERROR-SITE-QUESTION-MARK` — source `artifact.fingerprint.ok_or_else(…)`
- [ ] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `cache.ensure_dirs(…)`
- [ ] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `snapshots.ensure_dirs(…)`
- [ ] `pipeline::stages::orchestration::stage_build` — `src/pipeline/stages/orchestration.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `ctx.persist_manifest(…)`
- [ ] `pipeline::stages::orchestration::stage_inventory` — `src/pipeline/stages/orchestration.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `ctx.persist_manifest(…)`
- [ ] `pipeline::stages::orchestration::run_impl_pipeline` — `src/pipeline/stages/orchestration.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `ctx.persist_manifest(…)`
- [ ] `pipeline::stages::orchestration::run_shadow_pipeline` — `src/pipeline/stages/orchestration.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `ctx.persist_manifest(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::antipatterns::scan::box_dyn_error_trait_object` — `src/quality/antipatterns/scan.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `path.segments.last(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_chain::scan::preserved_map_err_conversion` — `src/quality/error_chain/scan.rs:409` — `ERROR-SITE-QUESTION-MARK` — source `call.args.first(…)`
- [ ] `quality::error_chain::scan::extract_from_source_type` — `src/quality/error_chain/scan.rs:423` — `ERROR-SITE-QUESTION-MARK` — source `trait_path.segments.last(…)`
- [ ] `quality::error_chain::scan::extract_from_source_type` — `src/quality/error_chain/scan.rs:430` — `ERROR-SITE-QUESTION-MARK` — source `args.args.first(…)`
- [ ] `quality::error_sites::partition::extract_path_root` — `src/quality/error_sites/partition.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `source.split(…).next(…)`
- [ ] `quality::error_sites::partition::extract_path_root` — `src/quality/error_sites/partition.rs:197` — `ERROR-SITE-QUESTION-MARK` — source `before_paren.split(…).next(…)`
- [ ] `quality::error_sites::partition::extract_path_root` — `src/quality/error_sites/partition.rs:198` — `ERROR-SITE-QUESTION-MARK` — source `path_prefix.find(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:234` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:394` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:410` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:426` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::panics::scan::macro_panic_kind` — `src/quality/panics/scan.rs:259` — `ERROR-SITE-QUESTION-MARK` — source `path.segments.last(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `writer.write_record(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`
- [ ] `quality::targets::list_scan_targets` — `src/quality/targets.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `meta.packages.iter(…).find(…).ok_or_else(…)`
- [ ] `quality::targets::list_scan_targets` — `src/quality/targets.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `pkg.manifest_path.parent(…).ok_or_else(…)`
- [ ] `quality::targets::scan_target_for_package` — `src/quality/targets.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `meta.packages.iter(…).find(…).ok_or_else(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:174` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:230` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:254` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:305` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:326` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:347` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:364` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:381` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:398` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:415` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:425` — `ERROR-SITE-QUESTION-MARK` — source `wtr.write_record(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:435` — `ERROR-SITE-QUESTION-MARK` — source `wtr.flush(…)`
- [ ] `shadow::matching::trait_impls_for_path` — `src/shadow/matching.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `key.split(…).last(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `self.write_rustdoc(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `self.write_rustdoc(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `self.seed_build(…)`
- [ ] `testing::fixtures::PipelineFixture::seed_url_impl_builds` — `src/testing/fixtures.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `self.seed_build(…)`
- [ ] `testing::fixtures::PipelineFixture::prepare` — `src/testing/fixtures.rs:190` — `ERROR-SITE-QUESTION-MARK` — source `self.seed_url_impl_builds(…)`

#### `opaque`

- [ ] `cli::run` — `src/cli.rs:389` — `ERROR-SITE-IF-LET-ERR` — source `…`

### ERROR-ORIGIN-OTHER

#### `PipelineContext`

- [ ] `cli::run` — `src/cli.rs:243` — `ERROR-SITE-QUESTION-MARK` — source `PipelineContext::new(…)`
- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `PipelineContext::new(…)`

#### `boundary`

- [ ] `main` — `src/main.rs:6` — `ERROR-SITE-IF-LET-ERR` — source `boundary::run(…)`

#### `cargo_metadata`

- [ ] `cli::own_root` — `src/cli.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).exec(…)`
- [ ] `collect::dep::resolve_resolved_dependency_package` — `src/collect/dep.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `collect::dep::resolve_probe_package_spec` — `src/collect/dep.rs:366` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `collect::dep::collect_member_dep_build_config` — `src/collect/dep.rs:402` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `collect::dep::collect_dep_serde_features` — `src/collect/dep.rs:473` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).features(…).exe…`
- [ ] `collect::dep::find_dep_manifest` — `src/collect/dep.rs:608` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `pipeline::config::list_elicit_workspace_members` — `src/pipeline/config.rs:312` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).current_dir(…).exec(…)`
- [ ] `pipeline::fingerprint::workspace_metadata` — `src/pipeline/fingerprint.rs:380` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).manifest_path(…).exec(…)`
- [ ] `quality::targets::workspace_metadata` — `src/quality/targets.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `cargo_metadata::MetadataCommand::new(…).current_dir(…).exec(…)`

#### `crate`

- [ ] `pipeline::fingerprint::resolve_dependency_identity` — `src/pipeline/fingerprint.rs:341` — `ERROR-SITE-QUESTION-MARK` — source `crate::collect::find_dep_manifest(…)`
- [ ] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `crate::pipeline::artifacts::read_manifest(…)`
- [ ] `pipeline::stages::inventory_stage::inventory_from_build` — `src/pipeline/stages/inventory_stage.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `crate::collect::parse_rustdoc_json(…)`
- [ ] `pipeline::stages::inventory_stage::inventory_from_build` — `src/pipeline/stages/inventory_stage.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `crate::digest::write_inventory_digest(…)`
- [ ] `pipeline::stages::inventory_stage::ensure_inventory_digest` — `src/pipeline/stages/inventory_stage.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `crate::digest::write_inventory_digest(…)`
- [ ] `pipeline::stages::inventory_stage::finalize_cache_digests` — `src/pipeline/stages/inventory_stage.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `crate::digest::finalize_cache_digests(…)`
- [ ] `pipeline::stages::summarize::stage_summarize` — `src/pipeline/stages/summarize.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `crate::digest::load_or_build_shadow_core_support_digest(…)`

#### `csv`

- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:19` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:393` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:19` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:19` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:186` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:303` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:362` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:413` — `ERROR-SITE-QUESTION-MARK` — source `csv::Writer::from_path(…)`

#### `fs`

- [ ] `digest::write_inventory_digest` — `src/digest/mod.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::write_shadow_mirror_compare_digest` — `src/digest/mod.rs:88` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::write_trenchcoat_overlay_digest` — `src/digest/mod.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:238` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:241` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::refresh_shadow_core_support_digests` — `src/digest/mod.rs:245` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `digest::write_snapshot_index` — `src/digest/mod.rs:491` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `fs::create_dir_all(…)`
- [ ] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `pipeline::artifacts::read_json` — `src/pipeline/artifacts.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…)`
- [ ] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:264` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…)`
- [ ] `pipeline::fingerprint::persist_rustdoc_to_cache` — `src/pipeline/fingerprint.rs:289` — `ERROR-SITE-QUESTION-MARK` — source `fs::create_dir_all(…)`
- [ ] `pipeline::fingerprint::persist_rustdoc_to_cache` — `src/pipeline/fingerprint.rs:291` — `ERROR-SITE-QUESTION-MARK` — source `fs::copy(…)`
- [ ] `pipeline::fingerprint::resolve_dependency_identity` — `src/pipeline/fingerprint.rs:343` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…)`
- [ ] `pipeline::fingerprint::workspace_identity` — `src/pipeline/fingerprint.rs:392` — `ERROR-SITE-QUESTION-MARK` — source `fs::read(…)`
- [ ] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:405` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…)`
- [ ] `pipeline::fingerprint::hash_file_sha256` — `src/pipeline/fingerprint.rs:412` — `ERROR-SITE-QUESTION-MARK` — source `fs::read(…)`
- [ ] `pipeline::fingerprint::hash_src_tree` — `src/pipeline/fingerprint.rs:443` — `ERROR-SITE-QUESTION-MARK` — source `fs::read(…).ok(…)`
- [ ] `pipeline::fingerprint::collect_rs_files` — `src/pipeline/fingerprint.rs:454` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_dir(…)`
- [ ] `testing::fixtures::PipelineFixture::write_rustdoc` — `src/testing/fixtures.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `fs::create_dir_all(…)`
- [ ] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:330` — `ERROR-SITE-QUESTION-MARK` — source `fs::write(…)`
- [ ] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:341` — `ERROR-SITE-QUESTION-MARK` — source `fs::create_dir_all(…)`
- [ ] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:342` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_dir(…)`
- [ ] `testing::fixtures::copy_dir` — `src/testing/fixtures.rs:348` — `ERROR-SITE-QUESTION-MARK` — source `fs::copy(…)`

#### `serde_json`

- [ ] `collect::elicit_complete::collect_elicit_complete_paths` — `src/collect/elicit_complete.rs:39` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `collect::inventory::parse_rustdoc_json` — `src/collect/inventory.rs:18` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `collect::methods::collect_type_methods` — `src/collect/methods.rs:49` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `collect::methods::collect_trait_impl_map` — `src/collect/methods.rs:130` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `collect::prereqs::collect_trait_prereqs_for_inventory` — `src/collect/prereqs.rs:50` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:152` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:11` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `pipeline::artifacts::write_json` — `src/pipeline/artifacts.rs:33` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `pipeline::artifacts::read_json` — `src/pipeline/artifacts.rs:44` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `pipeline::fingerprint::read_inventory_cache` — `src/pipeline/fingerprint.rs:268` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `pipeline::fingerprint::read_rustdoc_crate_version` — `src/pipeline/fingerprint.rs:407` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:318` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:673` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:686` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:437` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:450` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:323` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `quality::targets::write_scan_cache` — `src/quality/targets.rs:149` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `skip_list::load_skip_map` — `src/skip_list.rs:45` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_slice(…)`
- [ ] `skip_list::load_method_skip_map` — `src/skip_list.rs:100` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_slice(…)`
- [ ] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:17` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `testing::fixtures::write_minimal_rustdoc` — `src/testing/fixtures.rs:329` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`

#### `std`

- [ ] `collect::cargo::resolve_nightly_cargo_binary` — `src/collect/cargo.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `std::env::var_os(…).map(…).or_else(…)`
- [ ] `collect::cargo::resolve_nightly_cargo_binary` — `src/collect/cargo.rs:39` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_dir(…).ok(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:275` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:276` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:283` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::copy(…)`
- [ ] `collect::dep::materialize_dep_probe_workspace` — `src/collect/dep.rs:295` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `collect::elicit_complete::collect_elicit_complete_paths` — `src/collect/elicit_complete.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::inventory::parse_rustdoc_json` — `src/collect/inventory.rs:15` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::methods::collect_type_methods` — `src/collect/methods.rs:47` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::methods::collect_trait_impl_map` — `src/collect/methods.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::prereqs::collect_trait_prereqs_for_inventory` — `src/collect/prereqs.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::prereqs::collect_trait_prereqs_matching` — `src/collect/prereqs.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::proof_harness::collect_proof_harness` — `src/collect/proof_harness.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `collect::trenchcoat::collect_trenchcoat_pairs` — `src/collect/trenchcoat.rs:9` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `logging::init_file_logging` — `src/logging.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `pipeline::layout::CacheLayout::ensure_dirs` — `src/pipeline/layout.rs:277` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `pipeline::stages::build::rehydrate_manifest_builds` — `src/pipeline/stages/build.rs:184` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_dir(…)`
- [ ] `pipeline::stages::context::PipelineContext::new` — `src/pipeline/stages/context.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_csv` — `src/quality/antipatterns/report.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_checklist` — `src/quality/antipatterns/report.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_finding_sections` — `src/quality/antipatterns/report.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:135` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:145` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::antipatterns::report::write_antipatterns_quality_summary` — `src/quality/antipatterns/report.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::antipatterns::scan::scan_rust_file` — `src/quality/antipatterns/scan.rs:92` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::antipatterns::scan::write_antipatterns_scan_cache` — `src/quality/antipatterns/scan.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::derives::report::write_derives_csv` — `src/quality/derives/report.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_checklist` — `src/quality/derives/report.rs:84` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_finding_sections` — `src/quality/derives/report.rs:115` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:127` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:154` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:156` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:163` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::derives::report::write_derives_quality_summary` — `src/quality/derives/report.rs:174` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::derives::scan::scan_rust_file` — `src/quality/derives/scan.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:671` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::derives::scan::write_derives_scan_cache` — `src/quality/derives/scan.rs:674` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_csv` — `src/quality/error_attenuator/report.rs:22` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_checklist` — `src/quality/error_attenuator/report.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:156` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:168` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:170` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_class_section` — `src/quality/error_attenuator/report.rs:172` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:185` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:189` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:190` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:211` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:220` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:229` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:235` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_attenuator::report::write_foreign_error_attenuation_summary` — `src/quality/error_attenuator/report.rs:248` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_chain::report::write_error_chain_csv` — `src/quality/error_chain/report.rs:18` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_checklist` — `src/quality/error_chain/report.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:114` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_finding_sections` — `src/quality/error_chain/report.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:159` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_chain::report::write_error_chain_summary` — `src/quality/error_chain/report.rs:166` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_chain::scan::scan_rust_file` — `src/quality/error_chain/scan.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:684` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_chain::scan::write_error_chain_scan_cache` — `src/quality/error_chain/scan.rs:687` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_error_sites_csv` — `src/quality/error_sites/report.rs:21` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_checklist` — `src/quality/error_sites/report.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_finding_sections` — `src/quality/error_sites/report.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:134` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:175` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:176` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_quality_summary` — `src/quality/error_sites/report.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_error_sites_partitioned_csv` — `src/quality/error_sites/report.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:246` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:261` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:262` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:267` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:268` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:284` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_errors_checklist` — `src/quality/error_sites/report.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_partitioned_sections` — `src/quality/error_sites/report.rs:328` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:341` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:345` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:346` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:351` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:352` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:359` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:363` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:365` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:371` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:372` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_error_sites_partition_summary` — `src/quality/error_sites/report.rs:378` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_csv` — `src/quality/error_sites/report.rs:390` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:438` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:448` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:449` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:454` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:455` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:473` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:476` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:486` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_checklist` — `src/quality/error_sites/report.rs:489` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:501` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:505` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:506` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:511` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:512` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:518` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:522` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:530` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:531` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::error_sites::report::write_foreign_error_types_summary` — `src/quality/error_sites/report.rs:537` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::scan::scan_rust_file` — `src/quality/error_sites/scan.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:435` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::scan::write_error_sites_scan_cache` — `src/quality/error_sites/scan.rs:438` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:448` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::error_sites::scan::write_error_sites_partition_cache` — `src/quality/error_sites/scan.rs:451` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::panics::report::write_panics_csv` — `src/quality/panics/report.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_checklist` — `src/quality/panics/report.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_finding_sections` — `src/quality/panics/report.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:111` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:112` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::panics::report::write_panics_quality_summary` — `src/quality/panics/report.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::panics::scan::scan_rust_file` — `src/quality/panics/scan.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:321` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::panics::scan::write_panics_scan_cache` — `src/quality/panics/scan.rs:324` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::report::write_tracing_instrument_csv` — `src/quality/report.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_instrument_checklist` — `src/quality/report.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::report::write_gap_sections` — `src/quality/report.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_gap_sections` — `src/quality/report.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_gap_sections` — `src/quality/report.rs:103` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_gap_sections` — `src/quality/report.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:134` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:146` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:152` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:158` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:159` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `quality::report::write_tracing_quality_summary` — `src/quality/report.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `quality::scan::scan_rust_file` — `src/quality/scan.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…)`
- [ ] `quality::targets::write_scan_cache` — `src/quality/targets.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `quality::targets::write_scan_cache` — `src/quality/targets.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `report::checklist::write_impl_checklist_md` — `src/report/checklist.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::checklist::write_impl_checklist_md` — `src/report/checklist.rs:300` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:336` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::checklist::write_shadow_checklist_md` — `src/report/checklist.rs:776` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `report::csv::write_impl_coverage_csv` — `src/report/csv.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::csv::write_shadow_csv` — `src/report/csv.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::csv::write_impl_gaps_csv` — `src/report/csv.rs:300` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::csv::write_shadow_gaps_csv` — `src/report/csv.rs:359` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `report::csv::write_trenchcoats_csv` — `src/report/csv.rs:410` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `skip_list::load_skip_map` — `src/skip_list.rs:38` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read(…)`
- [ ] `skip_list::load_method_skip_map` — `src/skip_list.rs:93` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read(…)`
- [ ] `summary::write_summary_md` — `src/summary.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `testing::collect_fixtures::write_rustdoc_crate_json` — `src/testing/collect_fixtures.rs:18` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`

#### `syn`

- [ ] `quality::antipatterns::scan::scan_rust_source` — `src/quality/antipatterns/scan.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::derives::scan::scan_rust_source` — `src/quality/derives/scan.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::error_chain::scan::scan_rust_source` — `src/quality/error_chain/scan.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::error_sites::scan::scan_rust_source` — `src/quality/error_sites/scan.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::panics::scan::scan_rust_source` — `src/quality/panics/scan.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`
- [ ] `quality::scan::scan_rust_source` — `src/quality/scan.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse_file(…)`

#### `tempfile`

- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `tempfile::tempdir(…)`
- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `tempfile::tempdir(…)`
- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `tempfile::tempdir(…)`
- [ ] `testing::fixtures::PipelineFixture::new` — `src/testing/fixtures.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `tempfile::tempdir(…)`

## `elicit_egui`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `accesskit_bridge::bounds_to_size` — `src/accesskit_bridge.rs:2347` — `ERROR-SITE-QUESTION-MARK` — source `node.bounds(…)`
- [ ] `accesskit_bridge::parse_kv_coords_egui` — `src/accesskit_bridge.rs:2849` — `ERROR-SITE-QUESTION-MARK` — source `part.split_once(…)`
- [ ] `accesskit_bridge::parse_kv_coords_egui` — `src/accesskit_bridge.rs:2850` — `ERROR-SITE-QUESTION-MARK` — source `v.trim(…).parse(…).ok(…)`
- [ ] `accesskit_bridge::node_json_rich_text` — `src/accesskit_bridge.rs:2906` — `ERROR-SITE-QUESTION-MARK` — source `node.class_name(…)`
- [ ] `egui_accesskit_convert::tree_update_to_ui_node` — `src/egui_accesskit_convert.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `update.tree.as_ref(…)`
- [ ] `render_context::GpuPixelContext::colors_at` — `src/render_context.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `self.sample_pixel(…)`
- [ ] `runtime::context_create` — `src/runtime.rs:146` — `ERROR-SITE-MAP-ERR` — source `ctx.sessions.lock(…)`
- [ ] `runtime::context_destroy` — `src/runtime.rs:181` — `ERROR-SITE-MAP-ERR` — source `ctx.sessions.lock(…)`
- [ ] `runtime::context_list` — `src/runtime.rs:216` — `ERROR-SITE-MAP-ERR` — source `ctx.sessions.lock(…)`
- [ ] `runtime::context_run_frame` — `src/runtime.rs:257` — `ERROR-SITE-MAP-ERR` — source `ctx.sessions.lock(…)`
- [ ] `runtime::context_run_frame` — `src/runtime.rs:261` — `ERROR-SITE-QUESTION-MARK` — source `sessions.get(…).cloned(…).ok_or_else(…)`
- [ ] `runtime::context_apply_style` — `src/runtime.rs:339` — `ERROR-SITE-MAP-ERR` — source `ctx.sessions.lock(…)`
- [ ] `runtime::context_apply_style` — `src/runtime.rs:343` — `ERROR-SITE-QUESTION-MARK` — source `sessions.get(…).cloned(…).ok_or_else(…)`
- [ ] `runtime::parse_uuid` — `src/runtime.rs:1112` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `winit_plugin::parse_id` — `src/winit_plugin.rs:198` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `winit_plugin::set_size` — `src/winit_plugin.rs:688` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`

#### `opaque`

- [ ] `winit_plugin::set_title` — `src/winit_plugin.rs:664` — `ERROR-SITE-OK-OR` — source `….get_mut(…)`
- [ ] `winit_plugin::set_title` — `src/winit_plugin.rs:664` — `ERROR-SITE-QUESTION-MARK` — source `….get_mut(…).ok_or_else(…)`
- [ ] `winit_plugin::set_renderer` — `src/winit_plugin.rs:708` — `ERROR-SITE-OK-OR` — source `….get_mut(…)`
- [ ] `winit_plugin::set_renderer` — `src/winit_plugin.rs:708` — `ERROR-SITE-QUESTION-MARK` — source `….get_mut(…).ok_or_else(…)`
- [ ] `winit_plugin::set_theme` — `src/winit_plugin.rs:731` — `ERROR-SITE-OK-OR` — source `….get_mut(…)`
- [ ] `winit_plugin::set_theme` — `src/winit_plugin.rs:731` — `ERROR-SITE-QUESTION-MARK` — source `….get_mut(…).ok_or_else(…)`
- [ ] `winit_plugin::set_vsync` — `src/winit_plugin.rs:755` — `ERROR-SITE-OK-OR` — source `….get_mut(…)`
- [ ] `winit_plugin::set_vsync` — `src/winit_plugin.rs:755` — `ERROR-SITE-QUESTION-MARK` — source `….get_mut(…).ok_or_else(…)`
- [ ] `winit_plugin::set_decorations` — `src/winit_plugin.rs:779` — `ERROR-SITE-OK-OR` — source `….get_mut(…)`
- [ ] `winit_plugin::set_decorations` — `src/winit_plugin.rs:779` — `ERROR-SITE-QUESTION-MARK` — source `….get_mut(…).ok_or_else(…)`
- [ ] `winit_plugin::set_resizable` — `src/winit_plugin.rs:802` — `ERROR-SITE-OK-OR` — source `….get_mut(…)`
- [ ] `winit_plugin::set_resizable` — `src/winit_plugin.rs:802` — `ERROR-SITE-QUESTION-MARK` — source `….get_mut(…).ok_or_else(…)`
- [ ] `winit_plugin::describe` — `src/winit_plugin.rs:825` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `winit_plugin::describe` — `src/winit_plugin.rs:825` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `winit_plugin::emit` — `src/winit_plugin.rs:843` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `winit_plugin::emit` — `src/winit_plugin.rs:843` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`

### ERROR-ORIGIN-OTHER

#### `elicitation`

- [ ] `winit_plugin::EguiWinitPlugin::invoke_tool` — `src/winit_plugin.rs:896` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `winit_plugin::EguiWinitPlugin::call_tool` — `src/winit_plugin.rs:942` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `serde_json`

- [ ] `container_tools::container_result` — `src/container_tools.rs:21` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `fragment_tools::code_result` — `src/fragment_tools.rs:20` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `fragment_tools::egui_fragment_native_app` — `src/fragment_tools.rs:135` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `input_tools::input_result` — `src/input_tools.rs:95` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `layout_tools::layout_result` — `src/layout_tools.rs:20` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `menu_tools::menu_result` — `src/menu_tools.rs:112` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `response_tools::query_result` — `src/response_tools.rs:109` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `runtime::context_list` — `src/runtime.rs:224` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `runtime::context_run_frame` — `src/runtime.rs:306` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `style_tools::style_result` — `src/style_tools.rs:307` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `widget_tools::widget_result` — `src/widget_tools.rs:24` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `winit_plugin::json_result` — `src/winit_plugin.rs:203` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string_pretty(…)`

#### `std`

- [ ] `accesskit_bridge::EguiBackend::bridge_image` — `src/accesskit_bridge.rs:1162` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read(…)`

## `elicit_geo`

### ERROR-ORIGIN-OTHER

#### `serde_json`

- [ ] `workflow::boolean_ops_plugin::wrap_multipolygon` — `src/workflow/boolean_ops_plugin.rs:105` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)`
- [ ] `workflow::calculations_plugin::polygon_centroid` — `src/workflow/calculations_plugin.rs:112` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::calculations_plugin::linestring_centroid` — `src/workflow/calculations_plugin.rs:134` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::calculations_plugin::multipoint_centroid` — `src/workflow/calculations_plugin.rs:156` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::calculations_plugin::multipolygon_centroid` — `src/workflow/calculations_plugin.rs:179` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::calculations_plugin::polygon_bounding_rect` — `src/workflow/calculations_plugin.rs:201` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::calculations_plugin::linestring_bounding_rect` — `src/workflow/calculations_plugin.rs:225` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::calculations_plugin::multipoint_bounding_rect` — `src/workflow/calculations_plugin.rs:249` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::workflow_plugin::line_interpolate_point` — `src/workflow/workflow_plugin.rs:168` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::workflow_plugin::polygon_interior_point` — `src/workflow/workflow_plugin.rs:306` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`

## `elicit_geojson`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `workflow::document_plugin::geojson_from_str` — `src/workflow/document_plugin.rs:63` — `ERROR-SITE-MAP-ERR` — source `p.geojson.parse(…)`
- [ ] `workflow::document_plugin::geojson_to_string_pretty` — `src/workflow/document_plugin.rs:107` — `ERROR-SITE-MAP-ERR` — source `p.geojson.to_string_pretty(…)`

### ERROR-ORIGIN-OTHER

#### `Feature`

- [ ] `workflow::feature_plugin::feature_from_json_value` — `src/workflow/feature_plugin.rs:150` — `ERROR-SITE-MAP-ERR` — source `Feature::from_json_value(…)`

#### `FeatureCollection`

- [ ] `workflow::feature_plugin::feature_collection_from_json_value` — `src/workflow/feature_plugin.rs:165` — `ERROR-SITE-MAP-ERR` — source `FeatureCollection::from_json_value(…)`

#### `GeoJson`

- [ ] `workflow::document_plugin::geojson_from_json_value` — `src/workflow/document_plugin.rs:80` — `ERROR-SITE-MAP-ERR` — source `GeoJson::from_json_value(…)`

#### `Geometry`

- [ ] `workflow::geometry_plugin::geometry_from_json_value` — `src/workflow/geometry_plugin.rs:221` — `ERROR-SITE-MAP-ERR` — source `Geometry::from_json_value(…)`

#### `Value`

- [ ] `workflow::geometry_plugin::value_from_json_value` — `src/workflow/geometry_plugin.rs:236` — `ERROR-SITE-MAP-ERR` — source `Value::from_json_value(…)`

#### `elicit_geo_types`

- [ ] `workflow::conversion_plugin::geo_geometry_from_geojson` — `src/workflow/conversion_plugin.rs:126` — `ERROR-SITE-MAP-ERR` — source `elicit_geo_types::Geometry::try_from(…)`
- [ ] `workflow::conversion_plugin::geo_geometry_from_geometry` — `src/workflow/conversion_plugin.rs:141` — `ERROR-SITE-MAP-ERR` — source `elicit_geo_types::Geometry::try_from(…)`
- [ ] `workflow::conversion_plugin::geo_geometry_from_value` — `src/workflow/conversion_plugin.rs:156` — `ERROR-SITE-MAP-ERR` — source `elicit_geo_types::Geometry::try_from(…)`
- [ ] `workflow::conversion_plugin::geo_geometry_from_feature` — `src/workflow/conversion_plugin.rs:171` — `ERROR-SITE-MAP-ERR` — source `elicit_geo_types::Geometry::try_from(…)`
- [ ] `workflow::conversion_plugin::geo_geometry_from_feature_collection` — `src/workflow/conversion_plugin.rs:186` — `ERROR-SITE-MAP-ERR` — source `elicit_geo_types::Geometry::try_from(…)`

#### `geo_types`

- [ ] `feature::Geometry::try_from` — `src/feature.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `geo_types::Geometry::try_from(…)`
- [ ] `feature_collection::Geometry::try_from` — `src/feature_collection.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `geo_types::Geometry::try_from(…)`
- [ ] `geojson::Geometry::try_from` — `src/geojson.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `geo_types::Geometry::try_from(…)`
- [ ] `geometry::Geometry::try_from` — `src/geometry.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `geo_types::Geometry::try_from(…)`
- [ ] `geometry_value::Geometry::try_from` — `src/geometry_value.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `geo_types::Geometry::try_from(…)`

#### `geojson`

- [ ] `geojson::GeoJson::to_string_pretty` — `src/geojson.rs:108` — `ERROR-SITE-MAP-ERR` — source `geojson::GeoJson::from(…).to_string_pretty(…)`

#### `helpers`

- [ ] `workflow::feature_plugin::id_number` — `src/workflow/feature_plugin.rs:205` — `ERROR-SITE-MAP-ERR` — source `helpers::json_number(…)`

#### `serde_json`

- [ ] `feature::Feature::from_json_object` — `src/feature.rs:34` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `feature::Feature::from_json_value` — `src/feature.rs:42` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `feature_collection::FeatureCollection::from_json_object` — `src/feature_collection.rs:42` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `feature_collection::FeatureCollection::from_json_value` — `src/feature_collection.rs:50` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `geojson::GeoJson::from_json_object` — `src/geojson.rs:77` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `geojson::GeoJson::from_json_value` — `src/geojson.rs:85` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `geometry::Geometry::from_json_object` — `src/geometry.rs:41` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `geometry::Geometry::from_json_value` — `src/geometry.rs:49` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `geometry_value::Value::deserialize` — `src/geometry_value.rs:23` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `geometry_value::Value::deserialize` — `src/geometry_value.rs:24` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `geometry_value::Value::from_json_object` — `src/geometry_value.rs:138` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `geometry_value::Value::from_json_value` — `src/geometry_value.rs:146` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`
- [ ] `helpers::json_number` — `src/helpers.rs:56` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `id::Id::deserialize` — `src/id.rs:19` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`

## `elicit_georaster`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `reader::GeoTiffReader::open` — `src/reader.rs:151` — `ERROR-SITE-MAP-ERR` — source `src.read_to_end(…)`
- [ ] `reader::GeoTiffReader::seek_to_image` — `src/reader.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `reader.seek_to_image(…)`
- [ ] `reader::GeoTiffReader::select_raster_band` — `src/reader.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `reader.select_raster_band(…)`
- [ ] `reader::GeoTiffReader::build_reader_from_snapshot` — `src/reader.rs:309` — `ERROR-SITE-QUESTION-MARK` — source `reader.seek_to_image(…)`
- [ ] `reader::GeoTiffReader::build_reader_from_snapshot` — `src/reader.rs:312` — `ERROR-SITE-QUESTION-MARK` — source `reader.select_raster_band(…)`
- [ ] `workflow::reader_plugin::reader_seek_to_image` — `src/workflow/reader_plugin.rs:147` — `ERROR-SITE-MAP-ERR` — source `reader.seek_to_image(…)`
- [ ] `workflow::reader_plugin::reader_select_raster_band` — `src/workflow/reader_plugin.rs:164` — `ERROR-SITE-MAP-ERR` — source `reader.select_raster_band(…)`

#### `opaque`

- [ ] `reader::GeoTiffReader::elicit` — `src/reader.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `…`

### ERROR-ORIGIN-OTHER

#### `GeoTiffReader`

- [ ] `workflow::reader_plugin::reader_open_bytes` — `src/workflow/reader_plugin.rs:94` — `ERROR-SITE-MAP-ERR` — source `GeoTiffReader::from_bytes(…)`
- [ ] `workflow::reader_plugin::reader_open_path` — `src/workflow/reader_plugin.rs:109` — `ERROR-SITE-MAP-ERR` — source `GeoTiffReader::from_path(…)`

#### `GeoTiffReaderSnapshot`

- [ ] `reader::GeoTiffReader::deserialize` — `src/reader.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `GeoTiffReaderSnapshot::deserialize(…)`

#### `Self`

- [ ] `reader::GeoTiffReader::deserialize` — `src/reader.rs:55` — `ERROR-SITE-MAP-ERR` — source `Self::from_snapshot(…)`
- [ ] `reader::GeoTiffReader::elicit` — `src/reader.rs:80` — `ERROR-SITE-MAP-ERR` — source `Self::from_snapshot(…)`
- [ ] `reader::GeoTiffReader::from_path` — `src/reader.rs:170` — `ERROR-SITE-MAP-ERR` — source `Self::from_bytes(…)`
- [ ] `reader::GeoTiffReader::seek_to_image` — `src/reader.rs:194` — `ERROR-SITE-QUESTION-MARK` — source `Self::build_reader_from_snapshot(…)`
- [ ] `reader::GeoTiffReader::select_raster_band` — `src/reader.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `Self::build_reader_from_snapshot(…)`
- [ ] `reader::GeoTiffReader::from_snapshot` — `src/reader.rs:279` — `ERROR-SITE-QUESTION-MARK` — source `Self::build_reader_from_snapshot(…)`

#### `georaster`

- [ ] `reader::GeoTiffReader::from_bytes` — `src/reader.rs:158` — `ERROR-SITE-QUESTION-MARK` — source `georaster::geotiff::GeoTiffReader::open(…)`
- [ ] `reader::GeoTiffReader::build_reader_from_snapshot` — `src/reader.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `georaster::geotiff::GeoTiffReader::open(…)`

#### `std`

- [ ] `reader::GeoTiffReader::from_path` — `src/reader.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read(…)`

## `elicit_jiff`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `workflow::UnvalidatedTimestampStr::parse` — `src/workflow.rs:136` — `ERROR-SITE-MAP-ERR` — source `self.src.parse(…).map(…)`
- [ ] `workflow::UnvalidatedZonedStr::parse` — `src/workflow.rs:176` — `ERROR-SITE-MAP-ERR` — source `self.src.parse(…).map(…)`
- [ ] `workflow::ParsedZoned::convert_tz` — `src/workflow.rs:195` — `ERROR-SITE-MATCH-ERR` — source `self.inner.in_tz(…)`
- [ ] `workflow::parse_ts` — `src/workflow.rs:253` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `workflow::assert_future` — `src/workflow.rs:353` — `ERROR-SITE-MATCH-ERR` — source `parsed.assert_future(…)`
- [ ] `workflow::convert_tz` — `src/workflow.rs:380` — `ERROR-SITE-MATCH-ERR` — source `parsed.convert_tz(…)`

### ERROR-ORIGIN-OTHER

#### `UnvalidatedTimestampStr`

- [ ] `workflow::parse_timestamp` — `src/workflow.rs:285` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedTimestampStr::new(…).parse(…)`
- [ ] `workflow::assert_future` — `src/workflow.rs:349` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedTimestampStr::new(…).parse(…)`

#### `UnvalidatedZonedStr`

- [ ] `workflow::parse_zoned` — `src/workflow.rs:313` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedZonedStr::new(…).parse(…)`
- [ ] `workflow::convert_tz` — `src/workflow.rs:376` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedZonedStr::new(…).parse(…)`

## `elicit_leptos`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `axum_ssr::parse_id` — `src/axum_ssr.rs:253` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `axum_ssr::add_route` — `src/axum_ssr.rs:621` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `axum_ssr::add_response_header` — `src/axum_ssr.rs:647` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `axum_ssr::set_server_fn_route` — `src/axum_ssr.rs:672` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `axum_ssr::set_static_handler` — `src/axum_ssr.rs:695` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `axum_ssr::set_pkg_dir` — `src/axum_ssr.rs:717` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `axum_ssr::describe_config` — `src/axum_ssr.rs:738` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `axum_ssr::emit_config_tool` — `src/axum_ssr.rs:761` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `axum_ssr::set_pkg_name` — `src/axum_ssr.rs:783` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `axum_ssr::set_app_title` — `src/axum_ssr.rs:805` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `axum_ssr::set_client_mode` — `src/axum_ssr.rs:829` — `ERROR-SITE-QUESTION-MARK` — source `items.get_mut(…).ok_or_else(…)`
- [ ] `axum_ssr::emit_client_tool` — `src/axum_ssr.rs:853` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `axum_ssr::emit_index_html_tool` — `src/axum_ssr.rs:875` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `axum_ssr::emit_client_cargo_toml_tool` — `src/axum_ssr.rs:898` — `ERROR-SITE-QUESTION-MARK` — source `items.get(…).ok_or_else(…)`
- [ ] `bridge::from_config_impl` — `src/bridge.rs:282` — `ERROR-SITE-MAP-ERR` — source `p.config_id.parse(…)`
- [ ] `code::component_new` — `src/code.rs:640` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_add_prop` — `src/code.rs:653` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::component_add_prop` — `src/code.rs:655` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_add_prop` — `src/code.rs:659` — `ERROR-SITE-QUESTION-MARK` — source `comps.get_mut(…).ok_or_else(…)`
- [ ] `code::component_set_body` — `src/code.rs:678` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::component_set_body` — `src/code.rs:680` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_set_body` — `src/code.rs:684` — `ERROR-SITE-QUESTION-MARK` — source `comps.get_mut(…).ok_or_else(…)`
- [ ] `code::component_set_island` — `src/code.rs:697` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::component_set_island` — `src/code.rs:699` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_set_island` — `src/code.rs:703` — `ERROR-SITE-QUESTION-MARK` — source `comps.get_mut(…).ok_or_else(…)`
- [ ] `code::component_get` — `src/code.rs:716` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::component_get` — `src/code.rs:718` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_get` — `src/code.rs:722` — `ERROR-SITE-QUESTION-MARK` — source `comps.get(…).ok_or_else(…)`
- [ ] `code::component_delete` — `src/code.rs:734` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::component_delete` — `src/code.rs:736` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_list` — `src/code.rs:747` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_emit` — `src/code.rs:771` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::component_emit` — `src/code.rs:773` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_emit` — `src/code.rs:777` — `ERROR-SITE-QUESTION-MARK` — source `comps.get(…).ok_or_else(…)`
- [ ] `code::component_file_emit` — `src/code.rs:812` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::component_file_emit` — `src/code.rs:814` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::component_file_emit` — `src/code.rs:818` — `ERROR-SITE-QUESTION-MARK` — source `comps.get(…).ok_or_else(…)`
- [ ] `code::server_fn_new` — `src/code.rs:998` — `ERROR-SITE-MAP-ERR` — source `ctx.server_fns.lock(…)`
- [ ] `code::server_fn_add_arg` — `src/code.rs:1011` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::server_fn_add_arg` — `src/code.rs:1013` — `ERROR-SITE-MAP-ERR` — source `ctx.server_fns.lock(…)`
- [ ] `code::server_fn_add_arg` — `src/code.rs:1017` — `ERROR-SITE-QUESTION-MARK` — source `fns.get_mut(…).ok_or_else(…)`
- [ ] `code::server_fn_get` — `src/code.rs:1030` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::server_fn_get` — `src/code.rs:1032` — `ERROR-SITE-MAP-ERR` — source `ctx.server_fns.lock(…)`
- [ ] `code::server_fn_get` — `src/code.rs:1036` — `ERROR-SITE-QUESTION-MARK` — source `fns.get(…).ok_or_else(…)`
- [ ] `code::server_fn_delete` — `src/code.rs:1054` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::server_fn_delete` — `src/code.rs:1056` — `ERROR-SITE-MAP-ERR` — source `ctx.server_fns.lock(…)`
- [ ] `code::server_fn_list` — `src/code.rs:1067` — `ERROR-SITE-MAP-ERR` — source `ctx.server_fns.lock(…)`
- [ ] `code::server_fn_emit` — `src/code.rs:1090` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::server_fn_emit` — `src/code.rs:1092` — `ERROR-SITE-MAP-ERR` — source `ctx.server_fns.lock(…)`
- [ ] `code::server_fn_emit` — `src/code.rs:1096` — `ERROR-SITE-QUESTION-MARK` — source `fns.get(…).ok_or_else(…)`
- [ ] `code::route_new` — `src/code.rs:1175` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `code::route_add_nested` — `src/code.rs:1191` — `ERROR-SITE-MAP-ERR` — source `p.parent_id.parse(…)`
- [ ] `code::route_add_nested` — `src/code.rs:1195` — `ERROR-SITE-MAP-ERR` — source `p.child_id.parse(…)`
- [ ] `code::route_add_nested` — `src/code.rs:1199` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `code::route_add_nested` — `src/code.rs:1206` — `ERROR-SITE-QUESTION-MARK` — source `routes.get_mut(…).ok_or_else(…)`
- [ ] `code::route_get` — `src/code.rs:1218` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::route_get` — `src/code.rs:1220` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `code::route_get` — `src/code.rs:1224` — `ERROR-SITE-QUESTION-MARK` — source `routes.get(…).ok_or_else(…)`
- [ ] `code::route_delete` — `src/code.rs:1241` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::route_delete` — `src/code.rs:1243` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `code::route_list` — `src/code.rs:1254` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `code::router_emit` — `src/code.rs:1276` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `code::router_emit` — `src/code.rs:1282` — `ERROR-SITE-MAP-ERR` — source `id_str.parse(…)`
- [ ] `code::route_emit` — `src/code.rs:1302` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::route_emit` — `src/code.rs:1304` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `code::route_emit` — `src/code.rs:1308` — `ERROR-SITE-QUESTION-MARK` — source `routes.get(…).ok_or_else(…)`
- [ ] `code::app_new` — `src/code.rs:1404` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_add_component` — `src/code.rs:1416` — `ERROR-SITE-MAP-ERR` — source `p.app_id.parse(…)`
- [ ] `code::app_add_component` — `src/code.rs:1420` — `ERROR-SITE-MAP-ERR` — source `p.component_id.parse(…)`
- [ ] `code::app_add_component` — `src/code.rs:1424` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_add_component` — `src/code.rs:1428` — `ERROR-SITE-QUESTION-MARK` — source `apps.get_mut(…).ok_or_else(…)`
- [ ] `code::app_add_route` — `src/code.rs:1440` — `ERROR-SITE-MAP-ERR` — source `p.app_id.parse(…)`
- [ ] `code::app_add_route` — `src/code.rs:1444` — `ERROR-SITE-MAP-ERR` — source `p.route_id.parse(…)`
- [ ] `code::app_add_route` — `src/code.rs:1448` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_add_route` — `src/code.rs:1452` — `ERROR-SITE-QUESTION-MARK` — source `apps.get_mut(…).ok_or_else(…)`
- [ ] `code::app_get` — `src/code.rs:1462` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::app_get` — `src/code.rs:1464` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_get` — `src/code.rs:1468` — `ERROR-SITE-QUESTION-MARK` — source `apps.get(…).ok_or_else(…)`
- [ ] `code::app_delete` — `src/code.rs:1483` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `code::app_delete` — `src/code.rs:1485` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_list` — `src/code.rs:1496` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_emit_component` — `src/code.rs:1519` — `ERROR-SITE-MAP-ERR` — source `p.app_id.parse(…)`
- [ ] `code::app_emit_component` — `src/code.rs:1523` — `ERROR-SITE-MAP-ERR` — source `p.component_id.parse(…)`
- [ ] `code::app_emit_component` — `src/code.rs:1528` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_emit_component` — `src/code.rs:1532` — `ERROR-SITE-QUESTION-MARK` — source `apps.get(…).ok_or_else(…)`
- [ ] `code::app_emit_component` — `src/code.rs:1539` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::app_emit_component` — `src/code.rs:1543` — `ERROR-SITE-QUESTION-MARK` — source `comps.get(…).ok_or_else(…)`
- [ ] `code::app_emit_main_rs` — `src/code.rs:1554` — `ERROR-SITE-MAP-ERR` — source `p.app_id.parse(…)`
- [ ] `code::app_emit_main_rs` — `src/code.rs:1558` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_emit_main_rs` — `src/code.rs:1562` — `ERROR-SITE-QUESTION-MARK` — source `apps.get(…).ok_or_else(…)`
- [ ] `code::app_emit_lib_rs` — `src/code.rs:1582` — `ERROR-SITE-MAP-ERR` — source `p.app_id.parse(…)`
- [ ] `code::app_emit_lib_rs` — `src/code.rs:1586` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_emit_lib_rs` — `src/code.rs:1590` — `ERROR-SITE-QUESTION-MARK` — source `apps.get(…).ok_or_else(…)`
- [ ] `code::app_emit_lib_rs` — `src/code.rs:1597` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::app_emit_lib_rs` — `src/code.rs:1601` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `code::app_emit_all` — `src/code.rs:1665` — `ERROR-SITE-MAP-ERR` — source `p.app_id.parse(…)`
- [ ] `code::app_emit_all` — `src/code.rs:1671` — `ERROR-SITE-MAP-ERR` — source `ctx.apps.lock(…)`
- [ ] `code::app_emit_all` — `src/code.rs:1675` — `ERROR-SITE-QUESTION-MARK` — source `apps.get(…).ok_or_else(…)`
- [ ] `code::app_emit_all` — `src/code.rs:1686` — `ERROR-SITE-MAP-ERR` — source `ctx.components.lock(…)`
- [ ] `code::app_emit_all` — `src/code.rs:1690` — `ERROR-SITE-MAP-ERR` — source `ctx.routes.lock(…)`
- [ ] `leptos_accesskit_convert::render_node` — `src/leptos_accesskit_convert.rs:1228` — `ERROR-SITE-QUESTION-MARK` — source `it.next(…)`
- [ ] `leptos_accesskit_convert::render_node` — `src/leptos_accesskit_convert.rs:1228` — `ERROR-SITE-QUESTION-MARK` — source `it.next(…)`
- [ ] `leptos_accesskit_convert::desc_attrs_str` — `src/leptos_accesskit_convert.rs:1723` — `ERROR-SITE-QUESTION-MARK` — source `part.split_once(…)`
- [ ] `leptos_accesskit_convert::parse_kv_coords` — `src/leptos_accesskit_convert.rs:1794` — `ERROR-SITE-QUESTION-MARK` — source `part.split_once(…)`
- [ ] `leptos_accesskit_convert::parse_kv_coords` — `src/leptos_accesskit_convert.rs:1795` — `ERROR-SITE-QUESTION-MARK` — source `v.trim(…).parse(…).ok(…)`
- [ ] `leptos_accesskit_convert::node_json_rich_text` — `src/leptos_accesskit_convert.rs:1807` — `ERROR-SITE-QUESTION-MARK` — source `node.class_name(…)`
- [ ] `reactive::signal_new` — `src/reactive.rs:225` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::signal_get` — `src/reactive.rs:238` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::signal_get` — `src/reactive.rs:240` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::signal_get` — `src/reactive.rs:244` — `ERROR-SITE-QUESTION-MARK` — source `signals.get(…).ok_or_else(…)`
- [ ] `reactive::signal_set` — `src/reactive.rs:256` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::signal_set` — `src/reactive.rs:258` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::signal_set` — `src/reactive.rs:262` — `ERROR-SITE-QUESTION-MARK` — source `signals.get_mut(…).ok_or_else(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:277` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:279` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:283` — `ERROR-SITE-QUESTION-MARK` — source `signals.get_mut(…).ok_or_else(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:302` — `ERROR-SITE-QUESTION-MARK` — source `entry.value.as_str(…).ok_or_else(…)`
- [ ] `reactive::signal_describe` — `src/reactive.rs:343` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::signal_describe` — `src/reactive.rs:345` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::signal_describe` — `src/reactive.rs:349` — `ERROR-SITE-QUESTION-MARK` — source `signals.get(…).ok_or_else(…)`
- [ ] `reactive::signal_list` — `src/reactive.rs:362` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::signal_delete` — `src/reactive.rs:385` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::signal_delete` — `src/reactive.rs:387` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::signal_track` — `src/reactive.rs:402` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::signal_track` — `src/reactive.rs:404` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::signal_track` — `src/reactive.rs:408` — `ERROR-SITE-QUESTION-MARK` — source `signals.get(…).ok_or_else(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:418` — `ERROR-SITE-QUESTION-MARK` — source `signals.get(…).ok_or_else(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:423` — `ERROR-SITE-QUESTION-MARK` — source `src.value.as_str(…).ok_or_else(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:430` — `ERROR-SITE-QUESTION-MARK` — source `src.value.as_str(…).ok_or_else(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:437` — `ERROR-SITE-QUESTION-MARK` — source `src.value.as_f64(…).ok_or_else(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:444` — `ERROR-SITE-QUESTION-MARK` — source `src.value.as_str(…).ok_or_else(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:448` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:472` — `ERROR-SITE-QUESTION-MARK` — source `src.value.as_f64(…).ok_or_else(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:479` — `ERROR-SITE-QUESTION-MARK` — source `src.value.as_bool(…).ok_or_else(…)`
- [ ] `reactive::memo_new` — `src/reactive.rs:494` — `ERROR-SITE-MAP-ERR` — source `p.source_id.parse(…)`
- [ ] `reactive::memo_new` — `src/reactive.rs:499` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::memo_new` — `src/reactive.rs:516` — `ERROR-SITE-MAP-ERR` — source `ctx.memos.lock(…)`
- [ ] `reactive::memo_get` — `src/reactive.rs:529` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::memo_get` — `src/reactive.rs:532` — `ERROR-SITE-MAP-ERR` — source `ctx.memos.lock(…)`
- [ ] `reactive::memo_get` — `src/reactive.rs:536` — `ERROR-SITE-QUESTION-MARK` — source `memos.get(…).ok_or_else(…)`
- [ ] `reactive::memo_get` — `src/reactive.rs:541` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::memo_list` — `src/reactive.rs:552` — `ERROR-SITE-MAP-ERR` — source `ctx.memos.lock(…)`
- [ ] `reactive::memo_list` — `src/reactive.rs:558` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::memo_delete` — `src/reactive.rs:584` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::memo_delete` — `src/reactive.rs:586` — `ERROR-SITE-MAP-ERR` — source `ctx.memos.lock(…)`
- [ ] `reactive::ctx_provide` — `src/reactive.rs:600` — `ERROR-SITE-MAP-ERR` — source `ctx.ctx_map.lock(…)`
- [ ] `reactive::ctx_get` — `src/reactive.rs:612` — `ERROR-SITE-MAP-ERR` — source `ctx.ctx_map.lock(…)`
- [ ] `reactive::ctx_list` — `src/reactive.rs:622` — `ERROR-SITE-MAP-ERR` — source `ctx.ctx_map.lock(…)`
- [ ] `reactive::ctx_remove` — `src/reactive.rs:638` — `ERROR-SITE-MAP-ERR` — source `ctx.ctx_map.lock(…)`
- [ ] `reactive::action_new` — `src/reactive.rs:659` — `ERROR-SITE-MAP-ERR` — source `ctx.actions.lock(…)`
- [ ] `reactive::action_dispatch` — `src/reactive.rs:672` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::action_dispatch` — `src/reactive.rs:674` — `ERROR-SITE-MAP-ERR` — source `ctx.actions.lock(…)`
- [ ] `reactive::action_dispatch` — `src/reactive.rs:678` — `ERROR-SITE-QUESTION-MARK` — source `actions.get_mut(…).ok_or_else(…)`
- [ ] `reactive::action_resolve` — `src/reactive.rs:692` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `reactive::action_resolve` — `src/reactive.rs:694` — `ERROR-SITE-MAP-ERR` — source `ctx.actions.lock(…)`
- [ ] `reactive::action_resolve` — `src/reactive.rs:698` — `ERROR-SITE-QUESTION-MARK` — source `actions.get_mut(…).ok_or_else(…)`
- [ ] `reactive::action_list` — `src/reactive.rs:708` — `ERROR-SITE-MAP-ERR` — source `ctx.actions.lock(…)`
- [ ] `reactive::owner_reset` — `src/reactive.rs:727` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::owner_reset` — `src/reactive.rs:731` — `ERROR-SITE-MAP-ERR` — source `ctx.memos.lock(…)`
- [ ] `reactive::owner_reset` — `src/reactive.rs:735` — `ERROR-SITE-MAP-ERR` — source `ctx.actions.lock(…)`
- [ ] `reactive::owner_reset` — `src/reactive.rs:739` — `ERROR-SITE-MAP-ERR` — source `ctx.ctx_map.lock(…)`
- [ ] `reactive::owner_status` — `src/reactive.rs:748` — `ERROR-SITE-MAP-ERR` — source `ctx.signals.lock(…)`
- [ ] `reactive::owner_status` — `src/reactive.rs:753` — `ERROR-SITE-MAP-ERR` — source `ctx.memos.lock(…)`
- [ ] `reactive::owner_status` — `src/reactive.rs:758` — `ERROR-SITE-MAP-ERR` — source `ctx.actions.lock(…)`
- [ ] `reactive::owner_status` — `src/reactive.rs:763` — `ERROR-SITE-MAP-ERR` — source `ctx.ctx_map.lock(…)`
- [ ] `render_context::parse_rgb` — `src/render_context.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `parts.next(…)`
- [ ] `render_context::parse_rgb` — `src/render_context.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `parts.next(…)?.trim(…).parse(…).ok(…)`
- [ ] `render_context::channel_u8` — `src/render_context.rs:217` — `ERROR-SITE-QUESTION-MARK` — source `s?.trim(…).parse(…).ok(…)`
- [ ] `renderer::inject_data_attr` — `src/renderer.rs:2391` — `ERROR-SITE-QUESTION-MARK` — source `html.find(…)`
- [ ] `renderer::inject_data_attr` — `src/renderer.rs:2393` — `ERROR-SITE-QUESTION-MARK` — source `rest.find(…)`

#### `opaque`

- [ ] `bridge::build_axum_descriptor` — `src/bridge.rs:89` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `bridge::build_axum_descriptor` — `src/bridge.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `bridge::from_config_impl` — `src/bridge.rs:304` — `ERROR-SITE-QUESTION-MARK` — source `…`

#### `unknown-return`

- [ ] `bridge::from_config_impl` — `src/bridge.rs:296` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `code::reactive_binding_emit` — `src/code.rs:945` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `code::route_add_nested` — `src/code.rs:1204` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `code::app_emit_component` — `src/code.rs:1536` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `code::catalog_template` — `src/code.rs:1958` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:291` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:298` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:316` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:326` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `reactive::signal_update` — `src/reactive.rs:329` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `reactive::compute_memo` — `src/reactive.rs:467` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `reactive::memo_new` — `src/reactive.rs:504` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`

### ERROR-ORIGIN-OTHER

#### `elicitation`

- [ ] `axum_ssr::LeptosAxumPlugin::invoke_tool` — `src/axum_ssr.rs:942` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `axum_ssr::LeptosAxumPlugin::call_tool` — `src/axum_ssr.rs:988` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `serde_json`

- [ ] `axum_ssr::json_result` — `src/axum_ssr.rs:242` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `bridge::LeptosAxumBridgePlugin::invoke_tool` — `src/bridge.rs:263` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `bridge::LeptosAxumBridgePlugin::call_tool` — `src/bridge.rs:338` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `code::ok_json` — `src/code.rs:32` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)`
- [ ] `code::parse_params` — `src/code.rs:45` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `reactive::ok_json` — `src/reactive.rs:27` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)`
- [ ] `reactive::parse_params` — `src/reactive.rs:40` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`

## `elicit_polars`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `backend::PolarsDbBackend::collect_table` — `src/backend.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `ctx.execute(…).ok(…)`
- [ ] `backend::df_to_db_rows` — `src/backend.rs:99` — `ERROR-SITE-MATCH-ERR` — source `s.get(…)`
- [ ] `backend::PolarsDbBackend::execute` — `src/backend.rs:162` — `ERROR-SITE-MAP-ERR` — source `ctx.execute(…)`
- [ ] `backend::PolarsDbBackend::query_rows` — `src/backend.rs:182` — `ERROR-SITE-MAP-ERR` — source `ctx.execute(…)`
- [ ] `backend::PolarsDbBackend::query_rows` — `src/backend.rs:185` — `ERROR-SITE-MAP-ERR` — source `lf.collect(…)`
- [ ] `backend::PolarsDbBackend::execute_in_transaction` — `src/backend.rs:228` — `ERROR-SITE-MAP-ERR` — source `ctx.execute(…)`
- [ ] `backend::PolarsDbBackend::inspect_table` — `src/backend.rs:305` — `ERROR-SITE-MAP-ERR` — source `ctx.execute(…)`
- [ ] `backend::PolarsDbBackend::inspect_table` — `src/backend.rs:308` — `ERROR-SITE-MAP-ERR` — source `lf.collect(…)`
- [ ] `backend::PolarsDbBackend::add_column` — `src/backend.rs:345` — `ERROR-SITE-MAP-ERR` — source `ctx.execute(…)`
- [ ] `backend::PolarsDbBackend::add_column` — `src/backend.rs:348` — `ERROR-SITE-MAP-ERR` — source `lf.collect(…)`
- [ ] `backend::PolarsDbBackend::add_column` — `src/backend.rs:354` — `ERROR-SITE-MAP-ERR` — source `df.with_column(…)`
- [ ] `backend::PolarsDbBackend::drop_column` — `src/backend.rs:374` — `ERROR-SITE-MAP-ERR` — source `ctx.execute(…)`
- [ ] `backend::PolarsDbBackend::drop_column` — `src/backend.rs:377` — `ERROR-SITE-MAP-ERR` — source `lf.collect(…)`
- [ ] `backend::PolarsDbBackend::drop_column` — `src/backend.rs:380` — `ERROR-SITE-MAP-ERR` — source `df.drop(…)`
- [ ] `backend::PolarsDbBackend::rename_table` — `src/backend.rs:401` — `ERROR-SITE-MAP-ERR` — source `ctx.execute(…)`
- [ ] `backend::PolarsDbBackend::rename_table` — `src/backend.rs:404` — `ERROR-SITE-MAP-ERR` — source `lf.collect(…)`
- [ ] `backend::PolarsDbBackend::truncate_table` — `src/backend.rs:425` — `ERROR-SITE-MAP-ERR` — source `ctx.execute(…)`
- [ ] `backend::PolarsDbBackend::truncate_table` — `src/backend.rs:428` — `ERROR-SITE-MAP-ERR` — source `lf.collect(…)`
- [ ] `dataframe::get_df` — `src/dataframe.rs:120` — `ERROR-SITE-MAP-ERR` — source `id_str.parse(…)`
- [ ] `dataframe::get_expr` — `src/dataframe.rs:132` — `ERROR-SITE-MAP-ERR` — source `id_str.parse(…)`
- [ ] `dataframe::df_select` — `src/dataframe.rs:526` — `ERROR-SITE-MAP-ERR` — source `df.lazy(…).select(…).collect(…)`
- [ ] `dataframe::df_filter` — `src/dataframe.rs:546` — `ERROR-SITE-MAP-ERR` — source `df.lazy(…).filter(…).collect(…)`
- [ ] `dataframe::df_with_columns` — `src/dataframe.rs:571` — `ERROR-SITE-MAP-ERR` — source `df.lazy(…).with_columns(…).collect(…)`
- [ ] `dataframe::df_sort` — `src/dataframe.rs:593` — `ERROR-SITE-MAP-ERR` — source `df.sort(…)`
- [ ] `dataframe::df_group_by_agg` — `src/dataframe.rs:621` — `ERROR-SITE-MAP-ERR` — source `df.lazy(…).group_by(…).agg(…).collect(…)`
- [ ] `dataframe::df_join` — `src/dataframe.rs:665` — `ERROR-SITE-MAP-ERR` — source `left.lazy(…).join(…).collect(…)`
- [ ] `dataframe::df_unique` — `src/dataframe.rs:688` — `ERROR-SITE-MAP-ERR` — source `df.unique_stable(…)`
- [ ] `dataframe::df_drop_nulls` — `src/dataframe.rs:710` — `ERROR-SITE-MAP-ERR` — source `df.drop_nulls(…)`
- [ ] `dataframe::df_rename_column` — `src/dataframe.rs:730` — `ERROR-SITE-MAP-ERR` — source `df.rename(…)`
- [ ] `dataframe::df_drop_column` — `src/dataframe.rs:751` — `ERROR-SITE-MAP-ERR` — source `df.drop(…)`
- [ ] `expr::get_pair` — `src/expr.rs:147` — `ERROR-SITE-MAP-ERR` — source `id_str.parse(…)`
- [ ] `pipeline::pipeline_add_step` — `src/pipeline.rs:350` — `ERROR-SITE-MAP-ERR` — source `p.pipeline_id.parse(…)`
- [ ] `pipeline::pipeline_add_step` — `src/pipeline.rs:357` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `pipeline::pipeline_remove_step` — `src/pipeline.rs:387` — `ERROR-SITE-MAP-ERR` — source `p.pipeline_id.parse(…)`
- [ ] `pipeline::pipeline_remove_step` — `src/pipeline.rs:391` — `ERROR-SITE-MAP-ERR` — source `p.step_id.parse(…)`
- [ ] `pipeline::pipeline_remove_step` — `src/pipeline.rs:396` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `pipeline::pipeline_clear` — `src/pipeline.rs:421` — `ERROR-SITE-MAP-ERR` — source `p.pipeline_id.parse(…)`
- [ ] `pipeline::pipeline_clear` — `src/pipeline.rs:426` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `pipeline::pipeline_describe` — `src/pipeline.rs:446` — `ERROR-SITE-MAP-ERR` — source `p.pipeline_id.parse(…)`
- [ ] `pipeline::pipeline_describe` — `src/pipeline.rs:451` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `pipeline::pipeline_emit_main` — `src/pipeline.rs:469` — `ERROR-SITE-MAP-ERR` — source `p.pipeline_id.parse(…)`
- [ ] `pipeline::pipeline_emit_main` — `src/pipeline.rs:474` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `sql::sql_register` — `src/sql.rs:179` — `ERROR-SITE-MAP-ERR` — source `p.ctx_id.parse(…)`
- [ ] `sql::sql_register` — `src/sql.rs:183` — `ERROR-SITE-MAP-ERR` — source `p.df_id.parse(…)`
- [ ] `sql::sql_register` — `src/sql.rs:190` — `ERROR-SITE-QUESTION-MARK` — source `dfs.get(…).cloned(…).ok_or_else(…)`
- [ ] `sql::sql_register` — `src/sql.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `contexts.get_mut(…).ok_or_else(…)`
- [ ] `sql::sql_execute` — `src/sql.rs:221` — `ERROR-SITE-MAP-ERR` — source `p.ctx_id.parse(…)`
- [ ] `sql::sql_execute` — `src/sql.rs:228` — `ERROR-SITE-QUESTION-MARK` — source `contexts.get_mut(…).ok_or_else(…)`
- [ ] `sql::sql_execute` — `src/sql.rs:231` — `ERROR-SITE-MAP-ERR` — source `sql_ctx.execute(…)`
- [ ] `sql::sql_describe` — `src/sql.rs:259` — `ERROR-SITE-MAP-ERR` — source `p.ctx_id.parse(…)`
- [ ] `sql::sql_describe` — `src/sql.rs:264` — `ERROR-SITE-QUESTION-MARK` — source `contexts.get(…).ok_or_else(…)`

#### `opaque`

- [ ] `dataframe::get_df` — `src/dataframe.rs:123` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `dataframe::get_expr` — `src/dataframe.rs:135` — `ERROR-SITE-OK-OR` — source `….get(…).map(…)`
- [ ] `dataframe::df_schema` — `src/dataframe.rs:444` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_shape` — `src/dataframe.rs:461` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_head` — `src/dataframe.rs:479` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_to_json_string` — `src/dataframe.rs:501` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_select` — `src/dataframe.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_filter` — `src/dataframe.rs:544` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_filter` — `src/dataframe.rs:545` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_with_columns` — `src/dataframe.rs:566` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_with_columns` — `src/dataframe.rs:569` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_sort` — `src/dataframe.rs:591` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_group_by_agg` — `src/dataframe.rs:615` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_group_by_agg` — `src/dataframe.rs:619` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_join` — `src/dataframe.rs:646` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_join` — `src/dataframe.rs:647` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_unique` — `src/dataframe.rs:686` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_drop_nulls` — `src/dataframe.rs:709` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_rename_column` — `src/dataframe.rs:729` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_drop_column` — `src/dataframe.rs:750` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_write_csv` — `src/dataframe.rs:770` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_write_parquet` — `src/dataframe.rs:791` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_write_json` — `src/dataframe.rs:814` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dataframe::df_write_ipc` — `src/dataframe.rs:838` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::get_pair` — `src/expr.rs:150` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `expr::expr_eq` — `src/expr.rs:709` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_eq` — `src/expr.rs:710` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_neq` — `src/expr.rs:726` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_neq` — `src/expr.rs:727` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_gt` — `src/expr.rs:743` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_gt` — `src/expr.rs:744` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_lt` — `src/expr.rs:760` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_lt` — `src/expr.rs:761` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_gte` — `src/expr.rs:777` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_gte` — `src/expr.rs:778` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_lte` — `src/expr.rs:794` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_lte` — `src/expr.rs:795` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_and` — `src/expr.rs:811` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_and` — `src/expr.rs:812` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_or` — `src/expr.rs:828` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_or` — `src/expr.rs:829` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_not` — `src/expr.rs:845` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_sum` — `src/expr.rs:861` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_mean` — `src/expr.rs:877` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_min` — `src/expr.rs:893` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_max` — `src/expr.rs:909` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_count` — `src/expr.rs:925` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_n_unique` — `src/expr.rs:944` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_median` — `src/expr.rs:963` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_std` — `src/expr.rs:979` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_var` — `src/expr.rs:1000` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_first_val` — `src/expr.rs:1024` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_last_val` — `src/expr.rs:1043` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_str_contains` — `src/expr.rs:1062` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_str_starts_with` — `src/expr.rs:1083` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_str_ends_with` — `src/expr.rs:1104` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_str_to_lowercase` — `src/expr.rs:1125` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_str_to_uppercase` — `src/expr.rs:1149` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_str_replace` — `src/expr.rs:1173` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_dt_year` — `src/expr.rs:1199` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_dt_month` — `src/expr.rs:1218` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_dt_day` — `src/expr.rs:1234` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_dt_hour` — `src/expr.rs:1253` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_alias` — `src/expr.rs:1269` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_cast` — `src/expr.rs:1286` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_fill_null_with_zero` — `src/expr.rs:1307` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_sort_expr` — `src/expr.rs:1331` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_is_null` — `src/expr.rs:1358` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_is_not_null` — `src/expr.rs:1377` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_describe` — `src/expr.rs:1401` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `expr::expr_emit` — `src/expr.rs:1424` — `ERROR-SITE-QUESTION-MARK` — source `…`

#### `unknown-return`

- [ ] `backend::PolarsDbBackend::commit` — `src/backend.rs:530` — `ERROR-SITE-RETURN-ERR` — source `DbError::new(…)`
- [ ] `backend::PolarsDbBackend::rollback` — `src/backend.rs:554` — `ERROR-SITE-RETURN-ERR` — source `DbError::new(…)`
- [ ] `dataframe::df_join` — `src/dataframe.rs:659` — `ERROR-SITE-RETURN-ERR` — source `json_err(…)`
- [ ] `pipeline::pipeline_remove_step` — `src/pipeline.rs:403` — `ERROR-SITE-RETURN-ERR` — source `json_err(…)`

### ERROR-ORIGIN-OTHER

#### `CsvWriter`

- [ ] `dataframe::df_write_csv` — `src/dataframe.rs:773` — `ERROR-SITE-MAP-ERR` — source `CsvWriter::new(…).finish(…)`

#### `IpcWriter`

- [ ] `dataframe::df_write_ipc` — `src/dataframe.rs:841` — `ERROR-SITE-MAP-ERR` — source `IpcWriter::new(…).finish(…)`

#### `JsonReader`

- [ ] `dataframe::df_read_json` — `src/dataframe.rs:408` — `ERROR-SITE-MAP-ERR` — source `JsonReader::new(…).finish(…)`
- [ ] `dataframe::df_from_json_string` — `src/dataframe.rs:428` — `ERROR-SITE-MAP-ERR` — source `JsonReader::new(…).finish(…)`

#### `JsonWriter`

- [ ] `dataframe::df_head` — `src/dataframe.rs:482` — `ERROR-SITE-MAP-ERR` — source `JsonWriter::new(…).with_json_format(…).finish(…)`
- [ ] `dataframe::df_to_json_string` — `src/dataframe.rs:508` — `ERROR-SITE-MAP-ERR` — source `JsonWriter::new(…).with_json_format(…).finish(…)`
- [ ] `dataframe::df_write_json` — `src/dataframe.rs:817` — `ERROR-SITE-MAP-ERR` — source `JsonWriter::new(…).with_json_format(…).finish(…)`

#### `LazyCsvReader`

- [ ] `dataframe::df_read_csv` — `src/dataframe.rs:364` — `ERROR-SITE-MAP-ERR` — source `LazyCsvReader::new(…).with_has_header(…).finish(…).and_then(…)`

#### `ParquetReader`

- [ ] `dataframe::df_read_parquet` — `src/dataframe.rs:388` — `ERROR-SITE-MAP-ERR` — source `ParquetReader::new(…).finish(…)`

#### `ParquetWriter`

- [ ] `dataframe::df_write_parquet` — `src/dataframe.rs:794` — `ERROR-SITE-MAP-ERR` — source `ParquetWriter::new(…).finish(…)`

#### `String`

- [ ] `dataframe::df_head` — `src/dataframe.rs:486` — `ERROR-SITE-MAP-ERR` — source `String::from_utf8(…)`
- [ ] `dataframe::df_to_json_string` — `src/dataframe.rs:512` — `ERROR-SITE-MAP-ERR` — source `String::from_utf8(…)`

#### `elicitation`

- [ ] `dataframe::PolarsDataFramePlugin::call_tool` — `src/dataframe.rs:936` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `expr::PolarsExprPlugin::call_tool` — `src/expr.rs:1516` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `pipeline::PolarsPipelinePlugin::call_tool` — `src/pipeline.rs:563` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `sql::PolarsSqlPlugin::call_tool` — `src/sql.rs:335` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `serde_json`

- [ ] `dataframe::json_result` — `src/dataframe.rs:107` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `expr::json_result` — `src/expr.rs:98` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `pipeline::json_result` — `src/pipeline.rs:248` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `sql::json_result` — `src/sql.rs:97` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

#### `std`

- [ ] `dataframe::df_read_parquet` — `src/dataframe.rs:387` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::open(…)`
- [ ] `dataframe::df_read_json` — `src/dataframe.rs:407` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::open(…)`
- [ ] `dataframe::df_write_csv` — `src/dataframe.rs:772` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)`
- [ ] `dataframe::df_write_parquet` — `src/dataframe.rs:793` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)`
- [ ] `dataframe::df_write_json` — `src/dataframe.rs:816` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)`
- [ ] `dataframe::df_write_ipc` — `src/dataframe.rs:840` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)`

#### `tokio`

- [ ] `sql::sql_execute` — `src/sql.rs:236` — `ERROR-SITE-MAP-ERR` — source `tokio::task::block_in_place(…)`

## `elicit_proj`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `transform::ProjTransform::convert_coord` — `src/transform.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `self.build(…)`
- [ ] `transform::ProjTransform::convert_coord` — `src/transform.rs:99` — `ERROR-SITE-MAP-ERR` — source `p.convert(…)`
- [ ] `transform::ProjTransform::project_coord` — `src/transform.rs:112` — `ERROR-SITE-QUESTION-MARK` — source `self.build(…)`
- [ ] `transform::ProjTransform::project_coord` — `src/transform.rs:113` — `ERROR-SITE-MAP-ERR` — source `p.project(…)`
- [ ] `transform::ProjTransform::convert_geometry` — `src/transform.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `self.build(…)`
- [ ] `transform::ProjTransform::convert_geometry` — `src/transform.rs:124` — `ERROR-SITE-MAP-ERR` — source `upstream.try_map_coords(…)`
- [ ] `transform::ProjTransform::convert_geometry` — `src/transform.rs:126` — `ERROR-SITE-MAP-ERR` — source `p.convert(…)`
- [ ] `transform::ProjTransform::definition` — `src/transform.rs:138` — `ERROR-SITE-MAP-ERR` — source `self.build(…)?.def(…)`
- [ ] `transform::ProjTransform::definition` — `src/transform.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `self.build(…)`
- [ ] `transform::ProjTransform::transform_bounds` — `src/transform.rs:156` — `ERROR-SITE-QUESTION-MARK` — source `self.build(…)`
- [ ] `transform::ProjTransform::transform_bounds` — `src/transform.rs:157` — `ERROR-SITE-MAP-ERR` — source `p.transform_bounds(…)`
- [ ] `workflow::transform_plugin::create_from_proj_string` — `src/workflow/transform_plugin.rs:127` — `ERROR-SITE-MAP-ERR` — source `transform.build(…)`
- [ ] `workflow::transform_plugin::create_from_known_crs` — `src/workflow/transform_plugin.rs:146` — `ERROR-SITE-MAP-ERR` — source `transform.build(…)`
- [ ] `workflow::transform_plugin::convert_coord` — `src/workflow/transform_plugin.rs:161` — `ERROR-SITE-MAP-ERR` — source `p.transform.convert_coord(…)`
- [ ] `workflow::transform_plugin::project_coord` — `src/workflow/transform_plugin.rs:177` — `ERROR-SITE-MAP-ERR` — source `p.transform.project_coord(…)`
- [ ] `workflow::transform_plugin::convert_geometry` — `src/workflow/transform_plugin.rs:194` — `ERROR-SITE-MAP-ERR` — source `p.transform.convert_geometry(…)`
- [ ] `workflow::transform_plugin::transform_bounds` — `src/workflow/transform_plugin.rs:212` — `ERROR-SITE-MAP-ERR` — source `p.transform.transform_bounds(…)`
- [ ] `workflow::transform_plugin::definition` — `src/workflow/transform_plugin.rs:226` — `ERROR-SITE-MAP-ERR` — source `p.transform.definition(…)`

### ERROR-ORIGIN-OTHER

#### `proj`

- [ ] `transform::ProjTransform::build` — `src/transform.rs:83` — `ERROR-SITE-MAP-ERR` — source `proj::Proj::new(…)`
- [ ] `transform::ProjTransform::build` — `src/transform.rs:86` — `ERROR-SITE-MAP-ERR` — source `proj::Proj::new_known_crs(…)`

## `elicit_ratatui`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `layout::Layout::serialize` — `src/layout.rs:12` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `plugin::RatatuiCtx::lock_list_states` — `src/plugin.rs:50` — `ERROR-SITE-MAP-ERR` — source `self.list_states.lock(…)`
- [ ] `plugin::RatatuiCtx::lock_table_states` — `src/plugin.rs:59` — `ERROR-SITE-MAP-ERR` — source `self.table_states.lock(…)`
- [ ] `plugin::RatatuiCtx::lock_scrollbar_states` — `src/plugin.rs:68` — `ERROR-SITE-MAP-ERR` — source `self.scrollbar_states.lock(…)`
- [ ] `plugin::RatatuiCtx::lock_terminals` — `src/plugin.rs:76` — `ERROR-SITE-MAP-ERR` — source `self.terminals.lock(…)`
- [ ] `render_backend::node_json_rich_text` — `src/render_backend.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `node.class_name(…)`
- [ ] `render_context::RatatuiRenderContext::colors_at` — `src/render_context.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `self.buf.cell(…)`
- [ ] `state::list_state::list_state_new` — `src/state/list_state.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_list_states(…)`
- [ ] `state::list_state::list_state_select` — `src/state/list_state.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_list_states(…)`
- [ ] `state::list_state::list_state_select` — `src/state/list_state.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `states.get_mut(…).ok_or_else(…)`
- [ ] `state::list_state::list_state_selected` — `src/state/list_state.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_list_states(…)`
- [ ] `state::list_state::list_state_selected` — `src/state/list_state.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `states.get(…).ok_or_else(…)`
- [ ] `state::list_state::list_state_offset` — `src/state/list_state.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_list_states(…)`
- [ ] `state::list_state::list_state_offset` — `src/state/list_state.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `states.get(…).ok_or_else(…)`
- [ ] `state::list_state::list_state_destroy` — `src/state/list_state.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_list_states(…)`
- [ ] `state::scrollbar_state::scrollbar_state_new` — `src/state/scrollbar_state.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_scrollbar_states(…)`
- [ ] `state::scrollbar_state::scrollbar_state_position` — `src/state/scrollbar_state.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_scrollbar_states(…)`
- [ ] `state::scrollbar_state::scrollbar_state_position` — `src/state/scrollbar_state.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `states.get(…).ok_or_else(…)`
- [ ] `state::scrollbar_state::scrollbar_state_set_position` — `src/state/scrollbar_state.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_scrollbar_states(…)`
- [ ] `state::scrollbar_state::scrollbar_state_set_position` — `src/state/scrollbar_state.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `states.get_mut(…).ok_or_else(…)`
- [ ] `state::scrollbar_state::scrollbar_state_destroy` — `src/state/scrollbar_state.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_scrollbar_states(…)`
- [ ] `state::table_state::table_state_new` — `src/state/table_state.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_table_states(…)`
- [ ] `state::table_state::table_state_select_row` — `src/state/table_state.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_table_states(…)`
- [ ] `state::table_state::table_state_select_row` — `src/state/table_state.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `states.get_mut(…).ok_or_else(…)`
- [ ] `state::table_state::table_state_select_column` — `src/state/table_state.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_table_states(…)`
- [ ] `state::table_state::table_state_select_column` — `src/state/table_state.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `states.get_mut(…).ok_or_else(…)`
- [ ] `state::table_state::table_state_selected_row` — `src/state/table_state.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_table_states(…)`
- [ ] `state::table_state::table_state_selected_row` — `src/state/table_state.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `states.get(…).ok_or_else(…)`
- [ ] `state::table_state::table_state_destroy` — `src/state/table_state.rs:92` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_table_states(…)`
- [ ] `terminal_tools::terminal_destroy` — `src/terminal_tools.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `guard.remove(…).ok_or_else(…)`
- [ ] `terminal_tools::terminal_clear` — `src/terminal_tools.rs:185` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `terminal_tools::terminal_clear` — `src/terminal_tools.rs:188` — `ERROR-SITE-MAP-ERR` — source `terminal.clear(…)`
- [ ] `terminal_tools::terminal_size` — `src/terminal_tools.rs:229` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `terminal_tools::terminal_size` — `src/terminal_tools.rs:232` — `ERROR-SITE-MAP-ERR` — source `terminal.size(…)`
- [ ] `terminal_tools::terminal_hide_cursor` — `src/terminal_tools.rs:270` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `terminal_tools::terminal_hide_cursor` — `src/terminal_tools.rs:273` — `ERROR-SITE-MAP-ERR` — source `terminal.hide_cursor(…)`
- [ ] `terminal_tools::terminal_show_cursor` — `src/terminal_tools.rs:312` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `terminal_tools::terminal_show_cursor` — `src/terminal_tools.rs:315` — `ERROR-SITE-MAP-ERR` — source `terminal.show_cursor(…)`
- [ ] `terminal_tools::terminal_set_cursor` — `src/terminal_tools.rs:358` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `terminal_tools::terminal_set_cursor` — `src/terminal_tools.rs:361` — `ERROR-SITE-MAP-ERR` — source `terminal.set_cursor_position(…)`
- [ ] `terminal_tools::terminal_draw` — `src/terminal_tools.rs:404` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `terminal_tools::terminal_draw` — `src/terminal_tools.rs:408` — `ERROR-SITE-MAP-ERR` — source `terminal.draw(…)`
- [ ] `text::line::Line::serialize` — `src/text/line.rs:12` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `text::line::Line::serialize` — `src/text/line.rs:14` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `text::span::Span::serialize` — `src/text/span.rs:12` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `text::span::Span::serialize` — `src/text/span.rs:13` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `text::text_impl::Text::serialize` — `src/text/text_impl.rs:12` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `text::text_impl::Text::serialize` — `src/text/text_impl.rs:19` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `tui_accesskit_convert::tree_update_to_tui_node` — `src/tui_accesskit_convert.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `update.tree.as_ref(…)`
- [ ] `tui_communicator::tui_read_text` — `src/tui_communicator.rs:292` — `ERROR-SITE-MAP-ERR` — source `stdout.flush(…)`
- [ ] `tui_communicator::tui_read_select` — `src/tui_communicator.rs:384` — `ERROR-SITE-MAP-ERR` — source `stdout.flush(…)`
- [ ] `widgets::axis::Axis::serialize` — `src/widgets/axis.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::bar_chart::BarChart::serialize` — `src/widgets/bar_chart.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::block::Block::serialize` — `src/widgets/block.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::cell::Cell::serialize` — `src/widgets/cell.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::chart::Chart::serialize` — `src/widgets/chart.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::dataset::Dataset::serialize` — `src/widgets/dataset.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::gauge::Gauge::serialize` — `src/widgets/gauge.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::line_gauge::LineGauge::serialize` — `src/widgets/line_gauge.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::list::List::serialize` — `src/widgets/list.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::list_item::ListItem::serialize` — `src/widgets/list_item.rs:20` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::paragraph::Paragraph::serialize` — `src/widgets/paragraph.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::row::Row::serialize` — `src/widgets/row.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::scrollbar::Scrollbar::serialize` — `src/widgets/scrollbar.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::sparkline::Sparkline::serialize` — `src/widgets/sparkline.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::table::Table::serialize` — `src/widgets/table.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `widgets::tabs::Tabs::serialize` — `src/widgets/tabs.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`

#### `opaque`

- [ ] `tui_communicator::TuiCommunicator::call_tool` — `src/tui_communicator.rs:145` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `tui_communicator::TuiCommunicator::call_tool` — `src/tui_communicator.rs:150` — `ERROR-SITE-MAP-ERR` — source `….map(…)`
- [ ] `tui_communicator::TuiCommunicator::call_tool` — `src/tui_communicator.rs:164` — `ERROR-SITE-MAP-ERR` — source `….map(…)`

#### `unknown`

- [ ] `terminal_tools::terminal_create` — `src/terminal_tools.rs:84` — `ERROR-SITE-MAP-ERR` — source `execute!(…)`
- [ ] `terminal_tools::terminal_create` — `src/terminal_tools.rs:87` — `ERROR-SITE-MAP-ERR` — source `execute!(…)`
- [ ] `terminal_tools::terminal_destroy` — `src/terminal_tools.rs:147` — `ERROR-SITE-MAP-ERR` — source `execute!(…)`
- [ ] `tui_communicator::tui_read_text` — `src/tui_communicator.rs:280` — `ERROR-SITE-MAP-ERR` — source `execute!(…)`
- [ ] `tui_communicator::tui_read_select` — `src/tui_communicator.rs:372` — `ERROR-SITE-MAP-ERR` — source `execute!(…)`

#### `unknown-return`

- [ ] `tui_communicator::tui_read_text` — `src/tui_communicator.rs:311` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `tui_communicator::tui_read_select` — `src/tui_communicator.rs:405` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `tui_communicator::tui_read_select` — `src/tui_communicator.rs:448` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`

### ERROR-ORIGIN-OTHER

#### `CellJson`

- [ ] `widgets::cell::Cell::deserialize` — `src/widgets/cell.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `CellJson::deserialize(…)`

#### `ChartJson`

- [ ] `widgets::chart::Chart::deserialize` — `src/widgets/chart.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `ChartJson::deserialize(…)`

#### `LayoutJson`

- [ ] `layout::Layout::deserialize` — `src/layout.rs:28` — `ERROR-SITE-QUESTION-MARK` — source `LayoutJson::deserialize(…)`

#### `LineJson`

- [ ] `text::line::Line::deserialize` — `src/text/line.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `LineJson::deserialize(…)`

#### `ListItemJson`

- [ ] `widgets::list_item::ListItem::deserialize` — `src/widgets/list_item.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `ListItemJson::deserialize(…)`

#### `ListJson`

- [ ] `widgets::list::List::deserialize` — `src/widgets/list.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `ListJson::deserialize(…)`

#### `ParagraphJson`

- [ ] `widgets::paragraph::Paragraph::deserialize` — `src/widgets/paragraph.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `ParagraphJson::deserialize(…)`

#### `RowJson`

- [ ] `widgets::row::Row::deserialize` — `src/widgets/row.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `RowJson::deserialize(…)`

#### `ScrollbarJson`

- [ ] `widgets::scrollbar::Scrollbar::deserialize` — `src/widgets/scrollbar.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `ScrollbarJson::deserialize(…)`

#### `SpanJson`

- [ ] `text::span::Span::deserialize` — `src/text/span.rs:23` — `ERROR-SITE-QUESTION-MARK` — source `SpanJson::deserialize(…)`

#### `TableJson`

- [ ] `widgets::table::Table::deserialize` — `src/widgets/table.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `TableJson::deserialize(…)`

#### `TabsJson`

- [ ] `widgets::tabs::Tabs::deserialize` — `src/widgets/tabs.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `TabsJson::deserialize(…)`

#### `Terminal`

- [ ] `terminal_tools::terminal_create` — `src/terminal_tools.rs:94` — `ERROR-SITE-MAP-ERR` — source `Terminal::new(…)`

#### `TextJson`

- [ ] `text::text_impl::Text::deserialize` — `src/text/text_impl.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `TextJson::deserialize(…)`

#### `Uuid`

- [ ] `terminal_tools::parse_terminal_id` — `src/terminal_tools.rs:51` — `ERROR-SITE-MAP-ERR` — source `Uuid::parse_str(…)`

#### `event`

- [ ] `tui_communicator::tui_read_text` — `src/tui_communicator.rs:299` — `ERROR-SITE-MAP-ERR` — source `event::read(…)`
- [ ] `tui_communicator::tui_read_select` — `src/tui_communicator.rs:393` — `ERROR-SITE-MAP-ERR` — source `event::read(…)`
- [ ] `tui_communicator::tui_read_select` — `src/tui_communicator.rs:425` — `ERROR-SITE-MAP-ERR` — source `event::read(…)`

#### `serde`

- [ ] `widgets::axis::Axis::deserialize` — `src/widgets/axis.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::IgnoredAny::deserialize(…)`
- [ ] `widgets::bar_chart::BarChart::deserialize` — `src/widgets/bar_chart.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::IgnoredAny::deserialize(…)`
- [ ] `widgets::block::Block::deserialize` — `src/widgets/block.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::IgnoredAny::deserialize(…)`
- [ ] `widgets::dataset::Dataset::deserialize` — `src/widgets/dataset.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::IgnoredAny::deserialize(…)`
- [ ] `widgets::gauge::Gauge::deserialize` — `src/widgets/gauge.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::IgnoredAny::deserialize(…)`
- [ ] `widgets::line_gauge::LineGauge::deserialize` — `src/widgets/line_gauge.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::IgnoredAny::deserialize(…)`
- [ ] `widgets::sparkline::Sparkline::deserialize` — `src/widgets/sparkline.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::IgnoredAny::deserialize(…)`

#### `serde_json`

- [ ] `plugin::ok_json` — `src/plugin.rs:147` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `terminal_tools::json_result` — `src/terminal_tools.rs:43` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `tui_node::ParagraphText::deserialize` — `src/tui_node.rs:575` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `tui_node::ParagraphText::deserialize` — `src/tui_node.rs:578` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`

## `elicit_redb`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `backend::RedbBackend::lock_db` — `src/backend.rs:127` — `ERROR-SITE-MAP-ERR` — source `self.db.lock(…)`
- [ ] `backend::RedbBackend::lock_txns` — `src/backend.rs:135` — `ERROR-SITE-MAP-ERR` — source `self.txns.lock(…)`
- [ ] `backend::RedbBackend::lock_savepoints` — `src/backend.rs:143` — `ERROR-SITE-MAP-ERR` — source `self.savepoints.lock(…)`
- [ ] `backend::RedbBackend::lock_snapshot_ids` — `src/backend.rs:151` — `ERROR-SITE-MAP-ERR` — source `self.snapshot_ids.lock(…)`
- [ ] `backend::RedbBackend::kv_get` — `src/backend.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::kv_get` — `src/backend.rs:170` — `ERROR-SITE-MAP-ERR` — source `db.begin_read(…)`
- [ ] `backend::RedbBackend::kv_get` — `src/backend.rs:172` — `ERROR-SITE-MATCH-ERR` — source `rtxn.open_table(…)`
- [ ] `backend::RedbBackend::kv_get` — `src/backend.rs:173` — `ERROR-SITE-MAP-ERR` — source `t.get(…)`
- [ ] `backend::RedbBackend::kv_insert` — `src/backend.rs:194` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::kv_insert` — `src/backend.rs:195` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `backend::RedbBackend::kv_insert` — `src/backend.rs:198` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `backend::RedbBackend::kv_insert` — `src/backend.rs:199` — `ERROR-SITE-MAP-ERR` — source `t.insert(…)`
- [ ] `backend::RedbBackend::kv_insert` — `src/backend.rs:202` — `ERROR-SITE-MAP-ERR` — source `txn.commit(…)`
- [ ] `backend::RedbBackend::kv_insert_in_txn` — `src/backend.rs:221` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_txns(…)`
- [ ] `backend::RedbBackend::kv_insert_in_txn` — `src/backend.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `backend::RedbBackend::kv_insert_in_txn` — `src/backend.rs:226` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `backend::RedbBackend::kv_insert_in_txn` — `src/backend.rs:227` — `ERROR-SITE-MAP-ERR` — source `t.insert(…)`
- [ ] `backend::RedbBackend::kv_remove` — `src/backend.rs:242` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::kv_remove` — `src/backend.rs:243` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `backend::RedbBackend::kv_remove` — `src/backend.rs:246` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `backend::RedbBackend::kv_remove` — `src/backend.rs:247` — `ERROR-SITE-MAP-ERR` — source `t.remove(…)`
- [ ] `backend::RedbBackend::kv_remove` — `src/backend.rs:249` — `ERROR-SITE-MAP-ERR` — source `txn.commit(…)`
- [ ] `backend::RedbBackend::kv_scan` — `src/backend.rs:258` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::kv_scan` — `src/backend.rs:259` — `ERROR-SITE-MAP-ERR` — source `db.begin_read(…)`
- [ ] `backend::RedbBackend::kv_scan` — `src/backend.rs:261` — `ERROR-SITE-MATCH-ERR` — source `rtxn.open_table(…)`
- [ ] `backend::RedbBackend::kv_scan` — `src/backend.rs:267` — `ERROR-SITE-MAP-ERR` — source `t.iter(…)`
- [ ] `backend::RedbBackend::kv_range` — `src/backend.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::kv_range` — `src/backend.rs:289` — `ERROR-SITE-MAP-ERR` — source `db.begin_read(…)`
- [ ] `backend::RedbBackend::kv_range` — `src/backend.rs:291` — `ERROR-SITE-MATCH-ERR` — source `rtxn.open_table(…)`
- [ ] `backend::RedbBackend::kv_range` — `src/backend.rs:299` — `ERROR-SITE-MAP-ERR` — source `t.range(…)`
- [ ] `backend::RedbBackend::kv_len` — `src/backend.rs:313` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::kv_len` — `src/backend.rs:314` — `ERROR-SITE-MAP-ERR` — source `db.begin_read(…)`
- [ ] `backend::RedbBackend::kv_len` — `src/backend.rs:316` — `ERROR-SITE-MATCH-ERR` — source `rtxn.open_table(…)`
- [ ] `backend::RedbBackend::kv_len` — `src/backend.rs:317` — `ERROR-SITE-MAP-ERR` — source `t.len(…)`
- [ ] `backend::RedbBackend::compact` — `src/backend.rs:331` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::compact` — `src/backend.rs:332` — `ERROR-SITE-MAP-ERR` — source `db.compact(…)`
- [ ] `backend::RedbBackend::check_integrity` — `src/backend.rs:342` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::check_integrity` — `src/backend.rs:343` — `ERROR-SITE-MAP-ERR` — source `db.check_integrity(…)`
- [ ] `backend::RedbBackend::storage_stats` — `src/backend.rs:357` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::storage_stats` — `src/backend.rs:358` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `backend::RedbBackend::storage_stats` — `src/backend.rs:359` — `ERROR-SITE-MAP-ERR` — source `txn.stats(…)`
- [ ] `backend::RedbBackend::storage_stats` — `src/backend.rs:360` — `ERROR-SITE-MAP-ERR` — source `txn.list_tables(…)`
- [ ] `backend::RedbBackend::begin` — `src/backend.rs:389` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::begin` — `src/backend.rs:390` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `backend::RedbBackend::begin` — `src/backend.rs:392` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_txns(…)`
- [ ] `backend::RedbBackend::commit` — `src/backend.rs:400` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_txns(…)`
- [ ] `backend::RedbBackend::commit` — `src/backend.rs:400` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_txns(…)?.remove(…).ok_or_else(…)`
- [ ] `backend::RedbBackend::commit` — `src/backend.rs:405` — `ERROR-SITE-MAP-ERR` — source `txn.commit(…)`
- [ ] `backend::RedbBackend::rollback` — `src/backend.rs:420` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_txns(…)`
- [ ] `backend::RedbBackend::rollback` — `src/backend.rs:420` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_txns(…)?.remove(…).ok_or_else(…)`
- [ ] `backend::RedbBackend::savepoint` — `src/backend.rs:438` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_txns(…)`
- [ ] `backend::RedbBackend::savepoint` — `src/backend.rs:439` — `ERROR-SITE-QUESTION-MARK` — source `txns.get_mut(…).ok_or_else(…)`
- [ ] `backend::RedbBackend::savepoint` — `src/backend.rs:442` — `ERROR-SITE-MAP-ERR` — source `txn.ephemeral_savepoint(…)`
- [ ] `backend::RedbBackend::savepoint` — `src/backend.rs:445` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_savepoints(…)`
- [ ] `backend::RedbBackend::rollback_to_savepoint` — `src/backend.rs:459` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_savepoints(…)`
- [ ] `backend::RedbBackend::rollback_to_savepoint` — `src/backend.rs:459` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_savepoints(…)?.remove(…).ok_or_else(…)`
- [ ] `backend::RedbBackend::rollback_to_savepoint` — `src/backend.rs:463` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_txns(…)`
- [ ] `backend::RedbBackend::rollback_to_savepoint` — `src/backend.rs:464` — `ERROR-SITE-QUESTION-MARK` — source `txns.get_mut(…).ok_or_else(…)`
- [ ] `backend::RedbBackend::rollback_to_savepoint` — `src/backend.rs:467` — `ERROR-SITE-MAP-ERR` — source `txn.restore_savepoint(…)`
- [ ] `backend::RedbBackend::create_snapshot` — `src/backend.rs:485` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::create_snapshot` — `src/backend.rs:486` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `backend::RedbBackend::create_snapshot` — `src/backend.rs:487` — `ERROR-SITE-MAP-ERR` — source `txn.persistent_savepoint(…)`
- [ ] `backend::RedbBackend::create_snapshot` — `src/backend.rs:490` — `ERROR-SITE-MAP-ERR` — source `txn.commit(…)`
- [ ] `backend::RedbBackend::create_snapshot` — `src/backend.rs:491` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_snapshot_ids(…)`
- [ ] `backend::RedbBackend::restore_snapshot` — `src/backend.rs:503` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::restore_snapshot` — `src/backend.rs:504` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `backend::RedbBackend::restore_snapshot` — `src/backend.rs:505` — `ERROR-SITE-MAP-ERR` — source `txn.get_persistent_savepoint(…)`
- [ ] `backend::RedbBackend::restore_snapshot` — `src/backend.rs:508` — `ERROR-SITE-MAP-ERR` — source `txn.restore_savepoint(…)`
- [ ] `backend::RedbBackend::restore_snapshot` — `src/backend.rs:510` — `ERROR-SITE-MAP-ERR` — source `txn.commit(…)`
- [ ] `backend::RedbBackend::drop_snapshot` — `src/backend.rs:519` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::drop_snapshot` — `src/backend.rs:520` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `backend::RedbBackend::drop_snapshot` — `src/backend.rs:521` — `ERROR-SITE-MAP-ERR` — source `txn.delete_persistent_savepoint(…)`
- [ ] `backend::RedbBackend::drop_snapshot` — `src/backend.rs:523` — `ERROR-SITE-MAP-ERR` — source `txn.commit(…)`
- [ ] `backend::RedbBackend::drop_snapshot` — `src/backend.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_snapshot_ids(…)`
- [ ] `backend::RedbBackend::list_snapshots` — `src/backend.rs:533` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_db(…)`
- [ ] `backend::RedbBackend::list_snapshots` — `src/backend.rs:534` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `backend::RedbBackend::list_snapshots` — `src/backend.rs:535` — `ERROR-SITE-MAP-ERR` — source `txn.list_persistent_savepoints(…)`
- [ ] `backend::RedbBackend::list_snapshots` — `src/backend.rs:540` — `ERROR-SITE-QUESTION-MARK` — source `self.lock_snapshot_ids(…)`
- [ ] `database::Database::deserialize` — `src/database.rs:39` — `ERROR-SITE-MAP-ERR` — source `s.parse(…).map(…)`
- [ ] `database::database_create` — `src/database.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_open` — `src/database.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_builder_create` — `src/database.rs:138` — `ERROR-SITE-MAP-ERR` — source `b.create(…)`
- [ ] `database::database_builder_create` — `src/database.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_builder_open` — `src/database.rs:162` — `ERROR-SITE-MAP-ERR` — source `b.open(…)`
- [ ] `database::database_builder_open` — `src/database.rs:166` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_begin_write` — `src/database.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_begin_write` — `src/database.rs:184` — `ERROR-SITE-QUESTION-MARK` — source `dbs.get(…).ok_or_else(…)`
- [ ] `database::database_begin_write` — `src/database.rs:187` — `ERROR-SITE-MAP-ERR` — source `db.begin_write(…)`
- [ ] `database::database_begin_write` — `src/database.rs:191` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `database::database_begin_read` — `src/database.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_begin_read` — `src/database.rs:209` — `ERROR-SITE-QUESTION-MARK` — source `dbs.get(…).ok_or_else(…)`
- [ ] `database::database_begin_read` — `src/database.rs:212` — `ERROR-SITE-MAP-ERR` — source `db.begin_read(…)`
- [ ] `database::database_begin_read` — `src/database.rs:216` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_read_txns(…)`
- [ ] `database::database_compact` — `src/database.rs:232` — `ERROR-SITE-MAP-ERR` — source `ctx.lock_databases(…)?.get_mut(…).ok_or_else(…)?.compact(…)`
- [ ] `database::database_compact` — `src/database.rs:232` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_compact` — `src/database.rs:232` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)?.get_mut(…).ok_or_else(…)`
- [ ] `database::database_check_integrity` — `src/database.rs:253` — `ERROR-SITE-MAP-ERR` — source `ctx.lock_databases(…)?.get_mut(…).ok_or_else(…)?.check_integrity(…)`
- [ ] `database::database_check_integrity` — `src/database.rs:253` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_check_integrity` — `src/database.rs:253` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)?.get_mut(…).ok_or_else(…)`
- [ ] `database::database_check_integrity` — `src/database.rs:253` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)?.get_mut(…).ok_or_else(…)?.check_integrity(…).map_…`
- [ ] `database::database_close` — `src/database.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)`
- [ ] `database::database_close` — `src/database.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_databases(…)?.remove(…).ok_or_else(…)`
- [ ] `plugin::RedbCtx::lock_databases` — `src/plugin.rs:42` — `ERROR-SITE-MAP-ERR` — source `self.databases.lock(…)`
- [ ] `plugin::RedbCtx::lock_write_txns` — `src/plugin.rs:51` — `ERROR-SITE-MAP-ERR` — source `self.write_txns.lock(…)`
- [ ] `plugin::RedbCtx::lock_read_txns` — `src/plugin.rs:60` — `ERROR-SITE-MAP-ERR` — source `self.read_txns.lock(…)`
- [ ] `plugin::RedbCtx::lock_savepoints` — `src/plugin.rs:69` — `ERROR-SITE-MAP-ERR` — source `self.savepoints.lock(…)`
- [ ] `savepoint::Savepoint::deserialize` — `src/savepoint.rs:25` — `ERROR-SITE-MAP-ERR` — source `s.parse(…).map(…)`
- [ ] `table_def::lock_table_map` — `src/table_def.rs:121` — `ERROR-SITE-MAP-ERR` — source `m.lock(…)`
- [ ] `table_def::write_txn_open_table_u64_u64` — `src/table_def.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::write_txn_open_table_u64_u64` — `src/table_def.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)?.get(…).ok_or_else(…)`
- [ ] `table_def::write_txn_open_table_u64_u64` — `src/table_def.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::write_txn_open_table_u64_u64` — `src/table_def.rs:156` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::table_u64_u64_insert` — `src/table_def.rs:194` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::table_u64_u64_insert` — `src/table_def.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::table_u64_u64_insert` — `src/table_def.rs:199` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::table_u64_u64_insert` — `src/table_def.rs:202` — `ERROR-SITE-MAP-ERR` — source `tbl.insert(…)`
- [ ] `table_def::table_u64_u64_get` — `src/table_def.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::table_u64_u64_get` — `src/table_def.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::table_u64_u64_get` — `src/table_def.rs:227` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::table_u64_u64_get` — `src/table_def.rs:230` — `ERROR-SITE-MAP-ERR` — source `tbl.get(…)`
- [ ] `table_def::table_u64_u64_remove` — `src/table_def.rs:250` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::table_u64_u64_remove` — `src/table_def.rs:251` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::table_u64_u64_remove` — `src/table_def.rs:255` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::table_u64_u64_remove` — `src/table_def.rs:258` — `ERROR-SITE-MAP-ERR` — source `tbl.remove(…)`
- [ ] `table_def::write_txn_open_table_str_str` — `src/table_def.rs:279` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::write_txn_open_table_str_str` — `src/table_def.rs:280` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::write_txn_open_table_str_str` — `src/table_def.rs:284` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::table_str_str_insert` — `src/table_def.rs:322` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::table_str_str_insert` — `src/table_def.rs:323` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::table_str_str_insert` — `src/table_def.rs:327` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::table_str_str_insert` — `src/table_def.rs:330` — `ERROR-SITE-MAP-ERR` — source `tbl.insert(…)`
- [ ] `table_def::table_str_str_get` — `src/table_def.rs:350` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::table_str_str_get` — `src/table_def.rs:351` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::table_str_str_get` — `src/table_def.rs:355` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::table_str_str_get` — `src/table_def.rs:358` — `ERROR-SITE-MAP-ERR` — source `tbl.get(…)`
- [ ] `table_def::table_str_str_remove` — `src/table_def.rs:378` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `table_def::table_str_str_remove` — `src/table_def.rs:379` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::table_str_str_remove` — `src/table_def.rs:383` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::table_str_str_remove` — `src/table_def.rs:386` — `ERROR-SITE-MAP-ERR` — source `tbl.remove(…)`
- [ ] `table_def::read_txn_open_table_u64_u64` — `src/table_def.rs:407` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_read_txns(…)`
- [ ] `table_def::read_txn_open_table_u64_u64` — `src/table_def.rs:408` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::read_txn_open_table_u64_u64` — `src/table_def.rs:412` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::read_table_u64_u64_get` — `src/table_def.rs:439` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_read_txns(…)`
- [ ] `table_def::read_table_u64_u64_get` — `src/table_def.rs:440` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::read_table_u64_u64_get` — `src/table_def.rs:444` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::read_table_u64_u64_get` — `src/table_def.rs:447` — `ERROR-SITE-MAP-ERR` — source `tbl.get(…)`
- [ ] `table_def::read_txn_open_table_str_str` — `src/table_def.rs:464` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_read_txns(…)`
- [ ] `table_def::read_txn_open_table_str_str` — `src/table_def.rs:465` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::read_txn_open_table_str_str` — `src/table_def.rs:469` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::read_table_str_str_get` — `src/table_def.rs:496` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_read_txns(…)`
- [ ] `table_def::read_table_str_str_get` — `src/table_def.rs:497` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `table_def::read_table_str_str_get` — `src/table_def.rs:501` — `ERROR-SITE-MAP-ERR` — source `txn.open_table(…)`
- [ ] `table_def::read_table_str_str_get` — `src/table_def.rs:504` — `ERROR-SITE-MAP-ERR` — source `tbl.get(…)`
- [ ] `transactions::write_txn_commit` — `src/transactions.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_commit` — `src/transactions.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)?.remove(…).ok_or_else(…)`
- [ ] `transactions::write_txn_commit` — `src/transactions.rs:133` — `ERROR-SITE-MAP-ERR` — source `txn.commit(…)`
- [ ] `transactions::write_txn_abort` — `src/transactions.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_abort` — `src/transactions.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)?.remove(…).ok_or_else(…)`
- [ ] `transactions::write_txn_abort` — `src/transactions.rs:154` — `ERROR-SITE-MAP-ERR` — source `txn.abort(…)`
- [ ] `transactions::write_txn_set_durability` — `src/transactions.rs:183` — `ERROR-SITE-MAP-ERR` — source `ctx.lock_write_txns(…)?.get_mut(…).ok_or_else(…)?.set_durability(…)`
- [ ] `transactions::write_txn_set_durability` — `src/transactions.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_set_durability` — `src/transactions.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)?.get_mut(…).ok_or_else(…)`
- [ ] `transactions::write_txn_set_durability` — `src/transactions.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)?.get_mut(…).ok_or_else(…)?.set_durability(…).map_…`
- [ ] `transactions::write_txn_list_tables` — `src/transactions.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_list_tables` — `src/transactions.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `transactions::write_txn_list_tables` — `src/transactions.rs:207` — `ERROR-SITE-MAP-ERR` — source `txn.list_tables(…)`
- [ ] `transactions::write_txn_delete_table` — `src/transactions.rs:227` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_delete_table` — `src/transactions.rs:228` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `transactions::write_txn_delete_table` — `src/transactions.rs:233` — `ERROR-SITE-MAP-ERR` — source `txn.delete_table(…)`
- [ ] `transactions::write_txn_rename_table` — `src/transactions.rs:251` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_rename_table` — `src/transactions.rs:252` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `transactions::write_txn_rename_table` — `src/transactions.rs:258` — `ERROR-SITE-MAP-ERR` — source `txn.rename_table(…)`
- [ ] `transactions::write_txn_persistent_savepoint` — `src/transactions.rs:276` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_persistent_savepoint` — `src/transactions.rs:277` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `transactions::write_txn_persistent_savepoint` — `src/transactions.rs:280` — `ERROR-SITE-MAP-ERR` — source `txn.persistent_savepoint(…)`
- [ ] `transactions::write_txn_persistent_savepoint` — `src/transactions.rs:285` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_persistent_savepoint` — `src/transactions.rs:287` — `ERROR-SITE-MAP-ERR` — source `txn.get_persistent_savepoint(…)`
- [ ] `transactions::write_txn_persistent_savepoint` — `src/transactions.rs:292` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_savepoints(…)`
- [ ] `transactions::write_txn_ephemeral_savepoint` — `src/transactions.rs:309` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_ephemeral_savepoint` — `src/transactions.rs:310` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `transactions::write_txn_ephemeral_savepoint` — `src/transactions.rs:313` — `ERROR-SITE-MAP-ERR` — source `txn.ephemeral_savepoint(…)`
- [ ] `transactions::write_txn_ephemeral_savepoint` — `src/transactions.rs:317` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_savepoints(…)`
- [ ] `transactions::write_txn_restore_savepoint` — `src/transactions.rs:335` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_savepoints(…)`
- [ ] `transactions::write_txn_restore_savepoint` — `src/transactions.rs:336` — `ERROR-SITE-QUESTION-MARK` — source `sps.get(…).ok_or_else(…)`
- [ ] `transactions::write_txn_restore_savepoint` — `src/transactions.rs:344` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_savepoints(…)`
- [ ] `transactions::write_txn_restore_savepoint` — `src/transactions.rs:345` — `ERROR-SITE-QUESTION-MARK` — source `sps.get(…).ok_or_else(…)`
- [ ] `transactions::write_txn_restore_savepoint` — `src/transactions.rs:348` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_write_txns(…)`
- [ ] `transactions::write_txn_restore_savepoint` — `src/transactions.rs:349` — `ERROR-SITE-QUESTION-MARK` — source `txns.get_mut(…).ok_or_else(…)`
- [ ] `transactions::write_txn_restore_savepoint` — `src/transactions.rs:352` — `ERROR-SITE-MAP-ERR` — source `txn.restore_savepoint(…)`
- [ ] `transactions::read_txn_list_tables` — `src/transactions.rs:373` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_read_txns(…)`
- [ ] `transactions::read_txn_list_tables` — `src/transactions.rs:374` — `ERROR-SITE-QUESTION-MARK` — source `txns.get(…).ok_or_else(…)`
- [ ] `transactions::read_txn_list_tables` — `src/transactions.rs:377` — `ERROR-SITE-MAP-ERR` — source `txn.list_tables(…)`
- [ ] `transactions::read_txn_close` — `src/transactions.rs:397` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_read_txns(…)`
- [ ] `transactions::read_txn_close` — `src/transactions.rs:397` — `ERROR-SITE-QUESTION-MARK` — source `ctx.lock_read_txns(…)?.remove(…).ok_or_else(…)`

#### `unknown-return`

- [ ] `backend::RedbBackend::kv_scan` — `src/backend.rs:264` — `ERROR-SITE-RETURN-ERR` — source `err_query(…)`
- [ ] `backend::RedbBackend::kv_range` — `src/backend.rs:294` — `ERROR-SITE-RETURN-ERR` — source `err_query(…)`
- [ ] `transactions::write_txn_set_durability` — `src/transactions.rs:177` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`

### ERROR-ORIGIN-OTHER

#### `String`

- [ ] `database::Database::deserialize` — `src/database.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `savepoint::Savepoint::deserialize` — `src/savepoint.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`

#### `redb`

- [ ] `backend::RedbBackend::open` — `src/backend.rs:105` — `ERROR-SITE-MAP-ERR` — source `redb::Database::create(…)`
- [ ] `backend::RedbBackend::in_memory` — `src/backend.rs:111` — `ERROR-SITE-MAP-ERR` — source `redb::Database::builder(…).create_with_backend(…)`
- [ ] `database::database_create` — `src/database.rs:96` — `ERROR-SITE-MAP-ERR` — source `redb::Database::create(…)`
- [ ] `database::database_open` — `src/database.rs:115` — `ERROR-SITE-MAP-ERR` — source `redb::Database::open(…)`

#### `serde_json`

- [ ] `backend::encode_value` — `src/backend.rs:75` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `backend::decode_value` — `src/backend.rs:79` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `plugin::ok_json` — `src/plugin.rs:144` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

## `elicit_regex`

### ERROR-ORIGIN-EDGE

#### `opaque`

- [ ] `regex_type::Regex::elicit` — `src/regex_type.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `…`

### ERROR-ORIGIN-OTHER

#### `InnerRegex`

- [ ] `workflow::UnvalidatedPattern::compile` — `src/workflow.rs:87` — `ERROR-SITE-MAP-ERR` — source `InnerRegex::new(…).map(…)`

#### `String`

- [ ] `regex_type::Regex::deserialize` — `src/regex_type.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`

#### `UnvalidatedPattern`

- [ ] `workflow::compile` — `src/workflow.rs:183` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedPattern::new(…).compile(…)`
- [ ] `workflow::is_match` — `src/workflow.rs:201` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedPattern::new(…).compile(…)`
- [ ] `workflow::find_all` — `src/workflow.rs:223` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedPattern::new(…).compile(…)`
- [ ] `workflow::replace_all` — `src/workflow.rs:249` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedPattern::new(…).compile(…)`
- [ ] `workflow::capture_groups` — `src/workflow.rs:272` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedPattern::new(…).compile(…)`

#### `regex`

- [ ] `regex_type::Regex::deserialize` — `src/regex_type.rs:38` — `ERROR-SITE-MAP-ERR` — source `regex::Regex::new(…).map(…)`
- [ ] `regex_type::Regex::elicit` — `src/regex_type.rs:139` — `ERROR-SITE-MAP-ERR` — source `regex::Regex::new(…)`

#### `serde_json`

- [ ] `workflow::find_all` — `src/workflow.rs:232` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `workflow::capture_groups` — `src/workflow.rs:286` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

## `elicit_reqwest`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `body::Body::try_from` — `src/body.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `value.as_bytes(…).ok_or_else(…)`
- [ ] `client_builder::ClientBuilder::build_reqwest_client` — `src/client_builder.rs:446` — `ERROR-SITE-QUESTION-MARK` — source `policy.build_raw(…)`
- [ ] `client_builder::ClientBuilder::build_reqwest_client` — `src/client_builder.rs:449` — `ERROR-SITE-QUESTION-MARK` — source `proxy.build_raw(…)`
- [ ] `client_builder::ClientBuilder::build_reqwest_client` — `src/client_builder.rs:488` — `ERROR-SITE-QUESTION-MARK` — source `cert.build_raw(…)`
- [ ] `client_builder::ClientBuilder::build_reqwest_client` — `src/client_builder.rs:491` — `ERROR-SITE-QUESTION-MARK` — source `crl.build_raw(…)`
- [ ] `client_builder::ClientBuilder::build_reqwest_client` — `src/client_builder.rs:494` — `ERROR-SITE-QUESTION-MARK` — source `identity.build_raw(…)`
- [ ] `client_builder::ClientBuilder::build_reqwest_client` — `src/client_builder.rs:558` — `ERROR-SITE-QUESTION-MARK` — source `builder.build(…)`
- [ ] `client_builder::ClientBuilder::build` — `src/client_builder.rs:564` — `ERROR-SITE-QUESTION-MARK` — source `self.build_reqwest_client(…)`
- [ ] `plugins::url::url_join` — `src/plugins/url.rs:537` — `ERROR-SITE-MATCH-ERR` — source `base.join(…)`
- [ ] `plugins::url::url_set_host` — `src/plugins/url.rs:630` — `ERROR-SITE-MATCH-ERR` — source `u.set_host(…)`
- [ ] `plugins::url::url_set_port` — `src/plugins/url.rs:648` — `ERROR-SITE-MATCH-ERR` — source `u.set_port(…)`
- [ ] `plugins::url::url_set_scheme` — `src/plugins/url.rs:668` — `ERROR-SITE-MATCH-ERR` — source `u.set_scheme(…)`
- [ ] `plugins::url::url_set_username` — `src/plugins/url.rs:688` — `ERROR-SITE-MATCH-ERR` — source `u.set_username(…)`
- [ ] `plugins::url::url_set_password` — `src/plugins/url.rs:708` — `ERROR-SITE-MATCH-ERR` — source `u.set_password(…)`
- [ ] `plugins::workflow::extract_link_next` — `src/plugins/workflow.rs:546` — `ERROR-SITE-QUESTION-MARK` — source `part.split(…).next(…)`
- [ ] `request::Request::try_from` — `src/request.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `value.body_mut(…).take(…).map(…).transpose(…)`
- [ ] `request_builder::RequestBuilder::from_input` — `src/request_builder.rs:222` — `ERROR-SITE-MATCH-ERR` — source `url.into_url(…)`
- [ ] `request_builder::RequestBuilder::rebuild_raw` — `src/request_builder.rs:266` — `ERROR-SITE-QUESTION-MARK` — source `self.snapshot.url.clone(…).ok_or_else(…)`
- [ ] `request_builder::RequestBuilder::build` — `src/request_builder.rs:527` — `ERROR-SITE-QUESTION-MARK` — source `self.rebuild_raw(…)`
- [ ] `request_builder::RequestBuilder::build` — `src/request_builder.rs:527` — `ERROR-SITE-QUESTION-MARK` — source `self.rebuild_raw(…)?.build(…)`
- [ ] `request_builder::RequestBuilder::send` — `src/request_builder.rs:539` — `ERROR-SITE-QUESTION-MARK` — source `self.rebuild_raw(…)`
- [ ] `tls::Certificate::build_raw` — `src/tls.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `self.0.build_raw(…)`
- [ ] `tls::CertificateRevocationList::build_raw` — `src/tls.rs:434` — `ERROR-SITE-QUESTION-MARK` — source `self.0.build_raw(…)`
- [ ] `types::HeaderMap::serialize` — `src/types.rs:415` — `ERROR-SITE-QUESTION-MARK` — source `s.serialize_map(…)`
- [ ] `types::HeaderMap::serialize` — `src/types.rs:418` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`

#### `opaque`

- [ ] `client::Client::elicit` — `src/client.rs:84` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `client::Client::execute` — `src/client.rs:259` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `error::Error::elicit` — `src/error.rs:93` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `plugin::execute` — `src/plugin.rs:127` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugin::execute_head` — `src/plugin.rs:143` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::http::execute` — `src/plugins/http.rs:188` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::http::execute_head` — `src/plugins/http.rs:204` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::request_builder::execute` — `src/plugins/request_builder.rs:423` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::workflow::WorkflowPlugin::fetch` — `src/plugins/workflow.rs:320` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugins::workflow::WorkflowPlugin::auth_fetch` — `src/plugins/workflow.rs:345` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugins::workflow::WorkflowPlugin::auth_fetch` — `src/plugins/workflow.rs:345` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `plugins::workflow::WorkflowPlugin::post` — `src/plugins/workflow.rs:382` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugins::workflow::WorkflowPlugin::api_call` — `src/plugins/workflow.rs:409` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugins::workflow::WorkflowPlugin::build_request` — `src/plugins/workflow.rs:460` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugins::workflow::WorkflowPlugin::build_request` — `src/plugins/workflow.rs:460` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `plugins::workflow::WorkflowPlugin::paginated_get` — `src/plugins/workflow.rs:505` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugins::workflow::WorkflowPlugin::paginated_get` — `src/plugins/workflow.rs:505` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `plugins::workflow::do_fetch` — `src/plugins/workflow.rs:562` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugins::workflow::do_fetch` — `src/plugins/workflow.rs:562` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `plugins::workflow::do_post` — `src/plugins/workflow.rs:611` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugins::workflow::do_post` — `src/plugins/workflow.rs:611` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `plugins::workflow::wf_fetch` — `src/plugins/workflow.rs:747` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::workflow::wf_fetch_json` — `src/plugins/workflow.rs:778` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::workflow::wf_fetch_auth` — `src/plugins/workflow.rs:815` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::workflow::wf_post_json` — `src/plugins/workflow.rs:866` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::workflow::wf_api_call` — `src/plugins/workflow.rs:905` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugins::workflow::wf_paginated_get` — `src/plugins/workflow.rs:1114` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `proxy::Proxy::elicit` — `src/proxy.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `request_builder::RequestBuilder::elicit` — `src/request_builder.rs:161` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `request_builder::RequestBuilder::send` — `src/request_builder.rs:540` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `request_builder::RequestBuilder::send` — `src/request_builder.rs:540` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `response::Response::elicit` — `src/response.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `response::Response::from_reqwest` — `src/response.rs:155` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `response::Response::from_reqwest` — `src/response.rs:155` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `tls::Identity::elicit` — `src/tls.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `types::HeaderValue::elicit` — `src/types.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `…`

#### `unknown-return`

- [ ] `plugin::Plugin::call_tool` — `src/plugin.rs:211` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `plugins::workflow::WorkflowPlugin::auth_fetch` — `src/plugins/workflow.rs:352` — `ERROR-SITE-RETURN-ERR` — source `format!(…)`
- [ ] `plugins::workflow::WorkflowPlugin::build_request` — `src/plugins/workflow.rs:467` — `ERROR-SITE-RETURN-ERR` — source `format!(…)`
- [ ] `plugins::workflow::do_fetch` — `src/plugins/workflow.rs:577` — `ERROR-SITE-RETURN-ERR` — source `CallToolResult::error(…)`
- [ ] `plugins::workflow::do_post` — `src/plugins/workflow.rs:628` — `ERROR-SITE-RETURN-ERR` — source `CallToolResult::error(…)`
- [ ] `proxy::Proxy::build_raw` — `src/proxy.rs:380` — `ERROR-SITE-RETURN-ERR` — source `Error::builder(…)`
- [ ] `request_builder::RequestBuilder::rebuild_raw` — `src/request_builder.rs:263` — `ERROR-SITE-RETURN-ERR` — source `error.clone(…)`
- [ ] `types::Version::deserialize` — `src/types.rs:170` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::custom(…)`

### ERROR-ORIGIN-OTHER

#### `ClientSnapshot`

- [ ] `client::Client::deserialize` — `src/client.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `ClientSnapshot::deserialize(…)`

#### `ErrorSnapshot`

- [ ] `error::Error::deserialize` — `src/error.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `ErrorSnapshot::deserialize(…)`

#### `HeaderName`

- [ ] `plugins::header_map::to_header_map` — `src/plugins/header_map.rs:80` — `ERROR-SITE-MAP-ERR` — source `HeaderName::from_bytes(…)`
- [ ] `plugins::header_map::hm_insert` — `src/plugins/header_map.rs:195` — `ERROR-SITE-MATCH-ERR` — source `HeaderName::from_bytes(…)`
- [ ] `plugins::header_map::hm_append` — `src/plugins/header_map.rs:226` — `ERROR-SITE-MATCH-ERR` — source `HeaderName::from_bytes(…)`

#### `HeaderValue`

- [ ] `plugins::header_map::to_header_map` — `src/plugins/header_map.rs:82` — `ERROR-SITE-MAP-ERR` — source `HeaderValue::from_str(…)`
- [ ] `plugins::header_map::hm_insert` — `src/plugins/header_map.rs:199` — `ERROR-SITE-MATCH-ERR` — source `HeaderValue::from_str(…)`
- [ ] `plugins::header_map::hm_append` — `src/plugins/header_map.rs:230` — `ERROR-SITE-MATCH-ERR` — source `HeaderValue::from_str(…)`

#### `HeaderValueData`

- [ ] `types::HeaderValue::deserialize` — `src/types.rs:246` — `ERROR-SITE-QUESTION-MARK` — source `HeaderValueData::deserialize(…)`

#### `IdentityRecipe`

- [ ] `tls::Identity::deserialize` — `src/tls.rs:101` — `ERROR-SITE-QUESTION-MARK` — source `IdentityRecipe::deserialize(…)`

#### `ProxySnapshot`

- [ ] `proxy::Proxy::deserialize` — `src/proxy.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `ProxySnapshot::deserialize(…)`

#### `RequestBuilderSnapshot`

- [ ] `request_builder::RequestBuilder::deserialize` — `src/request_builder.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `RequestBuilderSnapshot::deserialize(…)`

#### `ResponseSnapshot`

- [ ] `response::Response::deserialize` — `src/response.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `ResponseSnapshot::deserialize(…)`

#### `String`

- [ ] `types::Method::deserialize` — `src/types.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `types::Version::deserialize` — `src/types.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`

#### `elicitation`

- [ ] `tls::Certificate::from_der` — `src/tls.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::ReqwestCertificate::from_der(…)`
- [ ] `tls::Certificate::from_pem` — `src/tls.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::ReqwestCertificate::from_pem(…)`
- [ ] `tls::CertificateRevocationList::from_pem` — `src/tls.rs:416` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::ReqwestCertificateRevocationList::from_pem(…)`
- [ ] `tls::CertificateRevocationList::from_pem_bundle` — `src/tls.rs:424` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::ReqwestCertificateRevocationList::from_pem_bundle(…)`

#### `http`

- [ ] `proxy::Proxy::build_raw` — `src/proxy.rs:390` — `ERROR-SITE-MAP-ERR` — source `http::HeaderValue::from_str(…)`
- [ ] `types::HeaderValue::deserialize` — `src/types.rs:247` — `ERROR-SITE-MAP-ERR` — source `http::HeaderValue::from_bytes(…).map(…)`
- [ ] `types::HeaderValue::elicit` — `src/types.rs:275` — `ERROR-SITE-MAP-ERR` — source `http::HeaderValue::from_bytes(…)`
- [ ] `types::HeaderMap::deserialize` — `src/types.rs:431` — `ERROR-SITE-MAP-ERR` — source `http::header::HeaderName::from_bytes(…)`
- [ ] `types::HeaderMap::deserialize` — `src/types.rs:433` — `ERROR-SITE-MAP-ERR` — source `http::HeaderValue::from_str(…)`

#### `reqwest`

- [ ] `plugins::method::method_from_str` — `src/plugins/method.rs:60` — `ERROR-SITE-MATCH-ERR` — source `reqwest::Method::from_bytes(…)`
- [ ] `plugins::method::method_as_str` — `src/plugins/method.rs:82` — `ERROR-SITE-MATCH-ERR` — source `reqwest::Method::from_bytes(…)`
- [ ] `plugins::method::method_is_safe` — `src/plugins/method.rs:95` — `ERROR-SITE-MATCH-ERR` — source `reqwest::Method::from_bytes(…)`
- [ ] `plugins::method::method_is_idempotent` — `src/plugins/method.rs:110` — `ERROR-SITE-MATCH-ERR` — source `reqwest::Method::from_bytes(…)`
- [ ] `plugins::request_builder::execute` — `src/plugins/request_builder.rs:408` — `ERROR-SITE-MAP-ERR` — source `reqwest::Method::from_bytes(…)`
- [ ] `plugins::status_code::sc_from_u16` — `src/plugins/status_code.rs:85` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `plugins::status_code::sc_as_str` — `src/plugins/status_code.rs:112` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `plugins::status_code::sc_canonical_reason` — `src/plugins/status_code.rs:125` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `plugins::status_code::sc_is_informational` — `src/plugins/status_code.rs:141` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `plugins::status_code::sc_is_success` — `src/plugins/status_code.rs:156` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `plugins::status_code::sc_is_redirection` — `src/plugins/status_code.rs:171` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `plugins::status_code::sc_is_client_error` — `src/plugins/status_code.rs:186` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `plugins::status_code::sc_is_server_error` — `src/plugins/status_code.rs:201` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `plugins::workflow::WorkflowPlugin::build_request` — `src/plugins/workflow.rs:444` — `ERROR-SITE-MAP-ERR` — source `reqwest::Method::from_bytes(…)`
- [ ] `plugins::workflow::wf_status_summary` — `src/plugins/workflow.rs:1057` — `ERROR-SITE-MATCH-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `proxy::Proxy::http` — `src/proxy.rs:326` — `ERROR-SITE-MAP-ERR` — source `reqwest::Proxy::http(…)`
- [ ] `proxy::Proxy::https` — `src/proxy.rs:332` — `ERROR-SITE-MAP-ERR` — source `reqwest::Proxy::https(…)`
- [ ] `proxy::Proxy::all` — `src/proxy.rs:338` — `ERROR-SITE-MAP-ERR` — source `reqwest::Proxy::all(…)`
- [ ] `proxy::Proxy::build_raw` — `src/proxy.rs:373` — `ERROR-SITE-MAP-ERR` — source `reqwest::Proxy::http(…)`
- [ ] `proxy::Proxy::build_raw` — `src/proxy.rs:376` — `ERROR-SITE-MAP-ERR` — source `reqwest::Proxy::https(…)`
- [ ] `proxy::Proxy::build_raw` — `src/proxy.rs:378` — `ERROR-SITE-MAP-ERR` — source `reqwest::Proxy::all(…)`
- [ ] `tls::Identity::from_pem` — `src/tls.rs:243` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Identity::from_pem(…)`
- [ ] `tls::Identity::from_pkcs12_der` — `src/tls.rs:253` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Identity::from_pkcs12_der(…)`
- [ ] `tls::Identity::from_pkcs8_pem` — `src/tls.rs:266` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Identity::from_pkcs8_pem(…)`
- [ ] `tls::Identity::build_raw` — `src/tls.rs:283` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Identity::from_pem(…)`
- [ ] `tls::Identity::build_raw` — `src/tls.rs:285` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Identity::from_pkcs12_der(…)`
- [ ] `tls::Identity::build_raw` — `src/tls.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Identity::from_pkcs8_pem(…)`
- [ ] `types::Method::deserialize` — `src/types.rs:63` — `ERROR-SITE-MAP-ERR` — source `reqwest::Method::from_bytes(…).map(…)`
- [ ] `types::StatusCode::deserialize` — `src/types.rs:109` — `ERROR-SITE-MAP-ERR` — source `reqwest::StatusCode::from_u16(…).map(…)`

#### `serde_json`

- [ ] `plugin::parse_args` — `src/plugin.rs:100` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `plugins::util::parse_args` — `src/plugins/util.rs:16` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `request_builder::RequestBuilder::json` — `src/request_builder.rs:486` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_vec(…)`
- [ ] `response::Response::json` — `src/response.rs:263` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_slice(…)`

#### `std`

- [ ] `types::HeaderMap::deserialize` — `src/types.rs:428` — `ERROR-SITE-QUESTION-MARK` — source `std::collections::HashMap::deserialize(…)`

#### `u16`

- [ ] `types::StatusCode::deserialize` — `src/types.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `u16::deserialize(…)`

#### `url`

- [ ] `plugins::url::url_parse` — `src/plugins/url.rs:227` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_parse_with_params` — `src/plugins/url.rs:266` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse_with_params(…)`
- [ ] `plugins::url::url_scheme` — `src/plugins/url.rs:281` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_username` — `src/plugins/url.rs:296` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_password` — `src/plugins/url.rs:311` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_has_host` — `src/plugins/url.rs:330` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_host_str` — `src/plugins/url.rs:345` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_domain` — `src/plugins/url.rs:364` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_port` — `src/plugins/url.rs:383` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_port_or_known_default` — `src/plugins/url.rs:404` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_path` — `src/plugins/url.rs:423` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_query` — `src/plugins/url.rs:438` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_fragment` — `src/plugins/url.rs:457` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_origin` — `src/plugins/url.rs:476` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_cannot_be_a_base` — `src/plugins/url.rs:491` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_has_authority` — `src/plugins/url.rs:506` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_as_str` — `src/plugins/url.rs:521` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_join` — `src/plugins/url.rs:536` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_make_relative` — `src/plugins/url.rs:554` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_make_relative` — `src/plugins/url.rs:558` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_set_path` — `src/plugins/url.rs:575` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_set_query` — `src/plugins/url.rs:593` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_set_fragment` — `src/plugins/url.rs:611` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_set_host` — `src/plugins/url.rs:629` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_set_port` — `src/plugins/url.rs:647` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_set_scheme` — `src/plugins/url.rs:667` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_set_username` — `src/plugins/url.rs:687` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::url::url_set_password` — `src/plugins/url.rs:707` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::workflow::WorkflowPlugin::build_url` — `src/plugins/workflow.rs:298` — `ERROR-SITE-MAP-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::workflow::WorkflowPlugin::auth_fetch` — `src/plugins/workflow.rs:339` — `ERROR-SITE-MAP-ERR` — source `url::Url::parse(…)`
- [ ] `plugins::workflow::parse_url_inner` — `src/plugins/workflow.rs:529` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`

## `elicit_rstar`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `factory::RTreeObjectFactory::instantiate` — `src/factory.rs:175` — `ERROR-SITE-QUESTION-MARK` — source `primed.get(…).ok_or_else(…)`
- [ ] `factory::PointDistanceFactory::instantiate` — `src/factory.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `primed.get(…).ok_or_else(…)`

### ERROR-ORIGIN-OTHER

#### `serde_json`

- [ ] `factory::parse_params` — `src/factory.rs:409` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `factory::serialize_success` — `src/factory.rs:417` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`

## `elicit_serde`

### ERROR-ORIGIN-OTHER

#### `serde_json`

- [ ] `trait_factories::T::to_json` — `src/trait_factories.rs:49` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `trait_factories::T::from_json` — `src/trait_factories.rs:66` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`

## `elicit_serde_json`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `workflow::ParsedJson::pointer_update` — `src/workflow.rs:196` — `ERROR-SITE-MATCH-ERR` — source `self.focus(…)`
- [ ] `workflow::wf_parse_and_focus` — `src/workflow.rs:497` — `ERROR-SITE-MATCH-ERR` — source `parsed.focus(…)`
- [ ] `workflow::wf_validate_object` — `src/workflow.rs:526` — `ERROR-SITE-MATCH-ERR` — source `parsed.assert_object(…)`
- [ ] `workflow::wf_validate_object` — `src/workflow.rs:530` — `ERROR-SITE-MATCH-ERR` — source `obj.validate_required(…)`
- [ ] `workflow::wf_pointer_update` — `src/workflow.rs:599` — `ERROR-SITE-MATCH-ERR` — source `parsed.focus(…)`
- [ ] `workflow::wf_field_chain` — `src/workflow.rs:647` — `ERROR-SITE-MATCH-ERR` — source `parsed.focus(…)`

### ERROR-ORIGIN-OTHER

#### `RawJson`

- [ ] `workflow::wf_parse_and_focus` — `src/workflow.rs:493` — `ERROR-SITE-MATCH-ERR` — source `RawJson::new(…).parse(…)`
- [ ] `workflow::wf_validate_object` — `src/workflow.rs:522` — `ERROR-SITE-MATCH-ERR` — source `RawJson::new(…).parse(…)`
- [ ] `workflow::wf_pointer_update` — `src/workflow.rs:595` — `ERROR-SITE-MATCH-ERR` — source `RawJson::new(…).parse(…)`
- [ ] `workflow::wf_field_chain` — `src/workflow.rs:640` — `ERROR-SITE-MATCH-ERR` — source `RawJson::new(…).parse(…)`

#### `serde_json`

- [ ] `workflow::RawJson::parse` — `src/workflow.rs:164` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_str(…)`

## `elicit_server`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `archive::egui_frontend::ArchiveEguiApp::render_ui` — `src/archive/egui_frontend.rs:324` — `ERROR-SITE-MATCH-ERR` — source `self.model.to_verified_tree(…)`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1186` — `ERROR-SITE-MAP-ERR` — source `event_loop.run_app(…)`
- [ ] `archive::leptos_frontend::render_leptos_from_ir` — `src/archive/leptos_frontend.rs:106` — `ERROR-SITE-MAP-ERR` — source `renderer.render(…)`
- [ ] `archive::leptos_frontend::full_html` — `src/archive/leptos_frontend.rs:112` — `ERROR-SITE-MAP-ERR` — source `state.model.try_lock(…)`
- [ ] `archive::leptos_frontend::full_html` — `src/archive/leptos_frontend.rs:116` — `ERROR-SITE-MAP-ERR` — source `model.to_verified_tree(…)`
- [ ] `archive::leptos_frontend::content_html` — `src/archive/leptos_frontend.rs:126` — `ERROR-SITE-MAP-ERR` — source `state.model.try_lock(…)`
- [ ] `archive::leptos_frontend::content_html` — `src/archive/leptos_frontend.rs:130` — `ERROR-SITE-MAP-ERR` — source `model.to_content_tree(…)`
- [ ] `archive::leptos_frontend::nav_items_html` — `src/archive/leptos_frontend.rs:150` — `ERROR-SITE-MAP-ERR` — source `state.model.try_lock(…)`
- [ ] `archive::leptos_frontend::nav_items_html` — `src/archive/leptos_frontend.rs:154` — `ERROR-SITE-MAP-ERR` — source `model.to_nav_tree(…)`
- [ ] `archive::leptos_frontend::api_action` — `src/archive/leptos_frontend.rs:1249` — `ERROR-SITE-QUESTION-MARK` — source `body.get(…).and_then(…).ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_action` — `src/archive/leptos_frontend.rs:1258` — `ERROR-SITE-QUESTION-MARK` — source `keymap.entries(…).iter(…).find(…).map(…).ok_or_else(…)`
- [ ] `archive::nav_model::ArchiveNavModel::toggle_expand` — `src/archive/nav_model.rs:558` — `ERROR-SITE-QUESTION-MARK` — source `self.flat.get(…)`
- [ ] `archive::nav_model::ArchiveNavModel::selected_schema_table` — `src/archive/nav_model.rs:667` — `ERROR-SITE-QUESTION-MARK` — source `self.selected(…)`
- [ ] `archive::nav_model::ArchiveNavModel::inspect_request` — `src/archive/nav_model.rs:683` — `ERROR-SITE-QUESTION-MARK` — source `self.selected(…)`
- [ ] `archive::nav_model::ArchiveNavModel::ddl_request` — `src/archive/nav_model.rs:701` — `ERROR-SITE-QUESTION-MARK` — source `self.selected(…)`
- [ ] `archive::nav_model::ArchiveNavModel::stats_request` — `src/archive/nav_model.rs:720` — `ERROR-SITE-QUESTION-MARK` — source `self.selected(…)`
- [ ] `archive::nav_model::ArchiveNavModel::explain_request` — `src/archive/nav_model.rs:739` — `ERROR-SITE-QUESTION-MARK` — source `self.selected(…)`
- [ ] `archive::nav_model::ArchiveNavModel::selected_schema_name` — `src/archive/nav_model.rs:1146` — `ERROR-SITE-QUESTION-MARK` — source `self.selected(…)`
- [ ] `archive::nav_model::ArchiveNavModel::toggle_erd_panel` — `src/archive/nav_model.rs:1167` — `ERROR-SITE-QUESTION-MARK` — source `self.selected_schema_name(…)`
- [ ] `archive::nav_model::ArchiveNavModel::toggle_constraint_panel` — `src/archive/nav_model.rs:1210` — `ERROR-SITE-QUESTION-MARK` — source `self.selected_schema_table(…)`
- [ ] `archive::nav_model::ArchiveNavModel::toggle_index_panel` — `src/archive/nav_model.rs:1260` — `ERROR-SITE-QUESTION-MARK` — source `self.selected_schema_table(…)`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:602` — `ERROR-SITE-QUESTION-MARK` — source `r.try_get(…).ok(…)`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:603` — `ERROR-SITE-QUESTION-MARK` — source `r.try_get(…).ok(…)`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:604` — `ERROR-SITE-QUESTION-MARK` — source `r.try_get(…).ok(…)`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:605` — `ERROR-SITE-QUESTION-MARK` — source `r.try_get(…).ok(…)`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:606` — `ERROR-SITE-QUESTION-MARK` — source `r.try_get(…).ok(…)`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:607` — `ERROR-SITE-QUESTION-MARK` — source `r.try_get(…).ok(…)`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:608` — `ERROR-SITE-QUESTION-MARK` — source `r.try_get(…).ok(…)`
- [ ] `archive::plugins::browse::describe_function` — `src/archive/plugins/browse.rs:503` — `ERROR-SITE-QUESTION-MARK` — source `rows.first(…).ok_or_else(…)`
- [ ] `archive::plugins::inspect::query_foreign_keys` — `src/archive/plugins/inspect.rs:72` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::query_foreign_keys` — `src/archive/plugins/inspect.rs:75` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::query_foreign_keys` — `src/archive/plugins/inspect.rs:78` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::query_foreign_keys` — `src/archive/plugins/inspect.rs:81` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::query_foreign_keys` — `src/archive/plugins/inspect.rs:84` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::query_constraints` — `src/archive/plugins/inspect.rs:136` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::query_constraints` — `src/archive/plugins/inspect.rs:139` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::query_indexes` — `src/archive/plugins/inspect.rs:202` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::query_indexes` — `src/archive/plugins/inspect.rs:205` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::build_ddl` — `src/archive/plugins/inspect.rs:265` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::build_ddl` — `src/archive/plugins/inspect.rs:268` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::get_column_stats_direct` — `src/archive/plugins/inspect.rs:459` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `archive::plugins::inspect::explain_sql_direct` — `src/archive/plugins/inspect.rs:495` — `ERROR-SITE-MAP-ERR` — source `rows.first(…).ok_or_else(…)?.try_get(…)`
- [ ] `archive::plugins::inspect::explain_sql_direct` — `src/archive/plugins/inspect.rs:495` — `ERROR-SITE-QUESTION-MARK` — source `rows.first(…).ok_or_else(…)`
- [ ] `archive::plugins::spatial::extract_geometry` — `src/archive/plugins/spatial.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `row.get(…)`
- [ ] `archive::ratatui_frontend::run_tui` — `src/archive/ratatui_frontend.rs:835` — `ERROR-SITE-MAP-ERR` — source `app.model.to_verified_tree(…)`
- [ ] `archive::ratatui_frontend::run_tui` — `src/archive/ratatui_frontend.rs:839` — `ERROR-SITE-MAP-ERR` — source `app.backend.render(…)`
- [ ] `archive::ratatui_frontend::run_tui` — `src/archive/ratatui_frontend.rs:843` — `ERROR-SITE-MAP-ERR` — source `terminal.draw(…)`
- [ ] `emit_plugin::emit_binary` — `src/emit_plugin.rs:120` — `ERROR-SITE-MATCH-ERR` — source `scaffold.emit_to_disk(…)`
- [ ] `fetch_and_parse::fetch_and_extract` — `src/fetch_and_parse.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `value.pointer(…).ok_or_else(…)`
- [ ] `fetch_and_parse::fetch_and_validate` — `src/fetch_and_parse.rs:111` — `ERROR-SITE-QUESTION-MARK` — source `value.as_object(…).ok_or_else(…)`

#### `opaque`

- [ ] `archive::backend::ArchiveDbBackend::connect` — `src/archive/backend.rs:62` — `ERROR-SITE-MAP-ERR` — source `….map(…)`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:934` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:935` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:960` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:970` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:975` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:976` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:984` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:995` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1006` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1017` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1049` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1083` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1108` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1109` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1118` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::egui_frontend::run_egui` — `src/archive/egui_frontend.rs:1129` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::frontend_utils::build_verified_tree` — `src/archive/frontend_utils.rs:193` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::frontend_utils::build_verified_tree` — `src/archive/frontend_utils.rs:193` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::frontend_utils::build_verified_tree` — `src/archive/frontend_utils.rs:198` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::frontend_utils::build_verified_tree` — `src/archive/frontend_utils.rs:198` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_preview` — `src/archive/leptos_frontend.rs:353` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_preview` — `src/archive/leptos_frontend.rs:353` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_preview` — `src/archive/leptos_frontend.rs:354` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_preview` — `src/archive/leptos_frontend.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_sql` — `src/archive/leptos_frontend.rs:395` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_inspect` — `src/archive/leptos_frontend.rs:462` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_inspect` — `src/archive/leptos_frontend.rs:462` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_inspect` — `src/archive/leptos_frontend.rs:463` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_inspect` — `src/archive/leptos_frontend.rs:463` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_stats` — `src/archive/leptos_frontend.rs:481` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_stats` — `src/archive/leptos_frontend.rs:481` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_stats` — `src/archive/leptos_frontend.rs:482` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_stats` — `src/archive/leptos_frontend.rs:482` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_explain` — `src/archive/leptos_frontend.rs:500` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_explain` — `src/archive/leptos_frontend.rs:500` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_explain` — `src/archive/leptos_frontend.rs:501` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_explain` — `src/archive/leptos_frontend.rs:501` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_history_list` — `src/archive/leptos_frontend.rs:520` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_history_list` — `src/archive/leptos_frontend.rs:520` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_history_append` — `src/archive/leptos_frontend.rs:546` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_history_append` — `src/archive/leptos_frontend.rs:546` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_saved_list` — `src/archive/leptos_frontend.rs:564` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_saved_list` — `src/archive/leptos_frontend.rs:564` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_saved_create` — `src/archive/leptos_frontend.rs:581` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_saved_create` — `src/archive/leptos_frontend.rs:581` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_saved_delete` — `src/archive/leptos_frontend.rs:597` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_saved_delete` — `src/archive/leptos_frontend.rs:597` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_ddl_panel` — `src/archive/leptos_frontend.rs:741` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_explain_panel` — `src/archive/leptos_frontend.rs:786` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_monitor` — `src/archive/leptos_frontend.rs:915` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_monitor` — `src/archive/leptos_frontend.rs:915` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_monitor` — `src/archive/leptos_frontend.rs:916` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_monitor` — `src/archive/leptos_frontend.rs:916` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_monitor` — `src/archive/leptos_frontend.rs:919` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_monitor` — `src/archive/leptos_frontend.rs:919` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_monitor` — `src/archive/leptos_frontend.rs:923` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_monitor` — `src/archive/leptos_frontend.rs:923` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::fetch_monitor_snapshot` — `src/archive/leptos_frontend.rs:965` — `ERROR-SITE-QUESTION-MARK` — source `….ok(…)`
- [ ] `archive::leptos_frontend::fetch_monitor_snapshot` — `src/archive/leptos_frontend.rs:966` — `ERROR-SITE-QUESTION-MARK` — source `….ok(…)`
- [ ] `archive::leptos_frontend::fetch_monitor_snapshot` — `src/archive/leptos_frontend.rs:967` — `ERROR-SITE-QUESTION-MARK` — source `….ok(…)`
- [ ] `archive::leptos_frontend::api_admin` — `src/archive/leptos_frontend.rs:1042` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_admin` — `src/archive/leptos_frontend.rs:1042` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_admin` — `src/archive/leptos_frontend.rs:1043` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_admin` — `src/archive/leptos_frontend.rs:1043` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_admin` — `src/archive/leptos_frontend.rs:1046` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_admin` — `src/archive/leptos_frontend.rs:1046` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_erd` — `src/archive/leptos_frontend.rs:1112` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_erd` — `src/archive/leptos_frontend.rs:1112` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_erd` — `src/archive/leptos_frontend.rs:1113` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_erd` — `src/archive/leptos_frontend.rs:1113` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_erd` — `src/archive/leptos_frontend.rs:1116` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_erd` — `src/archive/leptos_frontend.rs:1116` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_constraints` — `src/archive/leptos_frontend.rs:1143` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_constraints` — `src/archive/leptos_frontend.rs:1143` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_constraints` — `src/archive/leptos_frontend.rs:1144` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_constraints` — `src/archive/leptos_frontend.rs:1144` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_indexes` — `src/archive/leptos_frontend.rs:1162` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_indexes` — `src/archive/leptos_frontend.rs:1162` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_indexes` — `src/archive/leptos_frontend.rs:1163` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_indexes` — `src/archive/leptos_frontend.rs:1163` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_refresh` — `src/archive/leptos_frontend.rs:1184` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `archive::leptos_frontend::api_refresh` — `src/archive/leptos_frontend.rs:1184` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`
- [ ] `archive::leptos_frontend::api_refresh` — `src/archive/leptos_frontend.rs:1185` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_refresh` — `src/archive/leptos_frontend.rs:1185` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_refresh` — `src/archive/leptos_frontend.rs:1188` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_refresh` — `src/archive/leptos_frontend.rs:1188` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_switch_connection` — `src/archive/leptos_frontend.rs:1224` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_switch_connection` — `src/archive/leptos_frontend.rs:1224` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::api_switch_connection` — `src/archive/leptos_frontend.rs:1227` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::api_switch_connection` — `src/archive/leptos_frontend.rs:1227` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::run_browser` — `src/archive/leptos_frontend.rs:1676` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::run_browser` — `src/archive/leptos_frontend.rs:1676` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::leptos_frontend::run_browser` — `src/archive/leptos_frontend.rs:1683` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::leptos_frontend::run_browser` — `src/archive/leptos_frontend.rs:1683` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::nav_tree::build_nav_tree` — `src/archive/nav_tree.rs:194` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::nav_tree::build_nav_tree` — `src/archive/nav_tree.rs:194` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::nav_tree::build_nav_tree` — `src/archive/nav_tree.rs:199` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::nav_tree::build_nav_tree` — `src/archive/nav_tree.rs:199` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:533` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::nav_tree::fetch_erd` — `src/archive/nav_tree.rs:533` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::list_roles` — `src/archive/plugins/admin.rs:273` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::list_roles` — `src/archive/plugins/admin.rs:273` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::list_roles` — `src/archive/plugins/admin.rs:274` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::list_roles` — `src/archive/plugins/admin.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::create_role` — `src/archive/plugins/admin.rs:297` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::create_role` — `src/archive/plugins/admin.rs:297` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::create_role` — `src/archive/plugins/admin.rs:298` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::create_role` — `src/archive/plugins/admin.rs:298` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::drop_role` — `src/archive/plugins/admin.rs:314` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::drop_role` — `src/archive/plugins/admin.rs:314` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::drop_role` — `src/archive/plugins/admin.rs:315` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::drop_role` — `src/archive/plugins/admin.rs:315` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::grant_privilege` — `src/archive/plugins/admin.rs:328` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::grant_privilege` — `src/archive/plugins/admin.rs:328` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::grant_privilege` — `src/archive/plugins/admin.rs:329` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::grant_privilege` — `src/archive/plugins/admin.rs:329` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::revoke_privilege` — `src/archive/plugins/admin.rs:345` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::revoke_privilege` — `src/archive/plugins/admin.rs:345` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::revoke_privilege` — `src/archive/plugins/admin.rs:346` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::revoke_privilege` — `src/archive/plugins/admin.rs:346` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::initiate_backup` — `src/archive/plugins/admin.rs:362` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::initiate_backup` — `src/archive/plugins/admin.rs:362` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::initiate_backup` — `src/archive/plugins/admin.rs:363` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::initiate_backup` — `src/archive/plugins/admin.rs:363` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::list_backups` — `src/archive/plugins/admin.rs:376` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::list_backups` — `src/archive/plugins/admin.rs:376` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::list_backups` — `src/archive/plugins/admin.rs:377` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::list_backups` — `src/archive/plugins/admin.rs:377` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::verify_backup` — `src/archive/plugins/admin.rs:390` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::verify_backup` — `src/archive/plugins/admin.rs:390` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::verify_backup` — `src/archive/plugins/admin.rs:391` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::verify_backup` — `src/archive/plugins/admin.rs:391` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::wal_status` — `src/archive/plugins/admin.rs:404` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::wal_status` — `src/archive/plugins/admin.rs:404` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::wal_status` — `src/archive/plugins/admin.rs:405` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::wal_status` — `src/archive/plugins/admin.rs:405` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::server_version` — `src/archive/plugins/admin.rs:418` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::server_version` — `src/archive/plugins/admin.rs:418` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::server_version` — `src/archive/plugins/admin.rs:419` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::server_version` — `src/archive/plugins/admin.rs:419` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::list_extensions` — `src/archive/plugins/admin.rs:432` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::list_extensions` — `src/archive/plugins/admin.rs:432` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::list_extensions` — `src/archive/plugins/admin.rs:433` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::list_extensions` — `src/archive/plugins/admin.rs:433` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::install_extension` — `src/archive/plugins/admin.rs:446` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::install_extension` — `src/archive/plugins/admin.rs:446` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::install_extension` — `src/archive/plugins/admin.rs:447` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::install_extension` — `src/archive/plugins/admin.rs:447` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::list_settings` — `src/archive/plugins/admin.rs:460` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::list_settings` — `src/archive/plugins/admin.rs:460` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::list_settings` — `src/archive/plugins/admin.rs:461` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::list_settings` — `src/archive/plugins/admin.rs:461` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::reload_config` — `src/archive/plugins/admin.rs:480` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::reload_config` — `src/archive/plugins/admin.rs:480` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::admin::reload_config` — `src/archive/plugins/admin.rs:481` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::admin::reload_config` — `src/archive/plugins/admin.rs:481` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::browse::connect` — `src/archive/plugins/browse.rs:38` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::browse::describe_database` — `src/archive/plugins/browse.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::browse::describe_database` — `src/archive/plugins/browse.rs:109` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::plugins::browse::list_schemas` — `src/archive/plugins/browse.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::browse::list_schemas` — `src/archive/plugins/browse.rs:138` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::browse::list_schemas` — `src/archive/plugins/browse.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::browse::describe_table` — `src/archive/plugins/browse.rs:176` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::browse::describe_table` — `src/archive/plugins/browse.rs:179` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::browse::describe_table` — `src/archive/plugins/browse.rs:179` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::browse::describe_table` — `src/archive/plugins/browse.rs:193` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::browse::describe_table` — `src/archive/plugins/browse.rs:193` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::browse::list_indexes` — `src/archive/plugins/browse.rs:284` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::browse::list_functions` — `src/archive/plugins/browse.rs:413` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::browse::describe_function` — `src/archive/plugins/browse.rs:474` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::browse::list_triggers` — `src/archive/plugins/browse.rs:536` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::browse::list_sequences` — `src/archive/plugins/browse.rs:602` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::browse::list_types` — `src/archive/plugins/browse.rs:654` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::constraint::list_constraints` — `src/archive/plugins/constraint.rs:59` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::constraint::list_constraints` — `src/archive/plugins/constraint.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::constraint::list_constraints` — `src/archive/plugins/constraint.rs:62` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::constraint::list_constraints` — `src/archive/plugins/constraint.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::constraint::verify_constraints` — `src/archive/plugins/constraint.rs:77` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::constraint::verify_constraints` — `src/archive/plugins/constraint.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::constraint::verify_constraints` — `src/archive/plugins/constraint.rs:81` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::constraint::verify_constraints` — `src/archive/plugins/constraint.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::history::HistoryStore::open` — `src/archive/plugins/history.rs:39` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::history::HistoryStore::open` — `src/archive/plugins/history.rs:39` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::history::HistoryStore::open` — `src/archive/plugins/history.rs:44` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::history::HistoryStore::open` — `src/archive/plugins/history.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::history::HistoryStore::append` — `src/archive/plugins/history.rs:76` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::history::HistoryStore::append` — `src/archive/plugins/history.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::history::HistoryStore::append` — `src/archive/plugins/history.rs:94` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::history::HistoryStore::append` — `src/archive/plugins/history.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::history::HistoryStore::recent` — `src/archive/plugins/history.rs:113` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::history::HistoryStore::recent` — `src/archive/plugins/history.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::inspect::connect` — `src/archive/plugins/inspect.rs:22` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::inspect::query_foreign_keys` — `src/archive/plugins/inspect.rs:62` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::inspect::query_foreign_keys` — `src/archive/plugins/inspect.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::inspect::query_constraints` — `src/archive/plugins/inspect.rs:124` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::inspect::query_constraints` — `src/archive/plugins/inspect.rs:124` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::inspect::query_indexes` — `src/archive/plugins/inspect.rs:191` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::inspect::query_indexes` — `src/archive/plugins/inspect.rs:191` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::inspect::build_ddl` — `src/archive/plugins/inspect.rs:255` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::inspect::build_ddl` — `src/archive/plugins/inspect.rs:255` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::inspect::inspect_table_direct` — `src/archive/plugins/inspect.rs:357` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::inspect::generate_ddl_direct` — `src/archive/plugins/inspect.rs:386` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::inspect::generate_ddl_direct` — `src/archive/plugins/inspect.rs:402` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::inspect::get_column_stats_direct` — `src/archive/plugins/inspect.rs:425` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::inspect::get_column_stats_direct` — `src/archive/plugins/inspect.rs:440` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::plugins::inspect::explain_sql_direct` — `src/archive/plugins/inspect.rs:483` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::inspect::explain_sql_direct` — `src/archive/plugins/inspect.rs:487` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::inspect::explain_sql_direct` — `src/archive/plugins/inspect.rs:487` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::storage_stats` — `src/archive/plugins/kv.rs:214` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::storage_stats` — `src/archive/plugins/kv.rs:214` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::compact` — `src/archive/plugins/kv.rs:236` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::compact` — `src/archive/plugins/kv.rs:236` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::check_integrity` — `src/archive/plugins/kv.rs:250` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::check_integrity` — `src/archive/plugins/kv.rs:250` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::scan` — `src/archive/plugins/kv.rs:264` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::scan` — `src/archive/plugins/kv.rs:264` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::range` — `src/archive/plugins/kv.rs:294` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::range` — `src/archive/plugins/kv.rs:294` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::get` — `src/archive/plugins/kv.rs:326` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::get` — `src/archive/plugins/kv.rs:326` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::insert` — `src/archive/plugins/kv.rs:349` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::insert` — `src/archive/plugins/kv.rs:349` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::remove` — `src/archive/plugins/kv.rs:370` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::remove` — `src/archive/plugins/kv.rs:370` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::create_snapshot` — `src/archive/plugins/kv.rs:383` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::create_snapshot` — `src/archive/plugins/kv.rs:383` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::list_snapshots` — `src/archive/plugins/kv.rs:401` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::list_snapshots` — `src/archive/plugins/kv.rs:401` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::drop_snapshot` — `src/archive/plugins/kv.rs:425` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::drop_snapshot` — `src/archive/plugins/kv.rs:425` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::kv::restore_snapshot` — `src/archive/plugins/kv.rs:442` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::kv::restore_snapshot` — `src/archive/plugins/kv.rs:442` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::active_sessions` — `src/archive/plugins/monitor.rs:219` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::active_sessions` — `src/archive/plugins/monitor.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::active_sessions` — `src/archive/plugins/monitor.rs:220` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::active_sessions` — `src/archive/plugins/monitor.rs:220` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::slow_queries` — `src/archive/plugins/monitor.rs:233` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::slow_queries` — `src/archive/plugins/monitor.rs:233` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::slow_queries` — `src/archive/plugins/monitor.rs:235` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::slow_queries` — `src/archive/plugins/monitor.rs:235` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::lock_waits` — `src/archive/plugins/monitor.rs:248` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::lock_waits` — `src/archive/plugins/monitor.rs:248` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::lock_waits` — `src/archive/plugins/monitor.rs:249` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::lock_waits` — `src/archive/plugins/monitor.rs:249` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::cache_hit_ratio` — `src/archive/plugins/monitor.rs:269` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::cache_hit_ratio` — `src/archive/plugins/monitor.rs:269` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::cache_hit_ratio` — `src/archive/plugins/monitor.rs:270` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::cache_hit_ratio` — `src/archive/plugins/monitor.rs:270` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::table_bloat` — `src/archive/plugins/monitor.rs:283` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::table_bloat` — `src/archive/plugins/monitor.rs:283` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::table_bloat` — `src/archive/plugins/monitor.rs:284` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::table_bloat` — `src/archive/plugins/monitor.rs:284` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::index_usage` — `src/archive/plugins/monitor.rs:304` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::index_usage` — `src/archive/plugins/monitor.rs:304` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::index_usage` — `src/archive/plugins/monitor.rs:305` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::index_usage` — `src/archive/plugins/monitor.rs:305` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::list_roles` — `src/archive/plugins/monitor.rs:325` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::list_roles` — `src/archive/plugins/monitor.rs:325` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::list_roles` — `src/archive/plugins/monitor.rs:326` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::list_roles` — `src/archive/plugins/monitor.rs:326` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::initiate_backup` — `src/archive/plugins/monitor.rs:339` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::initiate_backup` — `src/archive/plugins/monitor.rs:339` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::initiate_backup` — `src/archive/plugins/monitor.rs:340` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::initiate_backup` — `src/archive/plugins/monitor.rs:340` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::list_backups` — `src/archive/plugins/monitor.rs:353` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::list_backups` — `src/archive/plugins/monitor.rs:353` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::list_backups` — `src/archive/plugins/monitor.rs:354` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::list_backups` — `src/archive/plugins/monitor.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::list_settings` — `src/archive/plugins/monitor.rs:367` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::list_settings` — `src/archive/plugins/monitor.rs:367` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::monitor::list_settings` — `src/archive/plugins/monitor.rs:368` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::monitor::list_settings` — `src/archive/plugins/monitor.rs:368` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::connect` — `src/archive/plugins/query.rs:32` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::execute` — `src/archive/plugins/query.rs:175` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::query::execute` — `src/archive/plugins/query.rs:177` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::execute` — `src/archive/plugins/query.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::preview_table` — `src/archive/plugins/query.rs:198` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::query::preview_table` — `src/archive/plugins/query.rs:208` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::preview_table` — `src/archive/plugins/query.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::edit_row` — `src/archive/plugins/query.rs:343` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `archive::plugins::query::edit_row` — `src/archive/plugins/query.rs:345` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::edit_row` — `src/archive/plugins/query.rs:345` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::edit_row` — `src/archive/plugins/query.rs:354` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::edit_row` — `src/archive/plugins/query.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::edit_row` — `src/archive/plugins/query.rs:360` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::edit_row` — `src/archive/plugins/query.rs:360` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::preview_table_direct` — `src/archive/plugins/query.rs:408` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::preview_table_direct` — `src/archive/plugins/query.rs:408` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::preview_table_direct` — `src/archive/plugins/query.rs:422` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::preview_table_direct` — `src/archive/plugins/query.rs:422` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::execute_sql_direct` — `src/archive/plugins/query.rs:440` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::execute_sql_direct` — `src/archive/plugins/query.rs:440` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::query::execute_sql_direct` — `src/archive/plugins/query.rs:446` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::query::execute_sql_direct` — `src/archive/plugins/query.rs:446` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::replication::slot_lag` — `src/archive/plugins/replication.rs:68` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::replication::slot_lag` — `src/archive/plugins/replication.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::replication::slot_lag` — `src/archive/plugins/replication.rs:71` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::replication::slot_lag` — `src/archive/plugins/replication.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::replication::list_publications` — `src/archive/plugins/replication.rs:86` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::replication::list_publications` — `src/archive/plugins/replication.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::replication::list_publications` — `src/archive/plugins/replication.rs:89` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::replication::list_publications` — `src/archive/plugins/replication.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::replication::list_subscriptions` — `src/archive/plugins/replication.rs:104` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::replication::list_subscriptions` — `src/archive/plugins/replication.rs:104` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::replication::list_subscriptions` — `src/archive/plugins/replication.rs:107` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::replication::list_subscriptions` — `src/archive/plugins/replication.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::replication::streaming_status` — `src/archive/plugins/replication.rs:122` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::replication::streaming_status` — `src/archive/plugins/replication.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::replication::streaming_status` — `src/archive/plugins/replication.rs:125` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::replication::streaming_status` — `src/archive/plugins/replication.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::routine::list_functions` — `src/archive/plugins/routine.rs:66` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::routine::list_functions` — `src/archive/plugins/routine.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::routine::list_functions` — `src/archive/plugins/routine.rs:69` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::routine::list_functions` — `src/archive/plugins/routine.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::routine::list_procedures` — `src/archive/plugins/routine.rs:84` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::routine::list_procedures` — `src/archive/plugins/routine.rs:84` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::routine::list_procedures` — `src/archive/plugins/routine.rs:87` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::routine::list_procedures` — `src/archive/plugins/routine.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::routine::routine_info` — `src/archive/plugins/routine.rs:102` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::routine::routine_info` — `src/archive/plugins/routine.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::routine::routine_info` — `src/archive/plugins/routine.rs:105` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::routine::routine_info` — `src/archive/plugins/routine.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::saved::SavedQueryStore::open` — `src/archive/plugins/saved.rs:36` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::saved::SavedQueryStore::open` — `src/archive/plugins/saved.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::saved::SavedQueryStore::open` — `src/archive/plugins/saved.rs:41` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::saved::SavedQueryStore::open` — `src/archive/plugins/saved.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::saved::SavedQueryStore::save` — `src/archive/plugins/saved.rs:69` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::saved::SavedQueryStore::save` — `src/archive/plugins/saved.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::saved::SavedQueryStore::save` — `src/archive/plugins/saved.rs:79` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::saved::SavedQueryStore::save` — `src/archive/plugins/saved.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::saved::SavedQueryStore::save` — `src/archive/plugins/saved.rs:91` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::saved::SavedQueryStore::save` — `src/archive/plugins/saved.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::saved::SavedQueryStore::delete` — `src/archive/plugins/saved.rs:113` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::saved::SavedQueryStore::delete` — `src/archive/plugins/saved.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::saved::SavedQueryStore::all` — `src/archive/plugins/saved.rs:128` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::saved::SavedQueryStore::all` — `src/archive/plugins/saved.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::security::tls_status` — `src/archive/plugins/security.rs:62` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::security::tls_status` — `src/archive/plugins/security.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::security::tls_status` — `src/archive/plugins/security.rs:65` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::security::tls_status` — `src/archive/plugins/security.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::security::security_settings` — `src/archive/plugins/security.rs:80` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::security::security_settings` — `src/archive/plugins/security.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::security::security_settings` — `src/archive/plugins/security.rs:83` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::security::security_settings` — `src/archive/plugins/security.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::security::enable_rls` — `src/archive/plugins/security.rs:98` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::security::enable_rls` — `src/archive/plugins/security.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::plugins::security::enable_rls` — `src/archive/plugins/security.rs:106` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `archive::plugins::security::enable_rls` — `src/archive/plugins/security.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:509` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:510` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:549` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:550` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:572` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:584` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:596` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:608` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:640` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:675` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:699` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:713` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::ratatui_frontend::spawn_fetch_task` — `src/archive/ratatui_frontend.rs:725` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `archive::types::ExplainPlan::parse_explain_output` — `src/archive/types.rs:714` — `ERROR-SITE-RETURN-ERR` — source `….to_string(…)`
- [ ] `bin::archive::main` — `src/bin/archive.rs:152` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:159` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:168` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:178` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:189` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:199` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `bin::archive::main` — `src/bin/archive.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `fetch_and_parse::fetch_and_extract` — `src/fetch_and_parse.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `fetch_and_parse::fetch_and_validate` — `src/fetch_and_parse.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `fetch_and_parse::http_get` — `src/fetch_and_parse.rs:139` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fetch_and_parse::http_get` — `src/fetch_and_parse.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fetch_and_parse::http_get` — `src/fetch_and_parse.rs:146` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `ledger::typestate::Transfer::validate` — `src/ledger/typestate.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `ledger::typestate::Transfer::commit` — `src/ledger/typestate.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `ledger::typestate::Transfer::commit` — `src/ledger/typestate.rs:221` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `ledger::typestate::Transfer::commit` — `src/ledger/typestate.rs:233` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `ledger::typestate::Transfer::commit` — `src/ledger/typestate.rs:245` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `ledger::typestate::Transfer::commit` — `src/ledger/typestate.rs:248` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `ledger::typestate::Transfer::commit` — `src/ledger/typestate.rs:257` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `secure_fetch::secure_fetch` — `src/secure_fetch.rs:134` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `secure_fetch::secure_fetch` — `src/secure_fetch.rs:134` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `secure_fetch::secure_fetch` — `src/secure_fetch.rs:143` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `secure_fetch::secure_fetch` — `src/secure_fetch.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `secure_fetch::validated_api_call` — `src/secure_fetch.rs:195` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `secure_fetch::validated_api_call` — `src/secure_fetch.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `secure_fetch::validated_api_call` — `src/secure_fetch.rs:201` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `secure_fetch::validated_api_call` — `src/secure_fetch.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`

#### `unknown`

- [ ] `archive::plugins::inspect::inspect_table_direct` — `src/archive/plugins/inspect.rs:360` — `ERROR-SITE-MAP-ERR` — source `try_join!(…)`
- [ ] `archive::plugins::inspect::generate_ddl_direct` — `src/archive/plugins/inspect.rs:389` — `ERROR-SITE-MAP-ERR` — source `try_join!(…)`
- [ ] `archive::ratatui_frontend::run_tui` — `src/archive/ratatui_frontend.rs:785` — `ERROR-SITE-MAP-ERR` — source `execute!(…)`
- [ ] `archive::ratatui_frontend::run_tui` — `src/archive/ratatui_frontend.rs:900` — `ERROR-SITE-MAP-ERR` — source `execute!(…)`

#### `unknown-return`

- [ ] `archive::leptos_frontend::api_export` — `src/archive/leptos_frontend.rs:616` — `ERROR-SITE-RETURN-ERR` — source `ApiError::bad_request(…)`
- [ ] `archive::leptos_frontend::api_switch_connection` — `src/archive/leptos_frontend.rs:1216` — `ERROR-SITE-RETURN-ERR` — source `ApiError::bad_request(…)`
- [ ] `archive::plugins::query::edit_row` — `src/archive/plugins/query.rs:340` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `fetch_and_parse::fetch_and_validate` — `src/fetch_and_parse.rs:123` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`

### ERROR-ORIGIN-OTHER

#### `ArchiveKvBackend`

- [ ] `archive::plugins::kv::open` — `src/archive/plugins/kv.rs:36` — `ERROR-SITE-MAP-ERR` — source `ArchiveKvBackend::open(…)`
- [ ] `bin::archive::main` — `src/bin/archive.rs:193` — `ERROR-SITE-QUESTION-MARK` — source `ArchiveKvBackend::open_from_env(…)`

#### `HeaderValue`

- [ ] `archive::leptos_frontend::api_export` — `src/archive/leptos_frontend.rs:632` — `ERROR-SITE-MAP-ERR` — source `HeaderValue::from_str(…)`

#### `RedbBackend`

- [ ] `archive::backend::ArchiveKvBackend::open` — `src/archive/backend.rs:1069` — `ERROR-SITE-MAP-ERR` — source `RedbBackend::open(…).map(…)`
- [ ] `archive::backend::ArchiveKvBackend::in_memory` — `src/archive/backend.rs:1076` — `ERROR-SITE-MAP-ERR` — source `RedbBackend::in_memory(…).map(…)`

#### `Self`

- [ ] `archive::backend::ArchiveKvBackend::open_from_env` — `src/archive/backend.rs:1103` — `ERROR-SITE-QUESTION-MARK` — source `Self::open(…)`

#### `Terminal`

- [ ] `archive::ratatui_frontend::run_tui` — `src/archive/ratatui_frontend.rs:790` — `ERROR-SITE-MAP-ERR` — source `Terminal::new(…)`

#### `dirs`

- [ ] `archive::plugins::history::history_db_path` — `src/archive/plugins/history.rs:178` — `ERROR-SITE-QUESTION-MARK` — source `dirs::config_dir(…).ok_or_else(…)`
- [ ] `archive::plugins::saved::saved_db_path` — `src/archive/plugins/saved.rs:191` — `ERROR-SITE-QUESTION-MARK` — source `dirs::config_dir(…).ok_or_else(…)`

#### `elicitation`

- [ ] `emit_plugin::emit_binary` — `src/emit_plugin.rs:103` — `ERROR-SITE-MATCH-ERR` — source `elicitation::emit_code::dispatch_emit(…)`
- [ ] `emit_plugin::emit_binary` — `src/emit_plugin.rs:137` — `ERROR-SITE-MATCH-ERR` — source `elicitation::emit_code::compile(…)`

#### `serde_json`

- [ ] `archive::leptos_frontend::api_inspect` — `src/archive/leptos_frontend.rs:471` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_value(…)`
- [ ] `archive::leptos_frontend::api_stats` — `src/archive/leptos_frontend.rs:490` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_value(…)`
- [ ] `archive::leptos_frontend::api_history_list` — `src/archive/leptos_frontend.rs:534` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_value(…)`
- [ ] `archive::leptos_frontend::api_saved_list` — `src/archive/leptos_frontend.rs:569` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_value(…)`
- [ ] `archive::types::ExplainPlan::parse_explain_output` — `src/archive/types.rs:711` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `fetch_and_parse::fetch_and_extract` — `src/fetch_and_parse.rs:82` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `fetch_and_parse::fetch_and_validate` — `src/fetch_and_parse.rs:108` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`

#### `std`

- [ ] `archive::backend::ArchiveKvBackend::open_from_env` — `src/archive/backend.rs:1092` — `ERROR-SITE-MAP-ERR` — source `std::fs::create_dir_all(…)`
- [ ] `archive::plugins::history::HistoryStore::open` — `src/archive/plugins/history.rs:32` — `ERROR-SITE-MAP-ERR` — source `std::fs::create_dir_all(…)`
- [ ] `archive::plugins::saved::SavedQueryStore::open` — `src/archive/plugins/saved.rs:29` — `ERROR-SITE-MAP-ERR` — source `std::fs::create_dir_all(…)`

## `elicit_sqlx`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `backend::list_tables_impl` — `src/backend.rs:230` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::fetch_columns` — `src/backend.rs:258` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::fetch_columns` — `src/backend.rs:259` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::fetch_columns` — `src/backend.rs:260` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::server_version` — `src/backend.rs:368` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_settings` — `src/backend.rs:381` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_settings` — `src/backend.rs:382` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_extensions` — `src/backend.rs:397` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_databases` — `src/backend.rs:467` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::database_size` — `src/backend.rs:497` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_schemas` — `src/backend.rs:551` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::commit` — `src/backend.rs:916` — `ERROR-SITE-QUESTION-MARK` — source `conn_opt.as_mut(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::rollback` — `src/backend.rs:939` — `ERROR-SITE-QUESTION-MARK` — source `conn_opt.as_mut(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::savepoint` — `src/backend.rs:958` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::savepoint` — `src/backend.rs:964` — `ERROR-SITE-QUESTION-MARK` — source `conn_opt.as_mut(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::rollback_to_savepoint` — `src/backend.rs:986` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::rollback_to_savepoint` — `src/backend.rs:992` — `ERROR-SITE-QUESTION-MARK` — source `conn_opt.as_mut(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::list_indexes` — `src/backend.rs:1053` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_indexes` — `src/backend.rs:1054` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_roles` — `src/backend.rs:1133` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::table_bloat` — `src/backend.rs:1242` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::index_usage` — `src/backend.rs:1265` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::lock_waits` — `src/backend.rs:1288` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::lock_waits` — `src/backend.rs:1289` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::define_trigger_when` — `src/backend.rs:1679` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_functions` — `src/backend.rs:1712` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_procedures` — `src/backend.rs:1749` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_constraints` — `src/backend.rs:1996` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::list_constraints` — `src/backend.rs:1997` — `ERROR-SITE-MAP-ERR` — source `row.try_get(…)`
- [ ] `backend::SqlxDbBackend::set_transaction_isolation` — `src/backend.rs:2254` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::set_transaction_isolation` — `src/backend.rs:2260` — `ERROR-SITE-QUESTION-MARK` — source `conn_opt.as_mut(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::idle_transaction_sessions` — `src/backend.rs:2480` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `backend::SqlxDbBackend::security_settings` — `src/backend.rs:2502` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `backend::SqlxDbBackend::security_settings` — `src/backend.rs:2503` — `ERROR-SITE-MAP-ERR` — source `r.try_get(…)`
- [ ] `column::AnyColumn::serialize` — `src/column.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `column::AnyColumn::serialize` — `src/column.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `column::AnyColumn::serialize` — `src/column.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `column::AnyColumn::serialize` — `src/column.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `error::SqlxError::serialize` — `src/error.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `error::SqlxError::serialize` — `src/error.rs:47` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `error::SqlxError::serialize` — `src/error.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `type_info::AnyTypeInfo::serialize` — `src/type_info.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_map(…)`
- [ ] `type_info::AnyTypeInfo::serialize` — `src/type_info.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `type_info::AnyTypeInfo::serialize` — `src/type_info.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `map.serialize_entry(…)`
- [ ] `workflow::wf_tx_execute` — `src/workflow.rs:882` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`
- [ ] `workflow::wf_tx_fetch_all` — `src/workflow.rs:913` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`
- [ ] `workflow::wf_tx_fetch_one` — `src/workflow.rs:942` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`
- [ ] `workflow::wf_tx_fetch_optional` — `src/workflow.rs:969` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_execute` — `src/workflow.rs:1746` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_all_data` — `src/workflow.rs:1782` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_one_data` — `src/workflow.rs:1815` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_optional_data` — `src/workflow.rs:1845` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`

#### `opaque`

- [ ] `backend::list_tables_impl` — `src/backend.rs:219` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::list_tables_impl` — `src/backend.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::list_tables_impl` — `src/backend.rs:231` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `backend::fetch_columns` — `src/backend.rs:244` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::fetch_columns` — `src/backend.rs:244` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::connect` — `src/backend.rs:296` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `backend::SqlxDbBackend::connect` — `src/backend.rs:313` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::connect` — `src/backend.rs:313` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_sessions` — `src/backend.rs:332` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_sessions` — `src/backend.rs:332` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::terminate_session` — `src/backend.rs:348` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::terminate_session` — `src/backend.rs:348` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::server_version` — `src/backend.rs:364` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::server_version` — `src/backend.rs:364` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_settings` — `src/backend.rs:375` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_settings` — `src/backend.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_extensions` — `src/backend.rs:392` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_extensions` — `src/backend.rs:392` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::install_extension` — `src/backend.rs:406` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::install_extension` — `src/backend.rs:406` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::reload_config` — `src/backend.rs:417` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::reload_config` — `src/backend.rs:417` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_database` — `src/backend.rs:436` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_database` — `src/backend.rs:436` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_database` — `src/backend.rs:448` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_database` — `src/backend.rs:448` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_databases` — `src/backend.rs:459` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_databases` — `src/backend.rs:459` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::rename_database` — `src/backend.rs:480` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::rename_database` — `src/backend.rs:480` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::database_size` — `src/backend.rs:492` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::database_size` — `src/backend.rs:492` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_schema` — `src/backend.rs:513` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_schema` — `src/backend.rs:513` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_schema` — `src/backend.rs:530` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_schema` — `src/backend.rs:530` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_schemas` — `src/backend.rs:541` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_schemas` — `src/backend.rs:541` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::schema_info` — `src/backend.rs:560` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::schema_info` — `src/backend.rs:560` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::schema_info` — `src/backend.rs:573` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `backend::SqlxDbBackend::create_table` — `src/backend.rs:612` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_table` — `src/backend.rs:612` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_table` — `src/backend.rs:633` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_table` — `src/backend.rs:633` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::inspect_table` — `src/backend.rs:656` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::inspect_table` — `src/backend.rs:656` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::inspect_table` — `src/backend.rs:672` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `backend::SqlxDbBackend::add_column` — `src/backend.rs:702` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::add_column` — `src/backend.rs:702` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_column` — `src/backend.rs:719` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_column` — `src/backend.rs:719` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::rename_table` — `src/backend.rs:736` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::rename_table` — `src/backend.rs:736` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::truncate_table` — `src/backend.rs:752` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::truncate_table` — `src/backend.rs:752` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::execute` — `src/backend.rs:774` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::execute` — `src/backend.rs:774` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::query_rows` — `src/backend.rs:789` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::query_rows` — `src/backend.rs:789` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::explain` — `src/backend.rs:810` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::explain` — `src/backend.rs:810` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:846` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:846` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:847` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:847` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:852` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:852` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:857` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:857` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:859` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::execute_in_transaction` — `src/backend.rs:859` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin` — `src/backend.rs:878` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin` — `src/backend.rs:878` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin` — `src/backend.rs:879` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin` — `src/backend.rs:879` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin` — `src/backend.rs:884` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin` — `src/backend.rs:884` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::commit` — `src/backend.rs:909` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `backend::SqlxDbBackend::commit` — `src/backend.rs:909` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::commit` — `src/backend.rs:919` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::commit` — `src/backend.rs:919` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::rollback` — `src/backend.rs:932` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `backend::SqlxDbBackend::rollback` — `src/backend.rs:932` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::rollback` — `src/backend.rs:942` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::rollback` — `src/backend.rs:942` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::savepoint` — `src/backend.rs:967` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::savepoint` — `src/backend.rs:967` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::rollback_to_savepoint` — `src/backend.rs:995` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::rollback_to_savepoint` — `src/backend.rs:995` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_index` — `src/backend.rs:1018` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_index` — `src/backend.rs:1018` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_index` — `src/backend.rs:1030` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_index` — `src/backend.rs:1030` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_indexes` — `src/backend.rs:1042` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_indexes` — `src/backend.rs:1042` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::reindex` — `src/backend.rs:1073` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::reindex` — `src/backend.rs:1073` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_role` — `src/backend.rs:1100` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_role` — `src/backend.rs:1100` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_role` — `src/backend.rs:1112` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_role` — `src/backend.rs:1112` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_roles` — `src/backend.rs:1123` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_roles` — `src/backend.rs:1123` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::grant` — `src/backend.rs:1159` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::grant` — `src/backend.rs:1159` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::revoke` — `src/backend.rs:1182` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::revoke` — `src/backend.rs:1182` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::active_sessions` — `src/backend.rs:1201` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::active_sessions` — `src/backend.rs:1201` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::slow_queries` — `src/backend.rs:1217` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::slow_queries` — `src/backend.rs:1217` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::table_bloat` — `src/backend.rs:1230` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::table_bloat` — `src/backend.rs:1230` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::index_usage` — `src/backend.rs:1254` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::index_usage` — `src/backend.rs:1254` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::lock_waits` — `src/backend.rs:1276` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::lock_waits` — `src/backend.rs:1276` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::cache_hit_ratio` — `src/backend.rs:1299` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::cache_hit_ratio` — `src/backend.rs:1299` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::initiate_backup` — `src/backend.rs:1322` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::initiate_backup` — `src/backend.rs:1322` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_backups` — `src/backend.rs:1334` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_backups` — `src/backend.rs:1334` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::verify_backup` — `src/backend.rs:1350` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::verify_backup` — `src/backend.rs:1350` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::wal_status` — `src/backend.rs:1361` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::wal_status` — `src/backend.rs:1361` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_function` — `src/backend.rs:1397` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_function` — `src/backend.rs:1397` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_function` — `src/backend.rs:1414` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_function` — `src/backend.rs:1414` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::alter_function` — `src/backend.rs:1446` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::alter_function` — `src/backend.rs:1446` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_procedure` — `src/backend.rs:1474` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_procedure` — `src/backend.rs:1474` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_procedure` — `src/backend.rs:1491` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_procedure` — `src/backend.rs:1491` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::declare_parallel_safe` — `src/backend.rs:1508` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::declare_parallel_safe` — `src/backend.rs:1508` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::declare_parallel_restricted` — `src/backend.rs:1530` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::declare_parallel_restricted` — `src/backend.rs:1530` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::declare_parallel_unsafe` — `src/backend.rs:1552` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::declare_parallel_unsafe` — `src/backend.rs:1552` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::set_security_definer` — `src/backend.rs:1574` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::set_security_definer` — `src/backend.rs:1574` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::set_security_invoker` — `src/backend.rs:1596` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::set_security_invoker` — `src/backend.rs:1596` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::execute_anonymous_block` — `src/backend.rs:1612` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::execute_anonymous_block` — `src/backend.rs:1612` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_trigger_function` — `src/backend.rs:1640` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_trigger_function` — `src/backend.rs:1640` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::define_trigger_when` — `src/backend.rs:1672` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::define_trigger_when` — `src/backend.rs:1672` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_functions` — `src/backend.rs:1697` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_functions` — `src/backend.rs:1697` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_procedures` — `src/backend.rs:1734` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_procedures` — `src/backend.rs:1734` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::routine_info` — `src/backend.rs:1777` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::routine_info` — `src/backend.rs:1777` — `ERROR-SITE-OK-OR` — source `….map_err(…)?`
- [ ] `backend::SqlxDbBackend::routine_info` — `src/backend.rs:1777` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::routine_info` — `src/backend.rs:1777` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)?.ok_or_else(…)`
- [ ] `backend::SqlxDbBackend::add_check_constraint` — `src/backend.rs:1836` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::add_check_constraint` — `src/backend.rs:1836` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::add_primary_key` — `src/backend.rs:1858` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::add_primary_key` — `src/backend.rs:1858` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::add_unique_constraint` — `src/backend.rs:1889` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::add_unique_constraint` — `src/backend.rs:1889` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::add_foreign_key` — `src/backend.rs:1921` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::add_foreign_key` — `src/backend.rs:1921` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::add_not_null` — `src/backend.rs:1945` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::add_not_null` — `src/backend.rs:1945` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_constraint` — `src/backend.rs:1962` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_constraint` — `src/backend.rs:1962` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::list_constraints` — `src/backend.rs:1983` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::list_constraints` — `src/backend.rs:1983` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::verify_constraints` — `src/backend.rs:2014` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::verify_constraints` — `src/backend.rs:2014` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_committed` — `src/backend.rs:2039` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_committed` — `src/backend.rs:2039` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_committed` — `src/backend.rs:2040` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_committed` — `src/backend.rs:2040` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_committed` — `src/backend.rs:2044` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_committed` — `src/backend.rs:2044` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_repeatable_read` — `src/backend.rs:2072` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_repeatable_read` — `src/backend.rs:2072` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_repeatable_read` — `src/backend.rs:2073` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_repeatable_read` — `src/backend.rs:2073` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_repeatable_read` — `src/backend.rs:2077` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_repeatable_read` — `src/backend.rs:2077` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_serializable` — `src/backend.rs:2105` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_serializable` — `src/backend.rs:2105` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_serializable` — `src/backend.rs:2106` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_serializable` — `src/backend.rs:2106` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_serializable` — `src/backend.rs:2110` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_serializable` — `src/backend.rs:2110` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_uncommitted` — `src/backend.rs:2138` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_uncommitted` — `src/backend.rs:2138` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_uncommitted` — `src/backend.rs:2139` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_uncommitted` — `src/backend.rs:2139` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_uncommitted` — `src/backend.rs:2143` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_uncommitted` — `src/backend.rs:2143` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_only` — `src/backend.rs:2172` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_only` — `src/backend.rs:2172` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_only` — `src/backend.rs:2173` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_only` — `src/backend.rs:2173` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_only` — `src/backend.rs:2178` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_only` — `src/backend.rs:2178` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_write` — `src/backend.rs:2207` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_write` — `src/backend.rs:2207` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_write` — `src/backend.rs:2208` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_write` — `src/backend.rs:2208` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::begin_read_write` — `src/backend.rs:2213` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::begin_read_write` — `src/backend.rs:2213` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::set_session_isolation` — `src/backend.rs:2235` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::set_session_isolation` — `src/backend.rs:2235` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::set_transaction_isolation` — `src/backend.rs:2263` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::set_transaction_isolation` — `src/backend.rs:2263` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::enforce_tls` — `src/backend.rs:2286` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::enforce_tls` — `src/backend.rs:2286` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::enable_row_level_security` — `src/backend.rs:2324` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::enable_row_level_security` — `src/backend.rs:2324` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::define_rls_policy` — `src/backend.rs:2350` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::define_rls_policy` — `src/backend.rs:2350` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::enforce_session_timeout` — `src/backend.rs:2377` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::enforce_session_timeout` — `src/backend.rs:2377` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::verify_audit_log_integrity` — `src/backend.rs:2403` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::verify_audit_log_integrity` — `src/backend.rs:2403` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::apply_least_privilege` — `src/backend.rs:2417` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::apply_least_privilege` — `src/backend.rs:2417` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::tls_status` — `src/backend.rs:2432` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::tls_status` — `src/backend.rs:2432` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::idle_transaction_sessions` — `src/backend.rs:2469` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::idle_transaction_sessions` — `src/backend.rs:2469` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::security_settings` — `src/backend.rs:2490` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::security_settings` — `src/backend.rs:2490` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_publication` — `src/backend.rs:2534` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_publication` — `src/backend.rs:2534` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_subscription` — `src/backend.rs:2566` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_subscription` — `src/backend.rs:2566` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_physical_slot` — `src/backend.rs:2589` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_physical_slot` — `src/backend.rs:2589` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::create_logical_slot` — `src/backend.rs:2625` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::create_logical_slot` — `src/backend.rs:2625` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::drop_slot` — `src/backend.rs:2658` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::drop_slot` — `src/backend.rs:2658` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::configure_streaming_replication` — `src/backend.rs:2680` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::configure_streaming_replication` — `src/backend.rs:2680` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `backend::SqlxDbBackend::configure_logical_replication` — `src/backend.rs:2705` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `backend::SqlxDbBackend::configure_logical_replication` — `src/backend.rs:2705` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `context::connect` — `src/context.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `plugin::open_pool` — `src/plugin.rs:70` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `plugin::SqlxPlugin::call_tool` — `src/plugin.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `plugin::SqlxPlugin::call_tool` — `src/plugin.rs:129` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugin::SqlxPlugin::call_tool` — `src/plugin.rs:145` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugin::SqlxPlugin::call_tool` — `src/plugin.rs:161` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `plugin::SqlxPlugin::call_tool` — `src/plugin.rs:174` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `workflow::wf_connect` — `src/workflow.rs:658` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_connect` — `src/workflow.rs:658` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_execute` — `src/workflow.rs:698` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_execute` — `src/workflow.rs:698` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_fetch_all` — `src/workflow.rs:725` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_fetch_all` — `src/workflow.rs:725` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_fetch_one` — `src/workflow.rs:750` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_fetch_one` — `src/workflow.rs:750` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_fetch_optional` — `src/workflow.rs:773` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_fetch_optional` — `src/workflow.rs:773` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_begin` — `src/workflow.rs:794` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::wf_begin` — `src/workflow.rs:794` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::wf_begin` — `src/workflow.rs:806` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_begin` — `src/workflow.rs:806` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_commit` — `src/workflow.rs:831` — `ERROR-SITE-OK-OR` — source `….take(…)`
- [ ] `workflow::wf_commit` — `src/workflow.rs:831` — `ERROR-SITE-QUESTION-MARK` — source `….take(…).ok_or_else(…)`
- [ ] `workflow::wf_commit` — `src/workflow.rs:837` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_commit` — `src/workflow.rs:837` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_rollback` — `src/workflow.rs:858` — `ERROR-SITE-OK-OR` — source `….take(…)`
- [ ] `workflow::wf_rollback` — `src/workflow.rs:858` — `ERROR-SITE-QUESTION-MARK` — source `….take(…).ok_or_else(…)`
- [ ] `workflow::wf_rollback` — `src/workflow.rs:864` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_rollback` — `src/workflow.rs:864` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_tx_execute` — `src/workflow.rs:885` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_tx_execute` — `src/workflow.rs:885` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_tx_fetch_all` — `src/workflow.rs:916` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_tx_fetch_all` — `src/workflow.rs:916` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_tx_fetch_one` — `src/workflow.rs:945` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_tx_fetch_one` — `src/workflow.rs:945` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::wf_tx_fetch_optional` — `src/workflow.rs:972` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::wf_tx_fetch_optional` — `src/workflow.rs:972` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::connect_with` — `src/workflow.rs:1534` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::connect_with` — `src/workflow.rs:1534` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::disconnect` — `src/workflow.rs:1542` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `workflow::SqlxWorkflowPlugin::disconnect` — `src/workflow.rs:1542` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or(…)`
- [ ] `workflow::SqlxWorkflowPlugin::execute` — `src/workflow.rs:1560` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::execute` — `src/workflow.rs:1560` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::execute` — `src/workflow.rs:1568` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::execute` — `src/workflow.rs:1568` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_all_data` — `src/workflow.rs:1592` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_all_data` — `src/workflow.rs:1592` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_all_data` — `src/workflow.rs:1600` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_all_data` — `src/workflow.rs:1600` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_one_data` — `src/workflow.rs:1621` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_one_data` — `src/workflow.rs:1621` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_one_data` — `src/workflow.rs:1629` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_one_data` — `src/workflow.rs:1629` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_optional_data` — `src/workflow.rs:1647` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_optional_data` — `src/workflow.rs:1647` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_optional_data` — `src/workflow.rs:1655` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::fetch_optional_data` — `src/workflow.rs:1655` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::begin` — `src/workflow.rs:1671` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::begin` — `src/workflow.rs:1671` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::begin` — `src/workflow.rs:1679` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::begin` — `src/workflow.rs:1679` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::commit` — `src/workflow.rs:1691` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `workflow::SqlxWorkflowPlugin::commit` — `src/workflow.rs:1691` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::commit` — `src/workflow.rs:1698` — `ERROR-SITE-OK-OR` — source `….take(…)`
- [ ] `workflow::SqlxWorkflowPlugin::commit` — `src/workflow.rs:1698` — `ERROR-SITE-QUESTION-MARK` — source `….take(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::commit` — `src/workflow.rs:1704` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::commit` — `src/workflow.rs:1704` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::rollback` — `src/workflow.rs:1713` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `workflow::SqlxWorkflowPlugin::rollback` — `src/workflow.rs:1713` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::rollback` — `src/workflow.rs:1720` — `ERROR-SITE-OK-OR` — source `….take(…)`
- [ ] `workflow::SqlxWorkflowPlugin::rollback` — `src/workflow.rs:1720` — `ERROR-SITE-QUESTION-MARK` — source `….take(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::rollback` — `src/workflow.rs:1726` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::rollback` — `src/workflow.rs:1726` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_execute` — `src/workflow.rs:1737` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_execute` — `src/workflow.rs:1737` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_execute` — `src/workflow.rs:1749` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::tx_execute` — `src/workflow.rs:1749` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_all_data` — `src/workflow.rs:1773` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_all_data` — `src/workflow.rs:1773` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_all_data` — `src/workflow.rs:1785` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_all_data` — `src/workflow.rs:1785` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_one_data` — `src/workflow.rs:1806` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_one_data` — `src/workflow.rs:1806` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_one_data` — `src/workflow.rs:1818` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_one_data` — `src/workflow.rs:1818` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_optional_data` — `src/workflow.rs:1836` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_optional_data` — `src/workflow.rs:1836` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_optional_data` — `src/workflow.rs:1848` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `workflow::SqlxWorkflowPlugin::tx_fetch_optional_data` — `src/workflow.rs:1848` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1909` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1909` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1925` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1925` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1937` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1937` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`

#### `unknown-return`

- [ ] `backend::SqlxDbBackend::inspect_table` — `src/backend.rs:667` — `ERROR-SITE-RETURN-ERR` — source `DbError::new(…)`
- [ ] `backend::SqlxDbBackend::define_trigger_when` — `src/backend.rs:1681` — `ERROR-SITE-RETURN-ERR` — source `DbError::new(…)`
- [ ] `backend::SqlxDbBackend::enforce_tls` — `src/backend.rs:2295` — `ERROR-SITE-RETURN-ERR` — source `DbError::new(…)`
- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1949` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`

### ERROR-ORIGIN-OTHER

#### `QueryResultData`

- [ ] `query_result::AnyQueryResult::deserialize` — `src/query_result.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `QueryResultData::deserialize(…)`

#### `elicitation`

- [ ] `workflow::SqlxWorkflowPlugin::call_tool` — `src/workflow.rs:1896` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `serde_json`

- [ ] `drivers::parse_args` — `src/drivers/mod.rs:138` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `drivers::json_result` — `src/drivers/mod.rs:142` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `plugin::parse_args` — `src/plugin.rs:58` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `workflow::parse_args` — `src/workflow.rs:539` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `workflow::json_result` — `src/workflow.rs:543` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

## `elicit_std`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `assemble::AssembleParams::assemble` — `src/assemble.rs:78` — `ERROR-SITE-MAP-ERR` — source `scaffold.to_source(…)`
- [ ] `plugin::assemble_binary` — `src/plugin.rs:114` — `ERROR-SITE-MAP-ERR` — source `p.assemble(…)`

## `elicit_time`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `offset_date_time::OffsetDateTime::serialize` — `src/offset_date_time.rs:32` — `ERROR-SITE-MAP-ERR` — source `self.0.format(…)`
- [ ] `primitive_date_time::PrimitiveDateTime::serialize` — `src/primitive_date_time.rs:36` — `ERROR-SITE-MAP-ERR` — source `self.0.format(…)`
- [ ] `workflow::assert_future` — `src/workflow.rs:331` — `ERROR-SITE-MATCH-ERR` — source `parsed.assert_future(…)`

#### `opaque`

- [ ] `offset_date_time::OffsetDateTime::elicit` — `src/offset_date_time.rs:173` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitive_date_time::PrimitiveDateTime::elicit` — `src/primitive_date_time.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `…`

### ERROR-ORIGIN-OTHER

#### `OffsetDateTime`

- [ ] `workflow::UnvalidatedOffsetStr::parse` — `src/workflow.rs:119` — `ERROR-SITE-MAP-ERR` — source `OffsetDateTime::parse(…).map(…)`
- [ ] `workflow::parse_rfc3339` — `src/workflow.rs:221` — `ERROR-SITE-MAP-ERR` — source `OffsetDateTime::parse(…)`

#### `PrimitiveDateTime`

- [ ] `workflow::UnvalidatedPrimitiveStr::parse` — `src/workflow.rs:170` — `ERROR-SITE-MAP-ERR` — source `PrimitiveDateTime::parse(…).map(…)`

#### `String`

- [ ] `offset_date_time::OffsetDateTime::deserialize` — `src/offset_date_time.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `primitive_date_time::PrimitiveDateTime::deserialize` — `src/primitive_date_time.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`

#### `UnvalidatedOffsetStr`

- [ ] `workflow::parse_offset` — `src/workflow.rs:253` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedOffsetStr::new(…).parse(…)`
- [ ] `workflow::assert_future` — `src/workflow.rs:327` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedOffsetStr::new(…).parse(…)`

#### `UnvalidatedPrimitiveStr`

- [ ] `workflow::parse_primitive` — `src/workflow.rs:295` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedPrimitiveStr::new(…).parse(…)`

#### `time`

- [ ] `offset_date_time::OffsetDateTime::deserialize` — `src/offset_date_time.rs:43` — `ERROR-SITE-MAP-ERR` — source `time::OffsetDateTime::parse(…).map(…)`
- [ ] `offset_date_time::OffsetDateTime::elicit` — `src/offset_date_time.rs:177` — `ERROR-SITE-MAP-ERR` — source `time::OffsetDateTime::parse(…)`
- [ ] `primitive_date_time::PrimitiveDateTime::deserialize` — `src/primitive_date_time.rs:44` — `ERROR-SITE-MAP-ERR` — source `time::PrimitiveDateTime::parse(…).map(…)`
- [ ] `primitive_date_time::PrimitiveDateTime::elicit` — `src/primitive_date_time.rs:153` — `ERROR-SITE-MAP-ERR` — source `time::PrimitiveDateTime::parse(…)`

## `elicit_tokio`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `channels::channel_mpsc_try_send` — `src/channels.rs:762` — `ERROR-SITE-MATCH-ERR` — source `sender.try_send(…)`
- [ ] `channels::channel_mpsc_recv` — `src/channels.rs:798` — `ERROR-SITE-QUESTION-MARK` — source `receivers.get(…).ok_or_else(…)`
- [ ] `channels::channel_mpsc_try_recv` — `src/channels.rs:824` — `ERROR-SITE-QUESTION-MARK` — source `receivers.get(…).ok_or_else(…)`
- [ ] `channels::channel_oneshot_send` — `src/channels.rs:931` — `ERROR-SITE-QUESTION-MARK` — source `senders.get_mut(…).ok_or_else(…)`
- [ ] `channels::channel_oneshot_send` — `src/channels.rs:934` — `ERROR-SITE-QUESTION-MARK` — source `slot.take(…).ok_or_else(…)`
- [ ] `channels::channel_oneshot_send` — `src/channels.rs:937` — `ERROR-SITE-MAP-ERR` — source `tx.send(…)`
- [ ] `channels::channel_oneshot_recv` — `src/channels.rs:957` — `ERROR-SITE-QUESTION-MARK` — source `receivers.get(…).ok_or_else(…)`
- [ ] `channels::channel_oneshot_recv` — `src/channels.rs:961` — `ERROR-SITE-QUESTION-MARK` — source `guard.take(…).ok_or_else(…)`
- [ ] `channels::channel_oneshot_try_recv` — `src/channels.rs:992` — `ERROR-SITE-QUESTION-MARK` — source `receivers.get(…).ok_or_else(…)`
- [ ] `channels::channel_oneshot_try_recv` — `src/channels.rs:996` — `ERROR-SITE-QUESTION-MARK` — source `guard.as_mut(…).ok_or_else(…)`
- [ ] `channels::channel_oneshot_try_recv` — `src/channels.rs:999` — `ERROR-SITE-MATCH-ERR` — source `rx.try_recv(…)`
- [ ] `channels::channel_watch_borrow` — `src/channels.rs:1084` — `ERROR-SITE-QUESTION-MARK` — source `receivers.get(…).ok_or_else(…)`
- [ ] `channels::channel_watch_changed` — `src/channels.rs:1105` — `ERROR-SITE-QUESTION-MARK` — source `receivers.get(…).ok_or_else(…)`
- [ ] `channels::channel_broadcast_recv` — `src/channels.rs:1251` — `ERROR-SITE-QUESTION-MARK` — source `receivers.get(…).ok_or_else(…)`
- [ ] `channels::channel_broadcast_try_recv` — `src/channels.rs:1288` — `ERROR-SITE-QUESTION-MARK` — source `receivers.get(…).ok_or_else(…)`
- [ ] `channels::channel_mutex_try_lock` — `src/channels.rs:1478` — `ERROR-SITE-MATCH-ERR` — source `m.try_lock(…)`
- [ ] `channels::channel_rwlock_try_read` — `src/channels.rs:1597` — `ERROR-SITE-MATCH-ERR` — source `rw.try_read(…)`
- [ ] `channels::channel_rwlock_try_write` — `src/channels.rs:1628` — `ERROR-SITE-MATCH-ERR` — source `rw.try_write(…)`
- [ ] `process::process_run` — `src/process.rs:369` — `ERROR-SITE-MAP-ERR` — source `cmd.spawn(…)`
- [ ] `process::process_spawn` — `src/process.rs:428` — `ERROR-SITE-MAP-ERR` — source `cmd.spawn(…)`
- [ ] `process::process_stdin_write` — `src/process.rs:469` — `ERROR-SITE-QUESTION-MARK` — source `stdin_guard.as_mut(…).ok_or_else(…)`
- [ ] `process::process_stdout_read` — `src/process.rs:502` — `ERROR-SITE-QUESTION-MARK` — source `stdout_guard.as_mut(…).ok_or_else(…)`
- [ ] `process::process_stderr_read` — `src/process.rs:540` — `ERROR-SITE-QUESTION-MARK` — source `stderr_guard.as_mut(…).ok_or_else(…)`
- [ ] `signal::signal_unix_recv` — `src/signal.rs:332` — `ERROR-SITE-QUESTION-MARK` — source `signals.get(…).ok_or_else(…)`
- [ ] `spawn::try_join_descriptor` — `src/spawn.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `handles.get(…).ok_or_else(…)`
- [ ] `sync::sync_semaphore_try_acquire` — `src/sync.rs:401` — `ERROR-SITE-MATCH-ERR` — source `sem.clone(…).try_acquire_owned(…)`
- [ ] `time::time_timeout_check` — `src/time.rs:327` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).map(…).ok_or_else(…)`
- [ ] `time::time_interval_tick` — `src/time.rs:430` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`

#### `opaque`

- [ ] `channels::channel_mpsc_send` — `src/channels.rs:727` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_mpsc_send` — `src/channels.rs:727` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_mpsc_send` — `src/channels.rs:734` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `channels::channel_mpsc_send` — `src/channels.rs:734` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `channels::channel_mpsc_try_send` — `src/channels.rs:755` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_mpsc_try_send` — `src/channels.rs:755` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_mpsc_try_recv` — `src/channels.rs:827` — `ERROR-SITE-MATCH-ERR` — source `….try_recv(…)`
- [ ] `channels::channel_mpsc_sender_close` — `src/channels.rs:861` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `channels::channel_mpsc_sender_close` — `src/channels.rs:861` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `channels::channel_mpsc_receiver_close` — `src/channels.rs:882` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `channels::channel_mpsc_receiver_close` — `src/channels.rs:882` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `channels::channel_oneshot_recv` — `src/channels.rs:964` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `channels::channel_watch_send` — `src/channels.rs:1060` — `ERROR-SITE-MAP-ERR` — source `….get(…).ok_or_else(…)?.send(…)`
- [ ] `channels::channel_watch_send` — `src/channels.rs:1060` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `channels::channel_watch_send` — `src/channels.rs:1060` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `channels::channel_watch_send` — `src/channels.rs:1060` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)?.send(…).map_err(…)`
- [ ] `channels::channel_watch_changed` — `src/channels.rs:1108` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `channels::channel_watch_changed` — `src/channels.rs:1108` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `channels::channel_watch_subscribe` — `src/channels.rs:1130` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `channels::channel_watch_subscribe` — `src/channels.rs:1130` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `channels::channel_watch_sender_close` — `src/channels.rs:1156` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `channels::channel_watch_sender_close` — `src/channels.rs:1156` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `channels::channel_watch_receiver_close` — `src/channels.rs:1176` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `channels::channel_watch_receiver_close` — `src/channels.rs:1176` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `channels::channel_broadcast_send` — `src/channels.rs:1225` — `ERROR-SITE-MAP-ERR` — source `….get(…).ok_or_else(…)?.send(…)`
- [ ] `channels::channel_broadcast_send` — `src/channels.rs:1225` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `channels::channel_broadcast_send` — `src/channels.rs:1225` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `channels::channel_broadcast_send` — `src/channels.rs:1225` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)?.send(…).map_err(…)`
- [ ] `channels::channel_broadcast_recv` — `src/channels.rs:1254` — `ERROR-SITE-MATCH-ERR` — source `…`
- [ ] `channels::channel_broadcast_try_recv` — `src/channels.rs:1291` — `ERROR-SITE-MATCH-ERR` — source `….try_recv(…)`
- [ ] `channels::channel_broadcast_subscribe` — `src/channels.rs:1336` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `channels::channel_broadcast_subscribe` — `src/channels.rs:1336` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `channels::channel_broadcast_sender_close` — `src/channels.rs:1362` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `channels::channel_broadcast_sender_close` — `src/channels.rs:1362` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `channels::channel_broadcast_receiver_close` — `src/channels.rs:1383` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `channels::channel_broadcast_receiver_close` — `src/channels.rs:1383` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `channels::channel_mutex_lock` — `src/channels.rs:1425` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_mutex_lock` — `src/channels.rs:1425` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_mutex_update` — `src/channels.rs:1447` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_mutex_update` — `src/channels.rs:1447` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_mutex_try_lock` — `src/channels.rs:1471` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_mutex_try_lock` — `src/channels.rs:1471` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_mutex_close` — `src/channels.rs:1501` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `channels::channel_mutex_close` — `src/channels.rs:1501` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `channels::channel_rwlock_read` — `src/channels.rs:1543` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_rwlock_read` — `src/channels.rs:1543` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_rwlock_write` — `src/channels.rs:1566` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_rwlock_write` — `src/channels.rs:1566` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_rwlock_try_read` — `src/channels.rs:1590` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_rwlock_try_read` — `src/channels.rs:1590` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_rwlock_try_write` — `src/channels.rs:1621` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `channels::channel_rwlock_try_write` — `src/channels.rs:1621` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `channels::channel_rwlock_close` — `src/channels.rs:1654` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `channels::channel_rwlock_close` — `src/channels.rs:1654` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `fs::fs_read_to_string` — `src/fs.rs:358` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_read_to_string` — `src/fs.rs:358` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_read_bytes` — `src/fs.rs:372` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_read_bytes` — `src/fs.rs:372` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_write_text` — `src/fs.rs:389` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_write_text` — `src/fs.rs:389` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_write_bytes` — `src/fs.rs:405` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_write_bytes` — `src/fs.rs:405` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_create_dir` — `src/fs.rs:420` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_create_dir` — `src/fs.rs:420` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_create_dir_all` — `src/fs.rs:433` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_create_dir_all` — `src/fs.rs:433` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_remove_dir` — `src/fs.rs:447` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_remove_dir` — `src/fs.rs:447` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_remove_dir_all` — `src/fs.rs:460` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_remove_dir_all` — `src/fs.rs:460` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_remove_file` — `src/fs.rs:472` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_remove_file` — `src/fs.rs:472` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_rename` — `src/fs.rs:485` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_rename` — `src/fs.rs:485` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_copy` — `src/fs.rs:498` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_copy` — `src/fs.rs:498` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_metadata` — `src/fs.rs:512` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_metadata` — `src/fs.rs:512` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_read_dir` — `src/fs.rs:534` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_read_dir` — `src/fs.rs:534` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_read_dir` — `src/fs.rs:536` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_read_dir` — `src/fs.rs:536` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_read_dir` — `src/fs.rs:537` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_read_dir` — `src/fs.rs:537` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `fs::fs_canonicalize` — `src/fs.rs:557` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `fs::fs_canonicalize` — `src/fs.rs:557` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `io::io_duplex_read` — `src/io.rs:208` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `io::io_duplex_read` — `src/io.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `io::io_duplex_read` — `src/io.rs:217` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `io::io_duplex_read` — `src/io.rs:217` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `io::io_duplex_write` — `src/io.rs:243` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `io::io_duplex_write` — `src/io.rs:243` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `io::io_duplex_write` — `src/io.rs:251` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `io::io_duplex_write` — `src/io.rs:251` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `io::io_duplex_close` — `src/io.rs:272` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `io::io_duplex_close` — `src/io.rs:272` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `io_copy::copy_handler` — `src/io_copy.rs:172` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `io_copy::copy_handler` — `src/io_copy.rs:172` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `io_copy::copy_handler` — `src/io_copy.rs:181` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `io_copy::copy_handler` — `src/io_copy.rs:181` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `io_copy::copy_handler` — `src/io_copy.rs:193` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `io_copy::copy_handler` — `src/io_copy.rs:193` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_tcp_listener_bind` — `src/net.rs:425` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `net::net_tcp_listener_bind` — `src/net.rs:425` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_tcp_listener_accept` — `src/net.rs:456` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `net::net_tcp_listener_accept` — `src/net.rs:456` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `net::net_tcp_listener_accept` — `src/net.rs:465` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `net::net_tcp_listener_accept` — `src/net.rs:465` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_tcp_listener_local_addr` — `src/net.rs:492` — `ERROR-SITE-MAP-ERR` — source `….get(…).ok_or_else(…)?.local_addr(…).map(…)`
- [ ] `net::net_tcp_listener_local_addr` — `src/net.rs:492` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `net::net_tcp_listener_local_addr` — `src/net.rs:492` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `net::net_tcp_listener_local_addr` — `src/net.rs:492` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)?.local_addr(…).map(…).map_err(…)`
- [ ] `net::net_tcp_listener_close` — `src/net.rs:517` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `net::net_tcp_listener_close` — `src/net.rs:517` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `net::net_tcp_stream_connect` — `src/net.rs:540` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `net::net_tcp_stream_connect` — `src/net.rs:540` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_tcp_stream_read` — `src/net.rs:578` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `net::net_tcp_stream_read` — `src/net.rs:578` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `net::net_tcp_stream_read` — `src/net.rs:589` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `net::net_tcp_stream_read` — `src/net.rs:589` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_tcp_stream_write` — `src/net.rs:619` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `net::net_tcp_stream_write` — `src/net.rs:619` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `net::net_tcp_stream_write` — `src/net.rs:629` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `net::net_tcp_stream_write` — `src/net.rs:629` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_tcp_stream_local_addr` — `src/net.rs:650` — `ERROR-SITE-MAP-ERR` — source `….get(…).ok_or_else(…)?.blocking_lock(…).local_addr(…).map(…)`
- [ ] `net::net_tcp_stream_local_addr` — `src/net.rs:650` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `net::net_tcp_stream_local_addr` — `src/net.rs:650` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `net::net_tcp_stream_local_addr` — `src/net.rs:650` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)?.blocking_lock(…).local_addr(…).map(…).map_err(…)`
- [ ] `net::net_tcp_stream_peer_addr` — `src/net.rs:677` — `ERROR-SITE-MAP-ERR` — source `….get(…).ok_or_else(…)?.blocking_lock(…).peer_addr(…).map(…)`
- [ ] `net::net_tcp_stream_peer_addr` — `src/net.rs:677` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `net::net_tcp_stream_peer_addr` — `src/net.rs:677` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `net::net_tcp_stream_peer_addr` — `src/net.rs:677` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)?.blocking_lock(…).peer_addr(…).map(…).map_err(…)`
- [ ] `net::net_tcp_stream_close` — `src/net.rs:704` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `net::net_tcp_stream_close` — `src/net.rs:704` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `net::net_udp_socket_bind` — `src/net.rs:727` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `net::net_udp_socket_bind` — `src/net.rs:727` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_udp_socket_send_to` — `src/net.rs:756` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `net::net_udp_socket_send_to` — `src/net.rs:756` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `net::net_udp_socket_send_to` — `src/net.rs:765` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `net::net_udp_socket_send_to` — `src/net.rs:765` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_udp_socket_recv_from` — `src/net.rs:785` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `net::net_udp_socket_recv_from` — `src/net.rs:785` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `net::net_udp_socket_recv_from` — `src/net.rs:796` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `net::net_udp_socket_recv_from` — `src/net.rs:796` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `net::net_udp_socket_local_addr` — `src/net.rs:822` — `ERROR-SITE-MAP-ERR` — source `….get(…).ok_or_else(…)?.local_addr(…).map(…)`
- [ ] `net::net_udp_socket_local_addr` — `src/net.rs:822` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `net::net_udp_socket_local_addr` — `src/net.rs:822` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `net::net_udp_socket_local_addr` — `src/net.rs:822` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)?.local_addr(…).map(…).map_err(…)`
- [ ] `net::net_udp_socket_close` — `src/net.rs:847` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `net::net_udp_socket_close` — `src/net.rs:847` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `process::process_run` — `src/process.rs:376` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `process::process_run` — `src/process.rs:376` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `process::process_run` — `src/process.rs:385` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `process::process_run` — `src/process.rs:385` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `process::process_stdin_write` — `src/process.rs:461` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `process::process_stdin_write` — `src/process.rs:461` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `process::process_stdin_write` — `src/process.rs:473` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `process::process_stdin_write` — `src/process.rs:473` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `process::process_stdout_read` — `src/process.rs:494` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `process::process_stdout_read` — `src/process.rs:494` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `process::process_stdout_read` — `src/process.rs:507` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `process::process_stdout_read` — `src/process.rs:507` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `process::process_stderr_read` — `src/process.rs:532` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `process::process_stderr_read` — `src/process.rs:532` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `process::process_stderr_read` — `src/process.rs:545` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `process::process_stderr_read` — `src/process.rs:545` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `process::process_wait` — `src/process.rs:569` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `process::process_wait` — `src/process.rs:569` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `process::process_wait` — `src/process.rs:575` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `process::process_wait` — `src/process.rs:575` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `process::process_try_wait` — `src/process.rs:601` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `process::process_try_wait` — `src/process.rs:601` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `process::process_try_wait` — `src/process.rs:608` — `ERROR-SITE-MAP-ERR` — source `….try_wait(…)`
- [ ] `process::process_try_wait` — `src/process.rs:608` — `ERROR-SITE-QUESTION-MARK` — source `….try_wait(…).map_err(…)`
- [ ] `process::process_kill` — `src/process.rs:633` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `process::process_kill` — `src/process.rs:633` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `process::process_kill` — `src/process.rs:639` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `process::process_kill` — `src/process.rs:639` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `process::process_id` — `src/process.rs:658` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `process::process_id` — `src/process.rs:658` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `signal::signal_ctrl_c` — `src/signal.rs:273` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `signal::signal_ctrl_c` — `src/signal.rs:273` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `signal::signal_unix_close` — `src/signal.rs:356` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `signal::signal_unix_close` — `src/signal.rs:356` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `spawn::join_descriptor` — `src/spawn.rs:329` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `spawn::join_descriptor` — `src/spawn.rs:329` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `spawn::join_descriptor` — `src/spawn.rs:335` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `spawn::join_descriptor` — `src/spawn.rs:335` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `spawn::try_join_descriptor` — `src/spawn.rs:361` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `spawn::try_join_descriptor` — `src/spawn.rs:361` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `spawn::abort_descriptor` — `src/spawn.rs:386` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `spawn::abort_descriptor` — `src/spawn.rs:386` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `sync::sync_semaphore_acquire` — `src/sync.rs:354` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `sync::sync_semaphore_acquire` — `src/sync.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `sync::sync_semaphore_acquire` — `src/sync.rs:363` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `sync::sync_semaphore_acquire` — `src/sync.rs:363` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `sync::sync_semaphore_try_acquire` — `src/sync.rs:392` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `sync::sync_semaphore_try_acquire` — `src/sync.rs:392` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `sync::sync_semaphore_release` — `src/sync.rs:433` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `sync::sync_semaphore_release` — `src/sync.rs:433` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `sync::sync_semaphore_available` — `src/sync.rs:456` — `ERROR-SITE-OK-OR` — source `….get(…).map(…)`
- [ ] `sync::sync_semaphore_available` — `src/sync.rs:456` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).map(…).ok_or_else(…)`
- [ ] `sync::sync_semaphore_close` — `src/sync.rs:480` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `sync::sync_semaphore_close` — `src/sync.rs:480` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `sync::sync_notify_one` — `src/sync.rs:524` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `sync::sync_notify_one` — `src/sync.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `sync::sync_notify_waiters` — `src/sync.rs:547` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `sync::sync_notify_waiters` — `src/sync.rs:547` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `sync::sync_notified` — `src/sync.rs:569` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `sync::sync_notified` — `src/sync.rs:569` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `sync::sync_barrier_wait` — `src/sync.rs:617` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `sync::sync_barrier_wait` — `src/sync.rs:617` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `time::time_timeout_await` — `src/time.rs:364` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `time::time_timeout_await` — `src/time.rs:364` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `unix::unix_listener_accept` — `src/unix.rs:481` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `unix::unix_listener_accept` — `src/unix.rs:481` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `unix::unix_listener_accept` — `src/unix.rs:488` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `unix::unix_listener_accept` — `src/unix.rs:488` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `unix::unix_listener_local_addr` — `src/unix.rs:515` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `unix::unix_listener_local_addr` — `src/unix.rs:515` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `unix::unix_listener_close` — `src/unix.rs:540` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `unix::unix_listener_close` — `src/unix.rs:540` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `unix::unix_stream_connect` — `src/unix.rs:561` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `unix::unix_stream_connect` — `src/unix.rs:561` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `unix::unix_stream_read` — `src/unix.rs:592` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `unix::unix_stream_read` — `src/unix.rs:592` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `unix::unix_stream_read` — `src/unix.rs:601` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `unix::unix_stream_read` — `src/unix.rs:601` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `unix::unix_stream_write` — `src/unix.rs:628` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `unix::unix_stream_write` — `src/unix.rs:628` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `unix::unix_stream_write` — `src/unix.rs:636` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `unix::unix_stream_write` — `src/unix.rs:636` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `unix::unix_stream_local_addr` — `src/unix.rs:657` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `unix::unix_stream_local_addr` — `src/unix.rs:657` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `unix::unix_stream_peer_addr` — `src/unix.rs:683` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `unix::unix_stream_peer_addr` — `src/unix.rs:683` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `unix::unix_stream_close` — `src/unix.rs:709` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `unix::unix_stream_close` — `src/unix.rs:709` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`
- [ ] `unix::unix_datagram_send_to` — `src/unix.rs:755` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `unix::unix_datagram_send_to` — `src/unix.rs:755` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `unix::unix_datagram_send_to` — `src/unix.rs:762` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `unix::unix_datagram_send_to` — `src/unix.rs:762` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `unix::unix_datagram_recv_from` — `src/unix.rs:782` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `unix::unix_datagram_recv_from` — `src/unix.rs:782` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `unix::unix_datagram_recv_from` — `src/unix.rs:791` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `unix::unix_datagram_recv_from` — `src/unix.rs:791` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `unix::unix_datagram_local_addr` — `src/unix.rs:815` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `unix::unix_datagram_local_addr` — `src/unix.rs:815` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…)`
- [ ] `unix::unix_datagram_close` — `src/unix.rs:840` — `ERROR-SITE-OK-OR` — source `….remove(…)`
- [ ] `unix::unix_datagram_close` — `src/unix.rs:840` — `ERROR-SITE-QUESTION-MARK` — source `….remove(…).ok_or_else(…)`

#### `unknown-return`

- [ ] `time::time_interval_create` — `src/time.rs:399` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`

### ERROR-ORIGIN-OTHER

#### `UnixDatagram`

- [ ] `unix::unix_datagram_bind` — `src/unix.rs:730` — `ERROR-SITE-MAP-ERR` — source `UnixDatagram::bind(…)`

#### `UnixListener`

- [ ] `unix::unix_listener_bind` — `src/unix.rs:454` — `ERROR-SITE-MAP-ERR` — source `UnixListener::bind(…)`

#### `elicitation`

- [ ] `channels::TokioChannelPlugin::call_tool` — `src/channels.rs:1717` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `io::TokioIoPlugin::call_tool` — `src/io.rs:340` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `net::TokioNetPlugin::call_tool` — `src/net.rs:918` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `process::TokioProcessPlugin::call_tool` — `src/process.rs:741` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `signal::TokioSignalPlugin::call_tool` — `src/signal.rs:414` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `sync::TokioSyncPlugin::call_tool` — `src/sync.rs:687` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `time::TokioTimePlugin::call_tool` — `src/time.rs:501` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `unix::TokioUnixPlugin::call_tool` — `src/unix.rs:904` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `serde_json`

- [ ] `fs::json_result` — `src/fs.rs:322` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `io_copy::copy_handler` — `src/io_copy.rs:169` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `runtime::runtime_inspect_flavor` — `src/runtime.rs:311` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `spawn::blocking_descriptor` — `src/spawn.rs:419` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `spawn::async_descriptor` — `src/spawn.rs:450` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `sync::json_result` — `src/sync.rs:314` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `time::json_result` — `src/time.rs:238` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

## `elicit_toml`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `array_tools::array_push` — `src/array_tools.rs:52` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `datetime_tools::datetime_parse` — `src/datetime_tools.rs:288` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `document_tools::document_insert` — `src/document_tools.rs:95` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `item_tools::item_type_name` — `src/item_tools.rs:31` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `item_tools::item_as_integer` — `src/item_tools.rs:211` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `item_tools::item_as_float` — `src/item_tools.rs:234` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `item_tools::item_as_boolean` — `src/item_tools.rs:257` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `item_tools::item_as_str` — `src/item_tools.rs:280` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `item_tools::document_key_type` — `src/item_tools.rs:308` — `ERROR-SITE-MAP-ERR` — source `p.toml_text.parse(…)`
- [ ] `item_tools::document_item_as_json` — `src/item_tools.rs:339` — `ERROR-SITE-MAP-ERR` — source `p.toml_text.parse(…)`
- [ ] `key_tools::key_parse` — `src/key_tools.rs:46` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `parse_tools::parse_document_from_str` — `src/parse_tools.rs:89` — `ERROR-SITE-MAP-ERR` — source `p.toml_text.parse(…)`
- [ ] `plugin::parse_uuid` — `src/plugin.rs:88` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `table_tools::table_insert` — `src/table_tools.rs:85` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `table_tools::inline_table_insert` — `src/table_tools.rs:419` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `value_tools::value_from_toml` — `src/value_tools.rs:26` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `value_tools::value_type_name` — `src/value_tools.rs:78` — `ERROR-SITE-MAP-ERR` — source `wrapper.parse(…)`
- [ ] `value_tools::round_trip_diagnostic` — `src/value_tools.rs:249` — `ERROR-SITE-MAP-ERR` — source `p.toml_text.parse(…)`

#### `opaque`

- [ ] `datetime_tools::parse_offset_str` — `src/datetime_tools.rs:393` — `ERROR-SITE-MAP-ERR` — source `….parse(…).map(…)`
- [ ] `datetime_tools::parse_offset_str` — `src/datetime_tools.rs:393` — `ERROR-SITE-QUESTION-MARK` — source `….parse(…).map(…).map_err(…)`
- [ ] `datetime_tools::parse_offset_str` — `src/datetime_tools.rs:397` — `ERROR-SITE-MAP-ERR` — source `….parse(…)`
- [ ] `datetime_tools::parse_offset_str` — `src/datetime_tools.rs:397` — `ERROR-SITE-QUESTION-MARK` — source `….parse(…).map_err(…)`

#### `unknown-return`

- [ ] `datetime_tools::parse_offset_str` — `src/datetime_tools.rs:378` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `datetime_tools::parse_offset_str` — `src/datetime_tools.rs:388` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`

### ERROR-ORIGIN-OTHER

#### `serde_json`

- [ ] `datetime_tools::datetime_to_string` — `src/datetime_tools.rs:321` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `parse_tools::value_to_string` — `src/parse_tools.rs:56` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `plugin::ok_json` — `src/plugin.rs:99` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `value_tools::toml_value_from_json` — `src/value_tools.rs:51` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `value_tools::toml_value_from_json` — `src/value_tools.rs:53` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`

#### `toml`

- [ ] `parse_tools::value_from_str` — `src/parse_tools.rs:32` — `ERROR-SITE-MATCH-ERR` — source `toml::from_str(…)`
- [ ] `value_tools::toml_value_from_json` — `src/value_tools.rs:56` — `ERROR-SITE-MATCH-ERR` — source `toml::to_string(…)`

## `elicit_tower`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `balance::balance_describe` — `src/balance.rs:271` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `builder::parse_builder_id` — `src/builder.rs:202` — `ERROR-SITE-MAP-ERR` — source `raw.parse(…)`
- [ ] `builder::builder_add_layer` — `src/builder.rs:245` — `ERROR-SITE-QUESTION-MARK` — source `guard.get_mut(…).ok_or_else(…)`
- [ ] `http::layer_describe` — `src/http.rs:611` — `ERROR-SITE-MAP-ERR` — source `p.layer_id.parse(…)`
- [ ] `limit::layer_describe` — `src/limit.rs:388` — `ERROR-SITE-MAP-ERR` — source `p.layer_id.parse(…)`
- [ ] `retry::backoff_describe` — `src/retry.rs:349` — `ERROR-SITE-MAP-ERR` — source `p.backoff_id.parse(…)`
- [ ] `retry::budget_describe` — `src/retry.rs:371` — `ERROR-SITE-MAP-ERR` — source `p.budget_id.parse(…)`
- [ ] `steer::steer_describe` — `src/steer.rs:153` — `ERROR-SITE-MAP-ERR` — source `p.steer_id.parse(…)`
- [ ] `util::layer_describe` — `src/util.rs:443` — `ERROR-SITE-MAP-ERR` — source `p.layer_id.parse(…)`
- [ ] `util::box_service_describe` — `src/util.rs:491` — `ERROR-SITE-MAP-ERR` — source `p.service_id.parse(…)`

#### `opaque`

- [ ] `builder::builder_build` — `src/builder.rs:268` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `builder::builder_build` — `src/builder.rs:268` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `builder::builder_describe` — `src/builder.rs:291` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `builder::builder_describe` — `src/builder.rs:291` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `http::layer_describe` — `src/http.rs:615` — `ERROR-SITE-MAP-ERR` — source `….get(…).ok_or_else(…).map(…)?`
- [ ] `http::layer_describe` — `src/http.rs:615` — `ERROR-SITE-OK-OR` — source `….get(…)`
- [ ] `http::layer_describe` — `src/http.rs:615` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…).map(…)`
- [ ] `http::layer_describe` — `src/http.rs:615` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).ok_or_else(…).map(…)?.map_err(…)`
- [ ] `retry::backoff_describe` — `src/retry.rs:354` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `retry::backoff_describe` — `src/retry.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `retry::budget_describe` — `src/retry.rs:375` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `retry::budget_describe` — `src/retry.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`
- [ ] `steer::steer_describe` — `src/steer.rs:158` — `ERROR-SITE-OK-OR` — source `….get(…).cloned(…)`
- [ ] `steer::steer_describe` — `src/steer.rs:158` — `ERROR-SITE-QUESTION-MARK` — source `….get(…).cloned(…).ok_or_else(…)`

### ERROR-ORIGIN-OTHER

#### `elicitation`

- [ ] `balance::TowerBalancePlugin::call_tool` — `src/balance.rs:344` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `builder::TowerBuilderPlugin::call_tool` — `src/builder.rs:355` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `http::TowerHttpPlugin::call_tool` — `src/http.rs:680` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `limit::TowerLimitPlugin::call_tool` — `src/limit.rs:476` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `retry::TowerRetryPlugin::call_tool` — `src/retry.rs:439` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `steer::TowerSteerPlugin::call_tool` — `src/steer.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`
- [ ] `util::TowerUtilPlugin::call_tool` — `src/util.rs:563` — `ERROR-SITE-QUESTION-MARK` — source `elicitation::inventory::iter(…).filter(…).find(…).map(…).ok_or_else(…)`

#### `serde_json`

- [ ] `balance::json_result` — `src/balance.rs:176` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `builder::json_result` — `src/builder.rs:195` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `http::json_result` — `src/http.rs:253` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `limit::json_result` — `src/limit.rs:205` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `retry::json_result` — `src/retry.rs:230` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `steer::json_result` — `src/steer.rs:110` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`
- [ ] `util::json_result` — `src/util.rs:235` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

## `elicit_ui`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `accesskit_backend::AccessKitUiBackend::build_language_element` — `src/accesskit_backend.rs:1065` — `ERROR-SITE-QUESTION-MARK` — source `input.element_lang.filter(…).ok_or_else(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_identified_error` — `src/accesskit_backend.rs:1102` — `ERROR-SITE-QUESTION-MARK` — source `input.error_text.filter(…).ok_or_else(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_error_suggestion` — `src/accesskit_backend.rs:1165` — `ERROR-SITE-QUESTION-MARK` — source `input.suggestion.filter(…).ok_or_else(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::element_role` — `src/accesskit_backend.rs:1282` — `ERROR-SITE-QUESTION-MARK` — source `state.nodes.get(…).ok_or_else(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::element_label` — `src/accesskit_backend.rs:1292` — `ERROR-SITE-QUESTION-MARK` — source `state.nodes.get(…).ok_or_else(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::element_description` — `src/accesskit_backend.rs:1302` — `ERROR-SITE-QUESTION-MARK` — source `state.nodes.get(…).ok_or_else(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::element_state` — `src/accesskit_backend.rs:1325` — `ERROR-SITE-QUESTION-MARK` — source `state.nodes.get(…).ok_or_else(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::widget_info` — `src/accesskit_backend.rs:1637` — `ERROR-SITE-QUESTION-MARK` — source `state.nodes.get(…).ok_or_else(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::children` — `src/accesskit_backend.rs:1660` — `ERROR-SITE-QUESTION-MARK` — source `state.nodes.get(…).ok_or_else(…)`
- [ ] `constraints::ConstraintSet::verify_recursive` — `src/constraints/mod.rs:278` — `ERROR-SITE-IF-LET-ERR` — source `constraint.check(…)`
- [ ] `constraints::ConstraintSet::verify_recursive` — `src/constraints/mod.rs:283` — `ERROR-SITE-IF-LET-ERR` — source `constraint.check(…)`
- [ ] `constraints::ConstraintSet::verify_recursive` — `src/constraints/mod.rs:288` — `ERROR-SITE-IF-LET-ERR` — source `constraint.check(…)`
- [ ] `css_units::CssLength::parse` — `src/css_units.rs:76` — `ERROR-SITE-MAP-ERR` — source `parser.try_parse(…)`
- [ ] `css_units::CssLength::parse` — `src/css_units.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `p.next(…)`
- [ ] `layout_engine::TaffyBridge::build_node_recursive` — `src/layout_engine.rs:124` — `ERROR-SITE-QUESTION-MARK` — source `nodes.get(…).ok_or_else(…)`
- [ ] `layout_engine::TaffyBridge::build_node_recursive` — `src/layout_engine.rs:138` — `ERROR-SITE-MAP-ERR` — source `self.tree.new_leaf(…)`
- [ ] `layout_engine::TaffyBridge::build_node_recursive` — `src/layout_engine.rs:142` — `ERROR-SITE-MAP-ERR` — source `self.tree.new_with_children(…)`
- [ ] `layout_engine::TaffyBridge::compute_layout` — `src/layout_engine.rs:185` — `ERROR-SITE-MAP-ERR` — source `self.tree.compute_layout(…)`
- [ ] `layout_engine::TaffyBridge::extract_layout_context` — `src/layout_engine.rs:202` — `ERROR-SITE-MAP-ERR` — source `self.tree.layout(…)`
- [ ] `layout_engine::TaffyBridge::compute_at_width` — `src/layout_engine.rs:231` — `ERROR-SITE-QUESTION-MARK` — source `self.compute_layout(…)`
- [ ] `palette::PaletteBuilder::build_adjusted` — `src/palette.rs:538` — `ERROR-SITE-MATCH-ERR` — source `builder.build_inner(…)`
- [ ] `spatial::BoundingBox::from_node` — `src/spatial.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `node.bounds(…)`
- [ ] `spatial::LayoutContext::contains` — `src/spatial.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `self.bounds.get(…)`
- [ ] `spatial::LayoutContext::contains` — `src/spatial.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `self.bounds.get(…)`
- [ ] `typestate::Layout::render` — `src/typestate.rs:300` — `ERROR-SITE-QUESTION-MARK` — source `backend.render(…)`
- [ ] `validators::validate_has_label` — `src/validators.rs:64` — `ERROR-SITE-MAP-ERR` — source `HasLabelConstraint.check(…)`
- [ ] `validators::validate_valid_role` — `src/validators.rs:80` — `ERROR-SITE-MAP-ERR` — source `ValidRoleConstraint.check(…)`
- [ ] `validators::validate_min_target_size` — `src/validators.rs:96` — `ERROR-SITE-MAP-ERR` — source `MinTouchTargetConstraint.check(…)`
- [ ] `validators::validate_no_overflow` — `src/validators.rs:110` — `ERROR-SITE-MAP-ERR` — source `NoOverflowConstraint.check(…)`
- [ ] `validators::validate_keyboard_accessible` — `src/validators.rs:126` — `ERROR-SITE-MAP-ERR` — source `KeyboardAccessibleConstraint.check(…)`

#### `opaque`

- [ ] `constraints::spatial::Reflow320::check` — `src/constraints/spatial.rs:31` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `constraints::spatial::TextSpacing::check` — `src/constraints/spatial.rs:88` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `constraints::spatial::ResizeText200::check` — `src/constraints/spatial.rs:133` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `constraints::spatial::MinSpacing::check` — `src/constraints/spatial.rs:191` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `constraints::spatial::GridAlignment::check` — `src/constraints/spatial.rs:234` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `palette::PaletteBuilder::contrast_for` — `src/palette.rs:353` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `palette::PaletteBuilder::contrast_for` — `src/palette.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `palette::PaletteBuilder::suggest` — `src/palette.rs:367` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `palette::PaletteBuilder::suggest` — `src/palette.rs:368` — `ERROR-SITE-QUESTION-MARK` — source `…`

#### `unknown-return`

- [ ] `accesskit_backend::AccessKitUiBackend::build_contrast_minimum` — `src/accesskit_backend.rs:183` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_contrast_minimum_large` — `src/accesskit_backend.rs:209` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_contrast_enhanced` — `src/accesskit_backend.rs:235` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_contrast_enhanced_large` — `src/accesskit_backend.rs:261` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_non_text_contrast` — `src/accesskit_backend.rs:287` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::classify_large_text` — `src/accesskit_backend.rs:314` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_labeled_element` — `src/accesskit_backend.rs:341` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_labeled_form_field` — `src/accesskit_backend.rs:372` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_labeled_form_field` — `src/accesskit_backend.rs:378` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_label_in_name` — `src/accesskit_backend.rs:406` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_focus_visible` — `src/accesskit_backend.rs:441` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_focus_visible` — `src/accesskit_backend.rs:447` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_focus_appearance_minimum` — `src/accesskit_backend.rs:469` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_focus_appearance_minimum` — `src/accesskit_backend.rs:475` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_focus_appearance_minimum` — `src/accesskit_backend.rs:481` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_focus_appearance_enhanced` — `src/accesskit_backend.rs:504` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_focus_appearance_enhanced` — `src/accesskit_backend.rs:511` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_focus_appearance_enhanced` — `src/accesskit_backend.rs:517` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_keyboard_accessible` — `src/accesskit_backend.rs:545` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_keyboard_escape` — `src/accesskit_backend.rs:573` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_remappable_shortcut` — `src/accesskit_backend.rs:596` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_timed_element` — `src/accesskit_backend.rs:628` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_timed_element` — `src/accesskit_backend.rs:634` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_target_minimum` — `src/accesskit_backend.rs:663` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_target_minimum` — `src/accesskit_backend.rs:676` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_target_enhanced` — `src/accesskit_backend.rs:709` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_target_enhanced` — `src/accesskit_backend.rs:717` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_pointer_gesture_alternative` — `src/accesskit_backend.rs:751` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_pointer_cancellation` — `src/accesskit_backend.rs:776` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_heading` — `src/accesskit_backend.rs:807` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_table` — `src/accesskit_backend.rs:857` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:903` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:916` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:921` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:928` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:933` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:940` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:945` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:952` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_text_spacing` — `src/accesskit_backend.rs:957` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_captioned_media` — `src/accesskit_backend.rs:984` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_captioned_media` — `src/accesskit_backend.rs:989` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_audio_described_media` — `src/accesskit_backend.rs:1012` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_audio_described_media` — `src/accesskit_backend.rs:1017` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_language_page` — `src/accesskit_backend.rs:1044` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_identified_error` — `src/accesskit_backend.rs:1096` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_labeled_field` — `src/accesskit_backend.rs:1128` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_error_suggestion` — `src/accesskit_backend.rs:1159` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::build_error_prevention` — `src/accesskit_backend.rs:1190` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::element_has_focus` — `src/accesskit_backend.rs:1314` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::add_child` — `src/accesskit_backend.rs:1483` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::remove_widget` — `src/accesskit_backend.rs:1504` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::set_focus` — `src/accesskit_backend.rs:1543` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::register_shortcut` — `src/accesskit_backend.rs:1559` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `accesskit_backend::AccessKitUiBackend::skip_link` — `src/accesskit_backend.rs:1571` — `ERROR-SITE-RETURN-ERR` — source `UiError::new(…)`
- [ ] `palette::PaletteBuilder::build_inner` — `src/palette.rs:390` — `ERROR-SITE-RETURN-ERR` — source `PaletteBuildError::Missing(…)`
- [ ] `palette::PaletteBuilder::build_inner` — `src/palette.rs:472` — `ERROR-SITE-RETURN-ERR` — source `PaletteBuildError::Contrast(…)`

### ERROR-ORIGIN-OTHER

#### `serde_json`

- [ ] `text::ParagraphText::deserialize` — `src/text/mod.rs:523` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::Value::deserialize(…)`
- [ ] `text::ParagraphText::deserialize` — `src/text/mod.rs:526` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…).map(…)`

#### `std`

- [ ] `palette::PaletteBuildError::fmt` — `src/palette.rs:241` — `ERROR-SITE-QUESTION-MARK` — source `write!(…)`
- [ ] `palette::PaletteBuildError::fmt` — `src/palette.rs:244` — `ERROR-SITE-QUESTION-MARK` — source `write!(…)`
- [ ] `palette::PaletteBuildError::fmt` — `src/palette.rs:246` — `ERROR-SITE-QUESTION-MARK` — source `write!(…)`
- [ ] `palette::PaletteBuildError::fmt` — `src/palette.rs:251` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `palette::PaletteBuildError::fmt` — `src/palette.rs:253` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `palette::ContrastReport::fmt` — `src/palette.rs:296` — `ERROR-SITE-QUESTION-MARK` — source `write!(…)`
- [ ] `palette::ContrastReport::fmt` — `src/palette.rs:302` — `ERROR-SITE-QUESTION-MARK` — source `write!(…)`

#### `validators`

- [ ] `typestate::Layout::validate_tree_recursive` — `src/typestate.rs:223` — `ERROR-SITE-IF-LET-ERR` — source `validators::validate_has_label(…)`
- [ ] `typestate::Layout::validate_tree_recursive` — `src/typestate.rs:226` — `ERROR-SITE-IF-LET-ERR` — source `validators::validate_valid_role(…)`
- [ ] `typestate::Layout::validate_tree_recursive` — `src/typestate.rs:229` — `ERROR-SITE-IF-LET-ERR` — source `validators::validate_keyboard_accessible(…)`
- [ ] `typestate::Layout::validate_tree_recursive` — `src/typestate.rs:232` — `ERROR-SITE-IF-LET-ERR` — source `validators::validate_no_overflow(…)`

## `elicit_uom`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `code::emit_calculation` — `src/code.rs:194` — `ERROR-SITE-MAP-ERR` — source `p.lhs_id.parse(…)`
- [ ] `code::emit_calculation` — `src/code.rs:198` — `ERROR-SITE-MAP-ERR` — source `p.rhs_id.parse(…)`
- [ ] `code::emit_calculation` — `src/code.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `code::emit_calculation` — `src/code.rs:205` — `ERROR-SITE-QUESTION-MARK` — source `guard.get(…).ok_or_else(…)`
- [ ] `code::emit_main` — `src/code.rs:328` — `ERROR-SITE-MAP-ERR` — source `id_str.parse(…)`
- [ ] `code::emit_snippet` — `src/code.rs:373` — `ERROR-SITE-MAP-ERR` — source `id_str.parse(…)`
- [ ] `quantity::handle_qty_emit` — `src/quantity.rs:1288` — `ERROR-SITE-MAP-ERR` — source `id_str.parse(…)`
- [ ] `quantity::qty_value` — `src/quantity.rs:1309` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `quantity::qty_value` — `src/quantity.rs:1312` — `ERROR-SITE-QUESTION-MARK` — source `bus.get(…).ok_or_else(…)`
- [ ] `quantity::qty_describe` — `src/quantity.rs:1330` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `quantity::qty_describe` — `src/quantity.rs:1333` — `ERROR-SITE-QUESTION-MARK` — source `bus.get(…).ok_or_else(…)`
- [ ] `quantity::qty_delete` — `src/quantity.rs:1368` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `quantity::qty_registration` — `src/quantity.rs:1380` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `quantity::qty_registration` — `src/quantity.rs:1383` — `ERROR-SITE-QUESTION-MARK` — source `bus.get(…).ok_or_else(…)`
- [ ] `quantity::get_bus_entry` — `src/quantity.rs:1398` — `ERROR-SITE-MAP-ERR` — source `id_str.parse(…)`
- [ ] `quantity::get_bus_entry` — `src/quantity.rs:1401` — `ERROR-SITE-QUESTION-MARK` — source `bus.get(…).cloned(…).ok_or_else(…)`
- [ ] `quantity::qty_convert` — `src/quantity.rs:1741` — `ERROR-SITE-MAP-ERR` — source `p.id.parse(…)`
- [ ] `quantity::qty_convert` — `src/quantity.rs:1744` — `ERROR-SITE-QUESTION-MARK` — source `bus.get(…).ok_or_else(…)`

#### `opaque`

- [ ] `quantity::qty_add` — `src/quantity.rs:1436` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_add` — `src/quantity.rs:1437` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_sub` — `src/quantity.rs:1468` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_sub` — `src/quantity.rs:1469` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_mul` — `src/quantity.rs:1500` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_mul` — `src/quantity.rs:1501` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_div` — `src/quantity.rs:1531` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_div` — `src/quantity.rs:1532` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_neg` — `src/quantity.rs:1562` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_abs` — `src/quantity.rs:1578` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_scale` — `src/quantity.rs:1597` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_recip` — `src/quantity.rs:1622` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_sqrt` — `src/quantity.rs:1642` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_powi` — `src/quantity.rs:1659` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_compare` — `src/quantity.rs:1689` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_compare` — `src/quantity.rs:1690` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_approx_eq` — `src/quantity.rs:1716` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `quantity::qty_approx_eq` — `src/quantity.rs:1717` — `ERROR-SITE-QUESTION-MARK` — source `…`

#### `unknown-return`

- [ ] `code::emit_calculation` — `src/code.rs:215` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `code::emit_physics_formula` — `src/code.rs:302` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `code::catalog_units` — `src/code.rs:442` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `code::catalog_suggest_unit` — `src/code.rs:476` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `code::catalog_conversion_table` — `src/code.rs:518` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `quantity::parse_length` — `src/quantity.rs:61` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_mass` — `src/quantity.rs:89` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_time` — `src/quantity.rs:113` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_temperature` — `src/quantity.rs:135` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_electric_current` — `src/quantity.rs:156` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_amount_of_substance` — `src/quantity.rs:176` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_luminous_intensity` — `src/quantity.rs:195` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_velocity` — `src/quantity.rs:219` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_acceleration` — `src/quantity.rs:244` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_force` — `src/quantity.rs:267` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_energy` — `src/quantity.rs:289` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_power` — `src/quantity.rs:309` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_pressure` — `src/quantity.rs:331` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_frequency` — `src/quantity.rs:354` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_area` — `src/quantity.rs:388` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_volume` — `src/quantity.rs:415` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_density` — `src/quantity.rs:439` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::parse_angle` — `src/quantity.rs:462` — `ERROR-SITE-RETURN-ERR` — source `UomError::new(…)`
- [ ] `quantity::qty_add` — `src/quantity.rs:1439` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `quantity::qty_sub` — `src/quantity.rs:1471` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `quantity::qty_div` — `src/quantity.rs:1534` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `quantity::qty_recip` — `src/quantity.rs:1624` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `quantity::qty_compare` — `src/quantity.rs:1692` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`
- [ ] `quantity::qty_approx_eq` — `src/quantity.rs:1719` — `ERROR-SITE-RETURN-ERR` — source `tool_err(…)`

### ERROR-ORIGIN-OTHER

#### `serde_json`

- [ ] `code::ok_json` — `src/code.rs:29` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)`
- [ ] `quantity::ok_json` — `src/quantity.rs:31` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…).map(…)`
- [ ] `quantity::parse_params` — `src/quantity.rs:1988` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`

## `elicit_url`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `workflow::assert_https` — `src/workflow.rs:281` — `ERROR-SITE-MATCH-ERR` — source `parsed.assert_https(…)`
- [ ] `workflow::validate_scheme` — `src/workflow.rs:305` — `ERROR-SITE-MATCH-ERR` — source `parsed.validate_scheme(…)`
- [ ] `workflow::build_url` — `src/workflow.rs:338` — `ERROR-SITE-MATCH-ERR` — source `base.join(…)`
- [ ] `workflow::join_url` — `src/workflow.rs:388` — `ERROR-SITE-MATCH-ERR` — source `base.join(…)`

### ERROR-ORIGIN-OTHER

#### `UnvalidatedUrl`

- [ ] `workflow::parse_url` — `src/workflow.rs:240` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedUrl::new(…).parse(…)`
- [ ] `workflow::assert_https` — `src/workflow.rs:277` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedUrl::new(…).parse(…)`
- [ ] `workflow::validate_scheme` — `src/workflow.rs:301` — `ERROR-SITE-MATCH-ERR` — source `UnvalidatedUrl::new(…).parse(…)`

#### `url`

- [ ] `workflow::UnvalidatedUrl::parse` — `src/workflow.rs:103` — `ERROR-SITE-MAP-ERR` — source `url::Url::parse(…).map(…)`
- [ ] `workflow::build_url` — `src/workflow.rs:325` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`
- [ ] `workflow::join_url` — `src/workflow.rs:380` — `ERROR-SITE-MATCH-ERR` — source `url::Url::parse(…)`

## `elicit_winit`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `context::WinitCtx::send` — `src/context.rs:185` — `ERROR-SITE-MAP-ERR` — source `self.proxy.send_event(…)`
- [ ] `window::Window::deserialize` — `src/window.rs:41` — `ERROR-SITE-MAP-ERR` — source `s.parse(…).map(…)`
- [ ] `window::window_create` — `src/window.rs:158` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_set_title` — `src/window.rs:178` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_set_visible` — `src/window.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_set_resizable` — `src/window.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_set_decorations` — `src/window.rs:244` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_set_fullscreen` — `src/window.rs:266` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_set_window_level` — `src/window.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_set_cursor_icon` — `src/window.rs:310` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_set_cursor_visible` — `src/window.rs:332` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_request_redraw` — `src/window.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_focus` — `src/window.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_inner_size` — `src/window.rs:396` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_scale_factor` — `src/window.rs:416` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_title` — `src/window.rs:436` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`
- [ ] `window::window_destroy` — `src/window.rs:456` — `ERROR-SITE-QUESTION-MARK` — source `ctx.send(…)`

#### `opaque`

- [ ] `window::recv` — `src/window.rs:50` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `window::recv` — `src/window.rs:50` — `ERROR-SITE-MAP-ERR` — source `….map_err(…)?`
- [ ] `window::recv` — `src/window.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `window::window_create` — `src/window.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_set_title` — `src/window.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_set_visible` — `src/window.rs:205` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_set_resizable` — `src/window.rs:227` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_set_decorations` — `src/window.rs:249` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_set_fullscreen` — `src/window.rs:271` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_set_window_level` — `src/window.rs:293` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_set_cursor_icon` — `src/window.rs:315` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_set_cursor_visible` — `src/window.rs:337` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_request_redraw` — `src/window.rs:358` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_focus` — `src/window.rs:379` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_inner_size` — `src/window.rs:400` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_scale_factor` — `src/window.rs:420` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_title` — `src/window.rs:440` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `window::window_destroy` — `src/window.rs:460` — `ERROR-SITE-QUESTION-MARK` — source `…`

### ERROR-ORIGIN-OTHER

#### `String`

- [ ] `window::Window::deserialize` — `src/window.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`

#### `serde_json`

- [ ] `plugin::ok_json` — `src/plugin.rs:64` — `ERROR-SITE-MATCH-ERR` — source `serde_json::to_string(…)`

## `elicit_wkb`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `reader::Wkb::try_new` — `src/reader.rs:116` — `ERROR-SITE-QUESTION-MARK` — source `parsed.geometry_type(…).try_into(…)`

### ERROR-ORIGIN-OTHER

#### `Wkb`

- [ ] `workflow::reader_plugin::wkb_try_new` — `src/workflow/reader_plugin.rs:74` — `ERROR-SITE-MAP-ERR` — source `Wkb::try_new(…)`

#### `elicitation`

- [ ] `reader::Wkb::try_new` — `src/reader.rs:110` — `ERROR-SITE-MAP-ERR` — source `elicitation::WkbBytes::new(…)`
- [ ] `writer::into_wkb_bytes` — `src/writer.rs:42` — `ERROR-SITE-MAP-ERR` — source `elicitation::WkbBytes::new(…)`

#### `wkb`

- [ ] `reader::Wkb::try_new` — `src/reader.rs:111` — `ERROR-SITE-MAP-ERR` — source `wkb::reader::read_wkb(…)`
- [ ] `reader::Wkb::try_new` — `src/reader.rs:112` — `ERROR-SITE-MAP-ERR` — source `wkb::Endianness::try_from(…)`

## `elicit_wkt`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `workflow::parse_plugin::wkt_item_from_str` — `src/workflow/parse_plugin.rs:47` — `ERROR-SITE-MAP-ERR` — source `p.wkt.parse(…)`

### ERROR-ORIGIN-OTHER

#### `wkt`

- [ ] `trait_factories::T::try_from_wkt_str` — `src/trait_factories.rs:54` — `ERROR-SITE-MAP-ERR` — source `wkt::TryFromWkt::try_from_wkt_str(…)`
- [ ] `wkt_item::parse_wkt_item` — `src/wkt_item.rs:11` — `ERROR-SITE-MAP-ERR` — source `wkt::Wkt::from_str(…).map(…).map(…)`

## `elicitation`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `cli::generate::creusot_gen::generate_creusot_file_with_style` — `src/cli/generate/creusot_gen.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `p.creusot_inv_body.as_deref(…).ok_or_else(…)`
- [ ] `cli::generate::kani_gen::generate_kani_file_with_style` — `src/cli/generate/kani_gen.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `p.kani_fn.as_deref(…).ok_or_else(…)`
- [ ] `cli::generate::find_crate_root` — `src/cli/generate/mod.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `dir.parent(…)`
- [ ] `cli::generate::proof_crate_gen::find_elicitation_paths` — `src/cli/generate/proof_crate_gen.rs:588` — `ERROR-SITE-MATCH-ERR` — source `cargo_toml_text.parse(…)`
- [ ] `cli::generate::proof_crate_gen::read_workspace_dep_names` — `src/cli/generate/proof_crate_gen.rs:688` — `ERROR-SITE-MATCH-ERR` — source `text.parse(…)`
- [ ] `cli::generate::proof_crate_gen::read_workspace_package_fields` — `src/cli/generate/proof_crate_gen.rs:708` — `ERROR-SITE-MATCH-ERR` — source `text.parse(…)`
- [ ] `cli::generate::proof_crate_gen::read_crate_version` — `src/cli/generate/proof_crate_gen.rs:724` — `ERROR-SITE-QUESTION-MARK` — source `text.parse(…).ok(…)`
- [ ] `cli::generate::proof_crate_gen::read_kani_skip_features` — `src/cli/generate/proof_crate_gen.rs:940` — `ERROR-SITE-MATCH-ERR` — source `text.parse(…)`
- [ ] `cli::generate::proof_crate_gen::read_default_features` — `src/cli/generate/proof_crate_gen.rs:966` — `ERROR-SITE-MATCH-ERR` — source `text.parse(…)`
- [ ] `cli::generate::scanner::parse_formal_method_creusot_body` — `src/cli/generate/scanner.rs:64` — `ERROR-SITE-MATCH-ERR` — source `list.parse_args_with(…)`
- [ ] `cli::generate::scanner::creusot_delegation_rewrite` — `src/cli/generate/scanner.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `new_path.segments.last_mut(…)`
- [ ] `cli::generate::scanner::parse_formal_method_creusot_requires` — `src/cli/generate/scanner.rs:144` — `ERROR-SITE-MATCH-ERR` — source `list.parse_args_with(…)`
- [ ] `cli::generate::scanner::extract_single_generic_arg` — `src/cli/generate/scanner.rs:727` — `ERROR-SITE-QUESTION-MARK` — source `tp.path.segments.last(…)`
- [ ] `cli::generate::scanner::parse_prop_attr` — `src/cli/generate/scanner.rs:753` — `ERROR-SITE-MATCH-ERR` — source `list.parse_args_with(…)`
- [ ] `cli::generate::scanner::parse_vsm_transitions_attr` — `src/cli/generate/scanner.rs:796` — `ERROR-SITE-QUESTION-MARK` — source `list.parse_args_with(…).ok(…)`
- [ ] `cli::generate::scanner::parse_formal_method_verus_class` — `src/cli/generate/scanner.rs:874` — `ERROR-SITE-MATCH-ERR` — source `list.parse_args_with(…)`
- [ ] `cli::generate::verus_gen::generate_verus_file` — `src/cli/generate/verus_gen.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `p.verus_inv_body.as_deref(…).ok_or_else(…)`
- [ ] `cli::generate::verus_gen::extract_inv_arm` — `src/cli/generate/verus_gen.rs:667` — `ERROR-SITE-QUESTION-MARK` — source `inv_body.find(…)`
- [ ] `cli::handle_graph` — `src/cli/mod.rs:600` — `ERROR-SITE-QUESTION-MARK` — source `file.write_all(…)`
- [ ] `cli::prove::run_kani` — `src/cli/prove.rs:285` — `ERROR-SITE-QUESTION-MARK` — source `config.kani_package.as_deref(…).ok_or_else(…)`
- [ ] `cli::prove::list_kani_harnesses` — `src/cli/prove.rs:508` — `ERROR-SITE-QUESTION-MARK` — source `cmd.output(…).context(…)`
- [ ] `cli::prove::run_harness_timed` — `src/cli/prove.rs:609` — `ERROR-SITE-QUESTION-MARK` — source `cmd.spawn(…).context(…)`
- [ ] `cli::prove::run_harness_timed` — `src/cli/prove.rs:610` — `ERROR-SITE-QUESTION-MARK` — source `child.wait(…).context(…)`
- [ ] `cli::prove::load_passed_harnesses` — `src/cli/prove.rs:628` — `ERROR-SITE-QUESTION-MARK` — source `cols.next(…)`
- [ ] `cli::prove::load_passed_harnesses` — `src/cli/prove.rs:629` — `ERROR-SITE-QUESTION-MARK` — source `cols.next(…)`
- [ ] `cli::prove::load_passed_harnesses` — `src/cli/prove.rs:630` — `ERROR-SITE-QUESTION-MARK` — source `cols.next(…)`
- [ ] `cli::prove::run_creusot` — `src/cli/prove.rs:865` — `ERROR-SITE-QUESTION-MARK` — source `config.creusot_package.as_deref(…).ok_or_else(…)`
- [ ] `cli::prove::log_command_context` — `src/cli/prove.rs:1061` — `ERROR-SITE-MAP-ERR` — source `log.lock(…)`
- [ ] `cli::prove::execute_with_progress` — `src/cli/prove.rs:1105` — `ERROR-SITE-QUESTION-MARK` — source `cmd.spawn(…).with_context(…)`
- [ ] `cli::prove::execute_with_progress` — `src/cli/prove.rs:1155` — `ERROR-SITE-QUESTION-MARK` — source `child.wait(…).context(…)`
- [ ] `cli::prove::execute_with_progress` — `src/cli/prove.rs:1161` — `ERROR-SITE-QUESTION-MARK` — source `child.try_wait(…)`
- [ ] `cli::prove::execute_timed` — `src/cli/prove.rs:1218` — `ERROR-SITE-QUESTION-MARK` — source `cmd.spawn(…).with_context(…)`
- [ ] `cli::prove::execute_timed` — `src/cli/prove.rs:1276` — `ERROR-SITE-QUESTION-MARK` — source `child.wait(…).context(…)`
- [ ] `cli::prove::execute_timed` — `src/cli/prove.rs:1282` — `ERROR-SITE-QUESTION-MARK` — source `child.try_wait(…)`
- [ ] `client::ElicitClient::style_or_default` — `src/client.rs:123` — `ERROR-SITE-MATCH-ERR` — source `self.style_context.get_style(…)`
- [ ] `client::ElicitClient::style_or_elicit` — `src/client.rs:158` — `ERROR-SITE-QUESTION-MARK` — source `self.style_context.get_style(…)`
- [ ] `client::ElicitClient::current_style` — `src/client.rs:180` — `ERROR-SITE-QUESTION-MARK` — source `self.style_context.get_style(…)`
- [ ] `communicator` — `src/communicator.rs:93` — `ERROR-SITE-QUESTION-MARK` — source `self.style_context(…).get_style(…)`
- [ ] `communicator` — `src/communicator.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `self.style_context(…).get_style(…)`
- [ ] `communicator::StyleContext::set_style` — `src/communicator.rs:251` — `ERROR-SITE-MAP-ERR` — source `self.styles.write(…)`
- [ ] `communicator::StyleContext::get_style` — `src/communicator.rs:272` — `ERROR-SITE-MAP-ERR` — source `self.styles.read(…)`
- [ ] `communicator::StyleContext::set_field_prompt` — `src/communicator.rs:298` — `ERROR-SITE-MAP-ERR` — source `self.field_prompt.write(…)`
- [ ] `communicator::StyleContext::take_field_prompt` — `src/communicator.rs:317` — `ERROR-SITE-MAP-ERR` — source `self.field_prompt.write(…)`
- [ ] `communicator::StyleContext::prompt_for_type` — `src/communicator.rs:344` — `ERROR-SITE-QUESTION-MARK` — source `self.take_field_prompt(…)`
- [ ] `communicator::StyleContext::prompt_for_type` — `src/communicator.rs:348` — `ERROR-SITE-MAP-ERR` — source `self.styles.read(…)`
- [ ] `communicator::ElicitationContext::push` — `src/communicator.rs:393` — `ERROR-SITE-MAP-ERR` — source `self.stack.write(…)`
- [ ] `communicator::ElicitationContext::pop` — `src/communicator.rs:416` — `ERROR-SITE-MAP-ERR` — source `self.stack.write(…)`
- [ ] `communicator::ElicitationContext::current` — `src/communicator.rs:440` — `ERROR-SITE-MAP-ERR` — source `self.stack.read(…)`
- [ ] `communicator::ElicitationContext::depth` — `src/communicator.rs:457` — `ERROR-SITE-MAP-ERR` — source `self.stack.read(…)`
- [ ] `communicator::ElicitationContext::stack` — `src/communicator.rs:475` — `ERROR-SITE-MAP-ERR` — source `self.stack.read(…)`
- [ ] `containers::array::?::elicit` — `src/containers/array.rs:73` — `ERROR-SITE-MAP-ERR` — source `items.try_into(…)`
- [ ] `datetime_chrono::Utc::elicit` — `src/datetime_chrono.rs:2013` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::Local::elicit` — `src/datetime_chrono.rs:2151` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::WeekdaySet::elicit` — `src/datetime_chrono.rs:2906` — `ERROR-SITE-QUESTION-MARK` — source `all_days.iter(…).find(…).map(…).ok_or_else(…)`
- [ ] `datetime_chrono::OutOfRange::elicit` — `src/datetime_chrono.rs:3319` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::OutOfRangeError::elicit` — `src/datetime_chrono.rs:3519` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::OutOfRangeError::elicit` — `src/datetime_chrono.rs:3529` — `ERROR-SITE-MATCH-ERR` — source `neg.to_std(…)`
- [ ] `datetime_chrono::OutOfRangeErrorWrap::deserialize` — `src/datetime_chrono.rs:3607` — `ERROR-SITE-QUESTION-MARK` — source `neg.to_std(…).err(…).ok_or_else(…)`
- [ ] `datetime_chrono::ParseMonthError::elicit` — `src/datetime_chrono.rs:4072` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::ParseWeekdayError::elicit` — `src/datetime_chrono.rs:4281` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::InternalNumeric::elicit` — `src/datetime_chrono.rs:4502` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::InternalFixed::elicit` — `src/datetime_chrono.rs:4766` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4922` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5302` — `ERROR-SITE-QUESTION-MARK` — source `serializer.serialize_struct(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5303` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5304` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5305` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5306` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5307` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5308` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5309` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5310` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5311` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5312` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5313` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5314` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5315` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5316` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5317` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5318` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5319` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5320` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5321` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5322` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::ParsedWrap::serialize` — `src/datetime_chrono.rs:5323` — `ERROR-SITE-QUESTION-MARK` — source `state.serialize_field(…)`
- [ ] `datetime_chrono::NaiveDateDaysIterator::elicit` — `src/datetime_chrono.rs:5575` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::NaiveDateWeeksIterator::elicit` — `src/datetime_chrono.rs:5815` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::LocalResult::elicit` — `src/datetime_chrono.rs:6121` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6531` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_chrono::OwnedStrftimeItems::elicit` — `src/datetime_chrono.rs:6805` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_or_default(…)`
- [ ] `datetime_jiff::Timestamp::elicit` — `src/datetime_jiff.rs:244` — `ERROR-SITE-MAP-ERR` — source `iso_string.parse(…)`
- [ ] `datetime_jiff::Timestamp::elicit` — `src/datetime_jiff.rs:273` — `ERROR-SITE-MAP-ERR` — source `dt.to_zoned(…).map(…)`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:346` — `ERROR-SITE-MAP-ERR` — source `iso_string.parse(…)`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:395` — `ERROR-SITE-MAP-ERR` — source `dt.to_zoned(…)`
- [ ] `datetime_jiff::CivilDateTime::elicit` — `src/datetime_jiff.rs:466` — `ERROR-SITE-MAP-ERR` — source `iso_string.parse(…)`
- [ ] `dynamic::contextual::ContextualEntry::new` — `src/dynamic/contextual.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `factory.instantiate(…)`
- [ ] `dynamic::DynamicToolRegistry::instantiate_for` — `src/dynamic/mod.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `self.factories.iter(…).find(…).ok_or_else(…)`
- [ ] `dynamic::DynamicToolRegistry::instantiate_for` — `src/dynamic/mod.rs:389` — `ERROR-SITE-QUESTION-MARK` — source `slots.get(…).ok_or_else(…)`
- [ ] `dynamic::DynamicToolRegistry::instantiate_for` — `src/dynamic/mod.rs:398` — `ERROR-SITE-QUESTION-MARK` — source `factory.instantiate(…)`
- [ ] `dynamic::DynamicToolRegistry::invoke_dynamic` — `src/dynamic/mod.rs:461` — `ERROR-SITE-QUESTION-MARK` — source `entries.iter(…).flat_map(…).find(…)`
- [ ] `dynamic::DynamicToolRegistry::call_tool` — `src/dynamic/mod.rs:527` — `ERROR-SITE-QUESTION-MARK` — source `args.get(…).and_then(…).ok_or_else(…)`
- [ ] `dynamic::DynamicToolRegistry::call_tool` — `src/dynamic/mod.rs:550` — `ERROR-SITE-QUESTION-MARK` — source `entries.iter(…).flat_map(…).find(…).ok_or_else(…)`
- [ ] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:618` — `ERROR-SITE-MAP-ERR` — source `self.to_source(…)`
- [ ] `mcp::parsing::extract_value` — `src/mcp/parsing.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `result.content.into_iter(…).find_map(…).ok_or_else(…)`
- [ ] `mcp::parsing::parse_integer` — `src/mcp/parsing.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `n.as_i64(…).ok_or_else(…)`
- [ ] `mcp::parsing::parse_integer` — `src/mcp/parsing.rs:86` — `ERROR-SITE-MAP-ERR` — source `s.trim(…).parse(…)`
- [ ] `plugin_registry::PluginRegistry::call_tool` — `src/plugin_registry.rs:158` — `ERROR-SITE-QUESTION-MARK` — source `self.dispatch.get(…).copied(…).ok_or_else(…)`
- [ ] `primitives::clap_types::value_range::ValueRange::elicit` — `src/primitives/clap_types/value_range.rs:42` — `ERROR-SITE-MAP-ERR` — source `min_str.trim(…).parse(…)`
- [ ] `primitives::clap_types::value_range::ValueRange::elicit` — `src/primitives/clap_types/value_range.rs:51` — `ERROR-SITE-MAP-ERR` — source `max_str.trim(…).parse(…)`
- [ ] `primitives::clap_types::value_range::ValueRange::elicit` — `src/primitives/clap_types/value_range.rs:60` — `ERROR-SITE-MAP-ERR` — source `s.parse(…)`
- [ ] `primitives::http::proxy::ProxyHeaderMap::build_raw` — `src/primitives/http/proxy.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `entry.value.build_raw(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::with_step` — `src/primitives/http/proxy.rs:394` — `ERROR-SITE-MATCH-ERR` — source `header_value.build_raw(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::with_step` — `src/primitives/http/proxy.rs:405` — `ERROR-SITE-MATCH-ERR` — source `headers.build_raw(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::with_step` — `src/primitives/http/proxy.rs:416` — `ERROR-SITE-MATCH-ERR` — source `entry.build_raw(…)`
- [ ] `primitives::http::proxy::apply_step` — `src/primitives/http/proxy.rs:536` — `ERROR-SITE-QUESTION-MARK` — source `header_value.build_raw(…)`
- [ ] `primitives::http::proxy::apply_step` — `src/primitives/http/proxy.rs:538` — `ERROR-SITE-QUESTION-MARK` — source `headers.build_raw(…)`
- [ ] `primitives::http::proxy::apply_step` — `src/primitives/http/proxy.rs:540` — `ERROR-SITE-QUESTION-MARK` — source `no_proxy.as_ref(…).map(…).transpose(…)`
- [ ] `primitives::http::redirect::ReqwestRedirectPolicy::build_raw` — `src/primitives/http/redirect.rs:336` — `ERROR-SITE-QUESTION-MARK` — source `self.handler.clone(…).ok_or_else(…)`
- [ ] `primitives::http::response::capture_reqwest_response` — `src/primitives/http/response.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `builder.headers_mut(…).ok_or_else(…)`
- [ ] `primitives::http::response::capture_reqwest_response` — `src/primitives/http/response.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `builder.body(…)`
- [ ] `primitives::network::IpAddr::elicit` — `src/primitives/network.rs:30` — `ERROR-SITE-MATCH-ERR` — source `ip_str.parse(…)`
- [ ] `primitives::network::Ipv4Addr::elicit` — `src/primitives/network.rs:74` — `ERROR-SITE-MATCH-ERR` — source `ip_str.parse(…)`
- [ ] `primitives::network::Ipv6Addr::elicit` — `src/primitives/network.rs:118` — `ERROR-SITE-MATCH-ERR` — source `ip_str.parse(…)`
- [ ] `primitives::network::SocketAddr::elicit` — `src/primitives/network.rs:162` — `ERROR-SITE-MATCH-ERR` — source `addr_str.parse(…)`
- [ ] `primitives::network::SocketAddrV4::elicit` — `src/primitives/network.rs:206` — `ERROR-SITE-MATCH-ERR` — source `addr_str.parse(…)`
- [ ] `primitives::network::SocketAddrV6::elicit` — `src/primitives/network.rs:250` — `ERROR-SITE-MATCH-ERR` — source `addr_str.parse(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:110` — `ERROR-SITE-MAP-ERR` — source `idx_str.trim(…).parse(…)`
- [ ] `primitives::ratatui_types::style::Style::try_from` — `src/primitives/ratatui_types/style.rs:63` — `ERROR-SITE-MAP-ERR` — source `fg_str.parse(…)`
- [ ] `primitives::ratatui_types::style::Style::try_from` — `src/primitives/ratatui_types/style.rs:69` — `ERROR-SITE-MAP-ERR` — source `bg_str.parse(…)`
- [ ] `primitives::string::String::elicit` — `src/primitives/string.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_context(…).take_field_prompt(…)`
- [ ] `proxy::Result::into_proxy` — `src/proxy.rs:122` — `ERROR-SITE-MAP-ERR` — source `self.map(…)`
- [ ] `proxy::Result::from_proxy` — `src/proxy.rs:126` — `ERROR-SITE-MAP-ERR` — source `proxy.map(…)`
- [ ] `value_impl::elicit_number` — `src/value_impl.rs:203` — `ERROR-SITE-MAP-ERR` — source `text.parse(…)`
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `version_str.lines(…).find(…)`
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `version_str.lines(…).find(…)?.split_whitespace(…).last(…)`
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `e.ok(…)`
- [ ] `verification::creusot_runner::run_creusot_module` — `src/verification/creusot_runner.rs:287` — `ERROR-SITE-QUESTION-MARK` — source `cmd.output(…).with_context(…)`
- [ ] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:387` — `ERROR-SITE-QUESTION-MARK` — source `writer.serialize(…).context(…)`
- [ ] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:390` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…).context(…)`
- [ ] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:400` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…).context(…)`
- [ ] `verification::creusot_runner::show_summary` — `src/verification/creusot_runner.rs:452` — `ERROR-SITE-QUESTION-MARK` — source `result.context(…)`
- [ ] `verification::creusot_runner::run_creusot_module_prove` — `src/verification/creusot_runner.rs:728` — `ERROR-SITE-QUESTION-MARK` — source `cmd.output(…).with_context(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:857` — `ERROR-SITE-QUESTION-MARK` — source `module_writer.serialize(…).context(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:860` — `ERROR-SITE-QUESTION-MARK` — source `module_writer.flush(…).context(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:865` — `ERROR-SITE-QUESTION-MARK` — source `goals_writer.serialize(…).context(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:869` — `ERROR-SITE-QUESTION-MARK` — source `goals_writer.flush(…).context(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:881` — `ERROR-SITE-QUESTION-MARK` — source `module_writer.flush(…).context(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:884` — `ERROR-SITE-QUESTION-MARK` — source `goals_writer.flush(…).context(…)`
- [ ] `verification::runner::run_all` — `src/verification/runner.rs:990` — `ERROR-SITE-QUESTION-MARK` — source `harness.run(…)`
- [ ] `verification::runner::run_all` — `src/verification/runner.rs:991` — `ERROR-SITE-QUESTION-MARK` — source `writer.serialize(…).context(…)`
- [ ] `verification::runner::run_all` — `src/verification/runner.rs:994` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…).context(…)`
- [ ] `verification::runner::already_passed` — `src/verification/runner.rs:1039` — `ERROR-SITE-QUESTION-MARK` — source `result.context(…)`
- [ ] `verification::runner::show_summary` — `src/verification/runner.rs:1066` — `ERROR-SITE-QUESTION-MARK` — source `result.context(…)`
- [ ] `verification::runner::show_failed` — `src/verification/runner.rs:1104` — `ERROR-SITE-QUESTION-MARK` — source `result.context(…)`
- [ ] `verification::types::bools::BoolDefault::elicit` — `src/verification/types/bools.rs:287` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_context(…).prompt_for_type(…)`
- [ ] `verification::types::bools::BoolDefault::elicit` — `src/verification/types/bools.rs:297` — `ERROR-SITE-MAP-ERR` — source `response.trim(…).parse(…)`
- [ ] `verification::types::pathbufs::PathBufReadable::new` — `src/verification/types/pathbufs.rs:103` — `ERROR-SITE-MATCH-ERR` — source `path.metadata(…)`
- [ ] `verification::types::strings::StringDefault::elicit` — `src/verification/types/strings.rs:282` — `ERROR-SITE-QUESTION-MARK` — source `communicator.style_context(…).prompt_for_type(…)`
- [ ] `verification::verus_runner::run_verus_proof` — `src/verification/verus_runner.rs:607` — `ERROR-SITE-QUESTION-MARK` — source `cmd.output(…).with_context(…)`
- [ ] `verification::verus_runner::parse_verus_json_for_proof` — `src/verification/verus_runner.rs:682` — `ERROR-SITE-QUESTION-MARK` — source `data.get(…).and_then(…).context(…)`
- [ ] `verification::verus_runner::parse_verus_json_for_proof` — `src/verification/verus_runner.rs:692` — `ERROR-SITE-QUESTION-MARK` — source `details.get(…).and_then(…).context(…)`
- [ ] `verification::verus_runner::run_all_proofs` — `src/verification/verus_runner.rs:783` — `ERROR-SITE-QUESTION-MARK` — source `writer.serialize(…).with_context(…)`
- [ ] `verification::verus_runner::run_all_proofs` — `src/verification/verus_runner.rs:786` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`

#### `opaque`

- [ ] `cli::prove::find_package_dir` — `src/cli/prove.rs:587` — `ERROR-SITE-OK-OR` — source `….as_str(…)`
- [ ] `cli::prove::find_package_dir` — `src/cli/prove.rs:587` — `ERROR-SITE-QUESTION-MARK` — source `….as_str(…).ok_or_else(…)`
- [ ] `collections::btreemap::BTreeMap::elicit` — `src/collections/btreemap.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::btreemap::BTreeMap::elicit` — `src/collections/btreemap.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::btreemap::BTreeMap::elicit` — `src/collections/btreemap.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::btreemap::BTreeMap::elicit` — `src/collections/btreemap.rs:88` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::btreemap::BTreeMap::elicit` — `src/collections/btreemap.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::btreeset::BTreeSet::elicit` — `src/collections/btreeset.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::btreeset::BTreeSet::elicit` — `src/collections/btreeset.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::btreeset::BTreeSet::elicit` — `src/collections/btreeset.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::choice_set::ChoiceSet::elicit` — `src/collections/choice_set.rs:115` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::hashmap::HashMap::elicit` — `src/collections/hashmap.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::hashmap::HashMap::elicit` — `src/collections/hashmap.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::hashmap::HashMap::elicit` — `src/collections/hashmap.rs:84` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::hashmap::HashMap::elicit` — `src/collections/hashmap.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::hashmap::HashMap::elicit` — `src/collections/hashmap.rs:101` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::hashset::HashSet::elicit` — `src/collections/hashset.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::hashset::HashSet::elicit` — `src/collections/hashset.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::hashset::HashSet::elicit` — `src/collections/hashset.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::linkedlist::LinkedList::elicit` — `src/collections/linkedlist.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::linkedlist::LinkedList::elicit` — `src/collections/linkedlist.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::linkedlist::LinkedList::elicit` — `src/collections/linkedlist.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::vecdeque::VecDeque::elicit` — `src/collections/vecdeque.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::vecdeque::VecDeque::elicit` — `src/collections/vecdeque.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `collections::vecdeque::VecDeque::elicit` — `src/collections/vecdeque.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `containers::array::?::elicit` — `src/containers/array.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `containers::option::Option::elicit` — `src/containers/option.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `containers::result::Result::elicit` — `src/containers/result.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `containers::result::Result::elicit` — `src/containers/result.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `containers::result::Result::elicit` — `src/containers/result.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `containers::vec::Vec::elicit` — `src/containers/vec.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `containers::vec::Vec::elicit` — `src/containers/vec.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `containers::vec::Vec::elicit` — `src/containers/vec.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `contracts::Established::elicit` — `src/contracts.rs:603` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTimeUtcGenerationMode::elicit` — `src/datetime_chrono.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTimeUtcGenerationMode::elicit` — `src/datetime_chrono.rs:127` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveDateTimeGenerationMode::elicit` — `src/datetime_chrono.rs:281` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveDateTimeGenerationMode::elicit` — `src/datetime_chrono.rs:301` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:416` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:424` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:446` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:515` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:544` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:549` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveDateTime::elicit` — `src/datetime_chrono.rs:634` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveDateTime::elicit` — `src/datetime_chrono.rs:642` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveDateTime::elicit` — `src/datetime_chrono.rs:662` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Weekday::elicit` — `src/datetime_chrono.rs:780` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveDate::elicit` — `src/datetime_chrono.rs:882` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveTime::elicit` — `src/datetime_chrono.rs:968` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Month::elicit` — `src/datetime_chrono.rs:1123` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::TimeDelta::elicit` — `src/datetime_chrono.rs:1237` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Days::elicit` — `src/datetime_chrono.rs:1693` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Months::elicit` — `src/datetime_chrono.rs:1865` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::FixedOffset::elicit` — `src/datetime_chrono.rs:2297` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::IsoWeek::elicit` — `src/datetime_chrono.rs:2476` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::IsoWeek::elicit` — `src/datetime_chrono.rs:2492` — `ERROR-SITE-MAP-ERR` — source `….parse(…)`
- [ ] `datetime_chrono::IsoWeek::elicit` — `src/datetime_chrono.rs:2492` — `ERROR-SITE-QUESTION-MARK` — source `….parse(…).map_err(…)`
- [ ] `datetime_chrono::IsoWeek::elicit` — `src/datetime_chrono.rs:2497` — `ERROR-SITE-MAP-ERR` — source `….parse(…)`
- [ ] `datetime_chrono::IsoWeek::elicit` — `src/datetime_chrono.rs:2497` — `ERROR-SITE-QUESTION-MARK` — source `….parse(…).map_err(…)`
- [ ] `datetime_chrono::IsoWeekWrap::into_inner` — `src/datetime_chrono.rs:2585` — `ERROR-SITE-QUESTION-MARK` — source `….parse(…).ok(…)`
- [ ] `datetime_chrono::IsoWeekWrap::into_inner` — `src/datetime_chrono.rs:2586` — `ERROR-SITE-QUESTION-MARK` — source `….parse(…).ok(…)`
- [ ] `datetime_chrono::NaiveWeek::elicit` — `src/datetime_chrono.rs:2681` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveWeek::elicit` — `src/datetime_chrono.rs:2682` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveWeekWrap::elicit` — `src/datetime_chrono.rs:2789` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveWeekWrap::elicit` — `src/datetime_chrono.rs:2790` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::WeekdaySet::elicit` — `src/datetime_chrono.rs:2876` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OffsetFormat::elicit` — `src/datetime_chrono.rs:3087` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OffsetFormat::elicit` — `src/datetime_chrono.rs:3088` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OffsetFormat::elicit` — `src/datetime_chrono.rs:3094` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OffsetFormat::elicit` — `src/datetime_chrono.rs:3103` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::ParseError::elicit` — `src/datetime_chrono.rs:3732` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::ParseMonthError::elicit` — `src/datetime_chrono.rs:4077` — `ERROR-SITE-MATCH-ERR` — source `….parse(…)`
- [ ] `datetime_chrono::ParseMonthErrorWrap::deserialize` — `src/datetime_chrono.rs:4155` — `ERROR-SITE-OK-OR` — source `….parse(…).err(…)`
- [ ] `datetime_chrono::ParseMonthErrorWrap::deserialize` — `src/datetime_chrono.rs:4155` — `ERROR-SITE-QUESTION-MARK` — source `….parse(…).err(…).ok_or_else(…)`
- [ ] `datetime_chrono::ParseWeekdayError::elicit` — `src/datetime_chrono.rs:4286` — `ERROR-SITE-MATCH-ERR` — source `….parse(…)`
- [ ] `datetime_chrono::ParseWeekdayErrorWrap::deserialize` — `src/datetime_chrono.rs:4364` — `ERROR-SITE-OK-OR` — source `….parse(…).err(…)`
- [ ] `datetime_chrono::ParseWeekdayErrorWrap::deserialize` — `src/datetime_chrono.rs:4364` — `ERROR-SITE-QUESTION-MARK` — source `….parse(…).err(…).ok_or_else(…)`
- [ ] `datetime_chrono::InternalFixed::elicit` — `src/datetime_chrono.rs:4772` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4924` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4925` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4926` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4927` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4928` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4929` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4930` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4931` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4932` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4933` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4934` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4935` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4936` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4937` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4938` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4939` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4940` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4941` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4942` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4943` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::Parsed::elicit` — `src/datetime_chrono.rs:4944` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveDateDaysIterator::elicit` — `src/datetime_chrono.rs:5577` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::NaiveDateWeeksIterator::elicit` — `src/datetime_chrono.rs:5817` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::LocalResult::elicit` — `src/datetime_chrono.rs:6128` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::LocalResult::elicit` — `src/datetime_chrono.rs:6140` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::LocalResult::elicit` — `src/datetime_chrono.rs:6145` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::LocalResult::elicit` — `src/datetime_chrono.rs:6146` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::LocalResultWrap::elicit` — `src/datetime_chrono.rs:6331` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6543` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6554` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6559` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6564` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6565` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6573` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_chrono::OwnedStrftimeItems::elicit` — `src/datetime_chrono.rs:6807` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_common::DateTimeInputMethod::elicit` — `src/datetime_common.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:155` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:166` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::TimestampGenerationMode::elicit` — `src/datetime_jiff.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::TimestampGenerationMode::elicit` — `src/datetime_jiff.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::Timestamp::elicit` — `src/datetime_jiff.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::Timestamp::elicit` — `src/datetime_jiff.rs:233` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::Timestamp::elicit` — `src/datetime_jiff.rs:253` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:327` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:335` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:355` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:360` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::CivilDateTime::elicit` — `src/datetime_jiff.rs:447` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::CivilDateTime::elicit` — `src/datetime_jiff.rs:455` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_jiff::CivilDateTime::elicit` — `src/datetime_jiff.rs:475` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::InstantGenerationMode::elicit` — `src/datetime_time.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::InstantGenerationMode::elicit` — `src/datetime_time.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::InstantGenerationMode::elicit` — `src/datetime_time.rs:167` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Instant::elicit` — `src/datetime_time.rs:291` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::OffsetDateTimeGenerationMode::elicit` — `src/datetime_time.rs:398` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::OffsetDateTimeGenerationMode::elicit` — `src/datetime_time.rs:418` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::OffsetDateTimeGenerationMode::elicit` — `src/datetime_time.rs:419` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:529` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:538` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:559` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:564` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:652` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:660` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:684` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:757` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:766` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:775` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:830` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:839` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:851` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Duration::elicit` — `src/datetime_time.rs:906` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Duration::elicit` — `src/datetime_time.rs:915` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Month::elicit` — `src/datetime_time.rs:1022` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::Weekday::elicit` — `src/datetime_time.rs:1141` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::UtcDateTime::elicit` — `src/datetime_time.rs:1219` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::UtcOffset::elicit` — `src/datetime_time.rs:1281` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `datetime_time::ComponentRange::elicit` — `src/datetime_time.rs:1371` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `dynamic::DynamicToolRegistry::notify_tool_list_changed` — `src/dynamic/mod.rs:331` — `ERROR-SITE-IF-LET-ERR` — source `…`
- [ ] `elicit_json::T::elicit_json` — `src/elicit_json.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `mcp_wrapper::ElicitToolOutput::elicit` — `src/mcp_wrapper.rs:148` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action::Action::elicit` — `src/primitives/accesskit_types/action.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:114` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_request::ActionRequest::elicit` — `src/primitives/accesskit_types/action_request.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_request::ActionRequest::elicit` — `src/primitives/accesskit_types/action_request.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_request::ActionRequest::elicit` — `src/primitives/accesskit_types/action_request.rs:28` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::action_request::ActionRequest::elicit` — `src/primitives/accesskit_types/action_request.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::aria_current::AriaCurrent::elicit` — `src/primitives/accesskit_types/aria_current.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::auto_complete::AutoComplete::elicit` — `src/primitives/accesskit_types/auto_complete.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::color::Color::elicit` — `src/primitives/accesskit_types/color.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::color::Color::elicit` — `src/primitives/accesskit_types/color.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::color::Color::elicit` — `src/primitives/accesskit_types/color.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::color::Color::elicit` — `src/primitives/accesskit_types/color.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::custom_action::CustomAction::elicit` — `src/primitives/accesskit_types/custom_action.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::custom_action::CustomAction::elicit` — `src/primitives/accesskit_types/custom_action.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Point::elicit` — `src/primitives/accesskit_types/geometry.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Point::elicit` — `src/primitives/accesskit_types/geometry.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Vec2::elicit` — `src/primitives/accesskit_types/geometry.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Vec2::elicit` — `src/primitives/accesskit_types/geometry.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Size::elicit` — `src/primitives/accesskit_types/geometry.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Size::elicit` — `src/primitives/accesskit_types/geometry.rs:209` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Rect::elicit` — `src/primitives/accesskit_types/geometry.rs:297` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Rect::elicit` — `src/primitives/accesskit_types/geometry.rs:298` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Rect::elicit` — `src/primitives/accesskit_types/geometry.rs:299` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Rect::elicit` — `src/primitives/accesskit_types/geometry.rs:300` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Affine::elicit` — `src/primitives/accesskit_types/geometry.rs:407` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Affine::elicit` — `src/primitives/accesskit_types/geometry.rs:408` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Affine::elicit` — `src/primitives/accesskit_types/geometry.rs:409` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Affine::elicit` — `src/primitives/accesskit_types/geometry.rs:410` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Affine::elicit` — `src/primitives/accesskit_types/geometry.rs:411` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::geometry::Affine::elicit` — `src/primitives/accesskit_types/geometry.rs:412` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::has_popup::HasPopup::elicit` — `src/primitives/accesskit_types/has_popup.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::invalid::Invalid::elicit` — `src/primitives/accesskit_types/invalid.rs:47` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::list_style::ListStyle::elicit` — `src/primitives/accesskit_types/list_style.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::live::Live::elicit` — `src/primitives/accesskit_types/live.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::node::Node::elicit` — `src/primitives/accesskit_types/node.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::node_id::NodeId::elicit` — `src/primitives/accesskit_types/node_id.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::orientation::Orientation::elicit` — `src/primitives/accesskit_types/orientation.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::role::Role::elicit` — `src/primitives/accesskit_types/role.rs:232` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::scroll_hint::ScrollHint::elicit` — `src/primitives/accesskit_types/scroll_hint.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::scroll_unit::ScrollUnit::elicit` — `src/primitives/accesskit_types/scroll_unit.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::sort_direction::SortDirection::elicit` — `src/primitives/accesskit_types/sort_direction.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_align::TextAlign::elicit` — `src/primitives/accesskit_types/text_align.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_decoration::TextDecoration::elicit` — `src/primitives/accesskit_types/text_decoration.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_decoration::TextDecoration::elicit` — `src/primitives/accesskit_types/text_decoration.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_decoration_style::TextDecorationStyle::elicit` — `src/primitives/accesskit_types/text_decoration_style.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_direction::TextDirection::elicit` — `src/primitives/accesskit_types/text_direction.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_position::TextPosition::elicit` — `src/primitives/accesskit_types/text_position.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_position::TextPosition::elicit` — `src/primitives/accesskit_types/text_position.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_selection::TextSelection::elicit` — `src/primitives/accesskit_types/text_selection.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::text_selection::TextSelection::elicit` — `src/primitives/accesskit_types/text_selection.rs:28` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::toggled::Toggled::elicit` — `src/primitives/accesskit_types/toggled.rs:47` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::tree::Tree::elicit` — `src/primitives/accesskit_types/tree.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::tree::Tree::elicit` — `src/primitives/accesskit_types/tree.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::tree::Tree::elicit` — `src/primitives/accesskit_types/tree.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::tree_update::TreeUpdate::elicit` — `src/primitives/accesskit_types/tree_update.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::tree_update::TreeUpdate::elicit` — `src/primitives/accesskit_types/tree_update.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::tree_update::TreeUpdate::elicit` — `src/primitives/accesskit_types/tree_update.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::tree_update::TreeUpdate::elicit` — `src/primitives/accesskit_types/tree_update.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::accesskit_types::vertical_offset::VerticalOffset::elicit` — `src/primitives/accesskit_types/vertical_offset.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouteEntry::elicit` — `src/primitives/axum_types/descriptors.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouteEntry::elicit` — `src/primitives/axum_types/descriptors.rs:145` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouteEntry::elicit` — `src/primitives/axum_types/descriptors.rs:146` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumDbSlot::elicit` — `src/primitives/axum_types/descriptors.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumDbSlot::elicit` — `src/primitives/axum_types/descriptors.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumDbSlot::elicit` — `src/primitives/axum_types/descriptors.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouterDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:302` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouterDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:303` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouterDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:304` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouterDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:305` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouterDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:306` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouterDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumRouterDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:308` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumExtractorEntry::elicit` — `src/primitives/axum_types/descriptors.rs:419` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumExtractorEntry::elicit` — `src/primitives/axum_types/descriptors.rs:420` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumExtractorEntry::elicit` — `src/primitives/axum_types/descriptors.rs:421` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumHandlerDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:498` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumHandlerDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:499` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumHandlerDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:500` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumHandlerDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:501` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumResponseDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:585` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumResponseDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:586` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumResponseDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:587` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumServeDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:664` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumServeDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:665` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::descriptors::AxumServeDescriptor::elicit` — `src/primitives/axum_types/descriptors.rs:666` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::enums::AxumHttpMethod::elicit` — `src/primitives/axum_types/enums.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::enums::AxumExtractorKind::elicit` — `src/primitives/axum_types/enums.rs:291` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::axum_types::enums::AxumResponseKind::elicit` — `src/primitives/axum_types/enums.rs:399` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::affine::BevyAffine2::elicit` — `src/primitives/bevy_types/affine.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::affine::BevyAffine2::elicit` — `src/primitives/bevy_types/affine.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::affine::BevyAffine3A::elicit` — `src/primitives/bevy_types/affine.rs:197` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::affine::BevyAffine3A::elicit` — `src/primitives/bevy_types/affine.rs:198` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::affine::BevyDAffine2::elicit` — `src/primitives/bevy_types/affine.rs:320` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::affine::BevyDAffine2::elicit` — `src/primitives/bevy_types/affine.rs:321` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::affine::BevyDAffine3::elicit` — `src/primitives/bevy_types/affine.rs:438` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::affine::BevyDAffine3::elicit` — `src/primitives/bevy_types/affine.rs:439` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::animation::BevyRepeatAnimation::elicit` — `src/primitives/bevy_types/animation.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::animation::BevyRepeatAnimation::elicit` — `src/primitives/bevy_types/animation.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyFalloff::elicit` — `src/primitives/bevy_types/atmosphere.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyFalloff::elicit` — `src/primitives/bevy_types/atmosphere.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyFalloff::elicit` — `src/primitives/bevy_types/atmosphere.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyFalloff::elicit` — `src/primitives/bevy_types/atmosphere.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyPhaseFunction::elicit` — `src/primitives/bevy_types/atmosphere.rs:311` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyPhaseFunction::elicit` — `src/primitives/bevy_types/atmosphere.rs:328` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyScatteringTerm::elicit` — `src/primitives/bevy_types/atmosphere.rs:469` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyScatteringTerm::elicit` — `src/primitives/bevy_types/atmosphere.rs:470` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyScatteringTerm::elicit` — `src/primitives/bevy_types/atmosphere.rs:471` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyScatteringTerm::elicit` — `src/primitives/bevy_types/atmosphere.rs:472` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyAtmosphere::elicit` — `src/primitives/bevy_types/atmosphere.rs:564` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyAtmosphere::elicit` — `src/primitives/bevy_types/atmosphere.rs:565` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::atmosphere::BevyAtmosphere::elicit` — `src/primitives/bevy_types/atmosphere.rs:566` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyPlaybackMode::elicit` — `src/primitives/bevy_types/audio.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyVolume::elicit` — `src/primitives/bevy_types/audio.rs:215` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyVolume::elicit` — `src/primitives/bevy_types/audio.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyVolume::elicit` — `src/primitives/bevy_types/audio.rs:225` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyPlaybackSettings::elicit` — `src/primitives/bevy_types/audio.rs:351` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyPlaybackSettings::elicit` — `src/primitives/bevy_types/audio.rs:352` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyPlaybackSettings::elicit` — `src/primitives/bevy_types/audio.rs:353` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyPlaybackSettings::elicit` — `src/primitives/bevy_types/audio.rs:354` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyPlaybackSettings::elicit` — `src/primitives/bevy_types/audio.rs:355` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::audio::BevyPlaybackSettings::elicit` — `src/primitives/bevy_types/audio.rs:356` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:214` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:215` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:226` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:229` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyPerspectiveProjection::elicit` — `src/primitives/bevy_types/camera.rs:484` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyPerspectiveProjection::elicit` — `src/primitives/bevy_types/camera.rs:485` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyPerspectiveProjection::elicit` — `src/primitives/bevy_types/camera.rs:486` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyPerspectiveProjection::elicit` — `src/primitives/bevy_types/camera.rs:487` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyOrthographicProjection::elicit` — `src/primitives/bevy_types/camera.rs:644` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyOrthographicProjection::elicit` — `src/primitives/bevy_types/camera.rs:645` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyOrthographicProjection::elicit` — `src/primitives/bevy_types/camera.rs:646` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::camera::BevyOrthographicProjection::elicit` — `src/primitives/bevy_types/camera.rs:647` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:437` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:450` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:453` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:455` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:456` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:457` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:458` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:459` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:461` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:464` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:466` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::input::BevyKeyCode::elicit` — `src/primitives/bevy_types/input.rs:782` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::input::BevyMouseButton::elicit` — `src/primitives/bevy_types/input.rs:957` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::input::BevyGamepadButton::elicit` — `src/primitives/bevy_types/input.rs:1219` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::input::BevyGamepadAxis::elicit` — `src/primitives/bevy_types/input.rs:1408` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::mat::BevyMat3A::elicit` — `src/primitives/bevy_types/mat.rs:520` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::mat::BevyMat3A::elicit` — `src/primitives/bevy_types/mat.rs:521` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::mat::BevyMat3A::elicit` — `src/primitives/bevy_types/mat.rs:522` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:145` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:146` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:148` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:152` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::pbr::BevyStandardMaterial::elicit` — `src/primitives/bevy_types/pbr.rs:154` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::picking::PickingInteraction::elicit` — `src/primitives/bevy_types/picking.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::picking::BevyPickable::elicit` — `src/primitives/bevy_types/picking.rs:161` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::picking::BevyPickable::elicit` — `src/primitives/bevy_types/picking.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::quat::BevyQuat::elicit` — `src/primitives/bevy_types/quat.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::quat::BevyQuat::elicit` — `src/primitives/bevy_types/quat.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::quat::BevyQuat::elicit` — `src/primitives/bevy_types/quat.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::quat::BevyQuat::elicit` — `src/primitives/bevy_types/quat.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::quat::BevyDQuat::elicit` — `src/primitives/bevy_types/quat.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::quat::BevyDQuat::elicit` — `src/primitives/bevy_types/quat.rs:205` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::quat::BevyDQuat::elicit` — `src/primitives/bevy_types/quat.rs:206` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::quat::BevyDQuat::elicit` — `src/primitives/bevy_types/quat.rs:207` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyDir2::elicit` — `src/primitives/bevy_types/ray.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyDir2::elicit` — `src/primitives/bevy_types/ray.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyDir3::elicit` — `src/primitives/bevy_types/ray.rs:182` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyDir3::elicit` — `src/primitives/bevy_types/ray.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyDir3::elicit` — `src/primitives/bevy_types/ray.rs:184` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyDir3A::elicit` — `src/primitives/bevy_types/ray.rs:311` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyDir3A::elicit` — `src/primitives/bevy_types/ray.rs:312` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyDir3A::elicit` — `src/primitives/bevy_types/ray.rs:313` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyRay2d::elicit` — `src/primitives/bevy_types/ray.rs:437` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyRay2d::elicit` — `src/primitives/bevy_types/ray.rs:438` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyRay3d::elicit` — `src/primitives/bevy_types/ray.rs:552` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyRay3d::elicit` — `src/primitives/bevy_types/ray.rs:553` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyLine2d::elicit` — `src/primitives/bevy_types/ray.rs:668` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ray::BevyLine3d::elicit` — `src/primitives/bevy_types/ray.rs:772` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::render_enums::BevyAlphaMode::elicit` — `src/primitives/bevy_types/render_enums.rs:155` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::render_enums::BevyAlphaMode::elicit` — `src/primitives/bevy_types/render_enums.rs:168` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::render_enums::BevyTonemapping::elicit` — `src/primitives/bevy_types/render_enums.rs:429` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::render_enums::render_primitives::Face::elicit` — `src/primitives/bevy_types/render_enums.rs:590` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::render_enums::render_primitives::FrontFace::elicit` — `src/primitives/bevy_types/render_enums.rs:688` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::render_enums::render_primitives::PrimitiveTopology::elicit` — `src/primitives/bevy_types/render_enums.rs:801` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyArc2d::elicit` — `src/primitives/bevy_types/shapes.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyArc2d::elicit` — `src/primitives/bevy_types/shapes.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyEllipse::elicit` — `src/primitives/bevy_types/shapes.rs:381` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyRectangle::elicit` — `src/primitives/bevy_types/shapes.rs:472` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyRhombus::elicit` — `src/primitives/bevy_types/shapes.rs:563` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyAnnulus::elicit` — `src/primitives/bevy_types/shapes.rs:658` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyAnnulus::elicit` — `src/primitives/bevy_types/shapes.rs:659` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyRegularPolygon::elicit` — `src/primitives/bevy_types/shapes.rs:762` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyRegularPolygon::elicit` — `src/primitives/bevy_types/shapes.rs:763` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevySegment2d::elicit` — `src/primitives/bevy_types/shapes.rs:869` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevySegment2d::elicit` — `src/primitives/bevy_types/shapes.rs:870` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyPlane2d::elicit` — `src/primitives/bevy_types/shapes.rs:972` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTriangle2d::elicit` — `src/primitives/bevy_types/shapes.rs:1062` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTriangle2d::elicit` — `src/primitives/bevy_types/shapes.rs:1063` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTriangle2d::elicit` — `src/primitives/bevy_types/shapes.rs:1064` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyCircularSector::elicit` — `src/primitives/bevy_types/shapes.rs:1173` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyCircularSegment::elicit` — `src/primitives/bevy_types/shapes.rs:1260` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyCuboid::elicit` — `src/primitives/bevy_types/shapes.rs:1369` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyCylinder::elicit` — `src/primitives/bevy_types/shapes.rs:1464` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyCylinder::elicit` — `src/primitives/bevy_types/shapes.rs:1465` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyCone::elicit` — `src/primitives/bevy_types/shapes.rs:1568` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyCone::elicit` — `src/primitives/bevy_types/shapes.rs:1569` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyConicalFrustum::elicit` — `src/primitives/bevy_types/shapes.rs:1679` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyConicalFrustum::elicit` — `src/primitives/bevy_types/shapes.rs:1680` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyConicalFrustum::elicit` — `src/primitives/bevy_types/shapes.rs:1681` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTorus::elicit` — `src/primitives/bevy_types/shapes.rs:1798` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTorus::elicit` — `src/primitives/bevy_types/shapes.rs:1799` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyPlane3d::elicit` — `src/primitives/bevy_types/shapes.rs:1907` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyPlane3d::elicit` — `src/primitives/bevy_types/shapes.rs:1908` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTetrahedron::elicit` — `src/primitives/bevy_types/shapes.rs:2009` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTetrahedron::elicit` — `src/primitives/bevy_types/shapes.rs:2010` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTetrahedron::elicit` — `src/primitives/bevy_types/shapes.rs:2011` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::shapes::BevyTetrahedron::elicit` — `src/primitives/bevy_types/shapes.rs:2012` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::SpriteScalingMode::elicit` — `src/primitives/bevy_types/sprite.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevyAnchor::elicit` — `src/primitives/bevy_types/sprite.rs:161` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevyAnchor::elicit` — `src/primitives/bevy_types/sprite.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevySpriteConfig::elicit` — `src/primitives/bevy_types/sprite.rs:261` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevySpriteConfig::elicit` — `src/primitives/bevy_types/sprite.rs:262` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevySpriteConfig::elicit` — `src/primitives/bevy_types/sprite.rs:263` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevySpriteConfig::elicit` — `src/primitives/bevy_types/sprite.rs:264` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevySpriteConfig::elicit` — `src/primitives/bevy_types/sprite.rs:265` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevySpriteConfig::elicit` — `src/primitives/bevy_types/sprite.rs:266` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevySpriteConfig::elicit` — `src/primitives/bevy_types/sprite.rs:267` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::sprite::BevySpriteConfig::elicit` — `src/primitives/bevy_types/sprite.rs:268` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyTextLayout::elicit` — `src/primitives/bevy_types/text.rs:193` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyTextLayout::elicit` — `src/primitives/bevy_types/text.rs:194` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyTextFont::elicit` — `src/primitives/bevy_types/text.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyTextFont::elicit` — `src/primitives/bevy_types/text.rs:308` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyFontSize::elicit` — `src/primitives/bevy_types/text.rs:498` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyFontSize::elicit` — `src/primitives/bevy_types/text.rs:506` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyFontStyle::elicit` — `src/primitives/bevy_types/text.rs:663` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyFontStyle::elicit` — `src/primitives/bevy_types/text.rs:675` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyFontWeight::elicit` — `src/primitives/bevy_types/text.rs:776` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyFontWidth::elicit` — `src/primitives/bevy_types/text.rs:858` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::text::BevyUiText::elicit` — `src/primitives/bevy_types/text.rs:940` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::time::TimerMode::elicit` — `src/primitives/bevy_types/time.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::time::BevyTimer::elicit` — `src/primitives/bevy_types/time.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::time::BevyTimer::elicit` — `src/primitives/bevy_types/time.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::time::BevyTimer::elicit` — `src/primitives/bevy_types/time.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:104` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:111` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:112` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyTransform::elicit` — `src/primitives/bevy_types/transform.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:327` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:328` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:329` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:330` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:331` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:332` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:333` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:334` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:335` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::transform::BevyGlobalTransform::elicit` — `src/primitives/bevy_types/transform.rs:336` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyOverflowClipMargin::elicit` — `src/primitives/bevy_types/ui.rs:340` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyOverflowClipMargin::elicit` — `src/primitives/bevy_types/ui.rs:341` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:575` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:592` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:596` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:601` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:606` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:611` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:617` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyUiRect::elicit` — `src/primitives/bevy_types/ui.rs:792` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyUiRect::elicit` — `src/primitives/bevy_types/ui.rs:793` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyUiRect::elicit` — `src/primitives/bevy_types/ui.rs:794` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyUiRect::elicit` — `src/primitives/bevy_types/ui.rs:795` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBorderRadius::elicit` — `src/primitives/bevy_types/ui.rs:942` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBorderRadius::elicit` — `src/primitives/bevy_types/ui.rs:943` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBorderRadius::elicit` — `src/primitives/bevy_types/ui.rs:944` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBorderRadius::elicit` — `src/primitives/bevy_types/ui.rs:945` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyOverflow::elicit` — `src/primitives/bevy_types/ui.rs:1057` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyOverflow::elicit` — `src/primitives/bevy_types/ui.rs:1058` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyMinTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1295` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyMinTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1308` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyMaxTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1578` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyMaxTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1592` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyGridTrackRepetition::elicit` — `src/primitives/bevy_types/ui.rs:1782` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyGridTrackRepetition::elicit` — `src/primitives/bevy_types/ui.rs:1792` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyGridTrack::elicit` — `src/primitives/bevy_types/ui.rs:1907` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyGridTrack::elicit` — `src/primitives/bevy_types/ui.rs:1908` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyRepeatedGridTrack::elicit` — `src/primitives/bevy_types/ui.rs:2014` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyRepeatedGridTrack::elicit` — `src/primitives/bevy_types/ui.rs:2015` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyGridPlacement::elicit` — `src/primitives/bevy_types/ui.rs:2137` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyGridPlacement::elicit` — `src/primitives/bevy_types/ui.rs:2138` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyGridPlacement::elicit` — `src/primitives/bevy_types/ui.rs:2139` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2437` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2438` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2439` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2440` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2441` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2442` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2443` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2444` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2445` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2446` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2447` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2448` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2449` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2450` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2451` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2452` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2453` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2454` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2455` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2456` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2457` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2458` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2459` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2460` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2461` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2462` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2463` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2464` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2465` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2466` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2467` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2468` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2469` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2470` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2471` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2472` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2473` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2474` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2475` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2476` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2477` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyNode::elicit` — `src/primitives/bevy_types/ui.rs:2478` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyShadowStyle::elicit` — `src/primitives/bevy_types/ui.rs:2936` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyShadowStyle::elicit` — `src/primitives/bevy_types/ui.rs:2937` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyShadowStyle::elicit` — `src/primitives/bevy_types/ui.rs:2938` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyShadowStyle::elicit` — `src/primitives/bevy_types/ui.rs:2939` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyShadowStyle::elicit` — `src/primitives/bevy_types/ui.rs:2940` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBoxShadow::elicit` — `src/primitives/bevy_types/ui.rs:3067` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyZIndex::elicit` — `src/primitives/bevy_types/ui.rs:3151` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyGlobalZIndex::elicit` — `src/primitives/bevy_types/ui.rs:3231` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyScrollPosition::elicit` — `src/primitives/bevy_types/ui.rs:3317` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyScrollPosition::elicit` — `src/primitives/bevy_types/ui.rs:3318` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyOutline::elicit` — `src/primitives/bevy_types/ui.rs:3426` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyOutline::elicit` — `src/primitives/bevy_types/ui.rs:3427` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyOutline::elicit` — `src/primitives/bevy_types/ui.rs:3428` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBackgroundColor::elicit` — `src/primitives/bevy_types/ui.rs:3531` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBorderColor::elicit` — `src/primitives/bevy_types/ui.rs:3631` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBorderColor::elicit` — `src/primitives/bevy_types/ui.rs:3632` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBorderColor::elicit` — `src/primitives/bevy_types/ui.rs:3633` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::ui::BevyBorderColor::elicit` — `src/primitives/bevy_types/ui.rs:3634` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::vec::BevyVec3A::elicit` — `src/primitives/bevy_types/vec.rs:604` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::vec::BevyVec3A::elicit` — `src/primitives/bevy_types/vec.rs:605` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::vec::BevyVec3A::elicit` — `src/primitives/bevy_types/vec.rs:606` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::window::BevyMonitorSelection::elicit` — `src/primitives/bevy_types/window.rs:217` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::window::BevyWindowMode::elicit` — `src/primitives/bevy_types/window.rs:368` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::window::BevyWindowMode::elicit` — `src/primitives/bevy_types/window.rs:385` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::window::BevyWindowMode::elicit` — `src/primitives/bevy_types/window.rs:389` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::window::BevyWindowResolution::elicit` — `src/primitives/bevy_types/window.rs:519` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::bevy_types::window::BevyWindowResolution::elicit` — `src/primitives/bevy_types/window.rs:520` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::boolean::bool::elicit` — `src/primitives/boolean.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::char::char::elicit` — `src/primitives/char.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::arg::Arg::elicit` — `src/primitives/clap_types/arg.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::arg::Arg::elicit` — `src/primitives/clap_types/arg.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::arg::Arg::elicit` — `src/primitives/clap_types/arg.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::arg::Arg::elicit` — `src/primitives/clap_types/arg.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::arg_action::ArgAction::elicit` — `src/primitives/clap_types/arg_action.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::arg_group::ArgGroup::elicit` — `src/primitives/clap_types/arg_group.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::arg_group::ArgGroup::elicit` — `src/primitives/clap_types/arg_group.rs:39` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::color_choice::ColorChoice::elicit` — `src/primitives/clap_types/color_choice.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::error_kind::ErrorKind::elicit` — `src/primitives/clap_types/error_kind.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::id::Id::elicit` — `src/primitives/clap_types/id.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::possible_value::PossibleValue::elicit` — `src/primitives/clap_types/possible_value.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::possible_value::PossibleValue::elicit` — `src/primitives/clap_types/possible_value.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::value_hint::ValueHint::elicit` — `src/primitives/clap_types/value_hint.rs:84` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::value_range::ValueRange::elicit` — `src/primitives/clap_types/value_range.rs:28` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::clap_types::value_source::ValueSource::elicit` — `src/primitives/clap_types/value_source.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::byte_record::CsvByteRecord::elicit` — `src/primitives/csv_types/byte_record.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::error_kind::CsvErrorKind::elicit` — `src/primitives/csv_types/error_kind.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::error_kind::CsvErrorKind::elicit` — `src/primitives/csv_types/error_kind.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::error_kind::CsvErrorKind::elicit` — `src/primitives/csv_types/error_kind.rs:152` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::error_kind::CsvErrorKind::elicit` — `src/primitives/csv_types/error_kind.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::error_kind::CsvErrorKind::elicit` — `src/primitives/csv_types/error_kind.rs:159` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::error_kind::CsvErrorKind::elicit` — `src/primitives/csv_types/error_kind.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::position::CsvPosition::elicit` — `src/primitives/csv_types/position.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::position::CsvPosition::elicit` — `src/primitives/csv_types/position.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::position::CsvPosition::elicit` — `src/primitives/csv_types/position.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::quote_style::CsvQuoteStyle::elicit` — `src/primitives/csv_types/quote_style.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::string_record::CsvStringRecord::elicit` — `src/primitives/csv_types/string_record.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::terminator::CsvTerminator::elicit` — `src/primitives/csv_types/terminator.rs:88` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::terminator::CsvTerminator::elicit` — `src/primitives/csv_types/terminator.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::csv_types::trim::CsvTrim::elicit` — `src/primitives/csv_types/trim.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::duration::DurationGenerationMode::elicit` — `src/primitives/duration.rs:112` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::duration::DurationGenerationMode::elicit` — `src/primitives/duration.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::duration::DurationGenerationMode::elicit` — `src/primitives/duration.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::duration::DurationGenerationMode::elicit` — `src/primitives/duration.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::duration::DurationGenerationMode::elicit` — `src/primitives/duration.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::duration::Duration::elicit` — `src/primitives/duration.rs:220` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::align::Align::elicit` — `src/primitives/egui_types/align.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::color32::EguiColor32::elicit` — `src/primitives/egui_types/color32.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::color32::EguiColor32::elicit` — `src/primitives/egui_types/color32.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::color32::EguiColor32::elicit` — `src/primitives/egui_types/color32.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::color32::EguiColor32::elicit` — `src/primitives/egui_types/color32.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::corner_radius::EguiCornerRadius::elicit` — `src/primitives/egui_types/corner_radius.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::corner_radius::EguiCornerRadius::elicit` — `src/primitives/egui_types/corner_radius.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::corner_radius::EguiCornerRadius::elicit` — `src/primitives/egui_types/corner_radius.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::corner_radius::EguiCornerRadius::elicit` — `src/primitives/egui_types/corner_radius.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::cursor_icon::CursorIcon::elicit` — `src/primitives/egui_types/cursor_icon.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::direction::Direction::elicit` — `src/primitives/egui_types/direction.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::font_family::FontFamily::elicit` — `src/primitives/egui_types/font_family.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::font_id::EguiFontId::elicit` — `src/primitives/egui_types/font_id.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::font_id::EguiFontId::elicit` — `src/primitives/egui_types/font_id.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::key::Key::elicit` — `src/primitives/egui_types/key.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::margin::EguiMargin::elicit` — `src/primitives/egui_types/margin.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::margin::EguiMargin::elicit` — `src/primitives/egui_types/margin.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::margin::EguiMargin::elicit` — `src/primitives/egui_types/margin.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::margin::EguiMargin::elicit` — `src/primitives/egui_types/margin.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::order::Order::elicit` — `src/primitives/egui_types/order.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::pointer_button::PointerButton::elicit` — `src/primitives/egui_types/pointer_button.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::pos2::EguiPos2::elicit` — `src/primitives/egui_types/pos2.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::pos2::EguiPos2::elicit` — `src/primitives/egui_types/pos2.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::rect::EguiRect::elicit` — `src/primitives/egui_types/rect.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::rect::EguiRect::elicit` — `src/primitives/egui_types/rect.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::rect::EguiRect::elicit` — `src/primitives/egui_types/rect.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::rect::EguiRect::elicit` — `src/primitives/egui_types/rect.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::shadow::EguiShadow::elicit` — `src/primitives/egui_types/shadow.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::shadow::EguiShadow::elicit` — `src/primitives/egui_types/shadow.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::shadow::EguiShadow::elicit` — `src/primitives/egui_types/shadow.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::shadow::EguiShadow::elicit` — `src/primitives/egui_types/shadow.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::shadow::EguiShadow::elicit` — `src/primitives/egui_types/shadow.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::stroke::EguiStroke::elicit` — `src/primitives/egui_types/stroke.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::stroke::EguiStroke::elicit` — `src/primitives/egui_types/stroke.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::text_style::TextStyle::elicit` — `src/primitives/egui_types/text_style.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::text_wrap_mode::TextWrapMode::elicit` — `src/primitives/egui_types/text_wrap_mode.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::texture_filter::TextureFilter::elicit` — `src/primitives/egui_types/texture_filter.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::texture_wrap_mode::TextureWrapMode::elicit` — `src/primitives/egui_types/texture_wrap_mode.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::theme::Theme::elicit` — `src/primitives/egui_types/theme.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::theme_preference::ThemePreference::elicit` — `src/primitives/egui_types/theme_preference.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::touch_phase::TouchPhase::elicit` — `src/primitives/egui_types/touch_phase.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::ui_kind::UiKind::elicit` — `src/primitives/egui_types/ui_kind.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::vec2::EguiVec2::elicit` — `src/primitives/egui_types/vec2.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::vec2::EguiVec2::elicit` — `src/primitives/egui_types/vec2.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_types::widget_type::WidgetType::elicit` — `src/primitives/egui_types/widget_type.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitRenderer::elicit` — `src/primitives/egui_winit_types/descriptor.rs:227` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitTheme::elicit` — `src/primitives/egui_winit_types/descriptor.rs:339` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:421` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:422` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:423` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:424` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:425` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:426` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:427` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:428` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:429` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:430` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitDescriptor::elicit` — `src/primitives/egui_winit_types/descriptor.rs:431` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::errors::IoErrorGenerationMode::elicit` — `src/primitives/errors.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::errors::IoErrorGenerationMode::elicit` — `src/primitives/errors.rs:174` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::errors::Error::elicit` — `src/primitives/errors.rs:267` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::errors::json_error::JsonErrorGenerationMode::elicit` — `src/primitives/errors.rs:361` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::errors::json_error::Error::elicit` — `src/primitives/errors.rs:456` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::floats::f64::elicit` — `src/primitives/floats.rs:93` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::coord::GeoCoord::elicit` — `src/primitives/geo_types/coord.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::coord::GeoCoord::elicit` — `src/primitives/geo_types/coord.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:206` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:207` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:209` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:212` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:215` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:217` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:220` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::geometry_collection::GeoGeometryCollection::elicit` — `src/primitives/geo_types/geometry_collection.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::line::GeoLine::elicit` — `src/primitives/geo_types/line.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::line::GeoLine::elicit` — `src/primitives/geo_types/line.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::line_string::GeoLineString::elicit` — `src/primitives/geo_types/line_string.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::multi_line_string::GeoMultiLineString::elicit` — `src/primitives/geo_types/multi_line_string.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::multi_point::GeoMultiPoint::elicit` — `src/primitives/geo_types/multi_point.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::multi_polygon::GeoMultiPolygon::elicit` — `src/primitives/geo_types/multi_polygon.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::point::GeoPoint::elicit` — `src/primitives/geo_types/point.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::polygon::GeoPolygon::elicit` — `src/primitives/geo_types/polygon.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::polygon::GeoPolygon::elicit` — `src/primitives/geo_types/polygon.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::rect::GeoRect::elicit` — `src/primitives/geo_types/rect.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::rect::GeoRect::elicit` — `src/primitives/geo_types/rect.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::triangle::GeoTriangle::elicit` — `src/primitives/geo_types/triangle.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::triangle::GeoTriangle::elicit` — `src/primitives/geo_types/triangle.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geo_types::triangle::GeoTriangle::elicit` — `src/primitives/geo_types/triangle.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::feature::Feature::elicit` — `src/primitives/geojson_types/feature.rs:28` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::feature::Feature::elicit` — `src/primitives/geojson_types/feature.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::feature::Feature::elicit` — `src/primitives/geojson_types/feature.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::feature::Feature::elicit` — `src/primitives/geojson_types/feature.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::feature::Feature::elicit` — `src/primitives/geojson_types/feature.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::feature_collection::FeatureCollection::elicit` — `src/primitives/geojson_types/feature_collection.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::feature_collection::FeatureCollection::elicit` — `src/primitives/geojson_types/feature_collection.rs:28` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::feature_collection::FeatureCollection::elicit` — `src/primitives/geojson_types/feature_collection.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geojson::GeoJson::elicit` — `src/primitives/geojson_types/geojson.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geojson::GeoJson::elicit` — `src/primitives/geojson_types/geojson.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geojson::GeoJson::elicit` — `src/primitives/geojson_types/geojson.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geojson::GeoJson::elicit` — `src/primitives/geojson_types/geojson.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry::Geometry::elicit` — `src/primitives/geojson_types/geometry.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry::Geometry::elicit` — `src/primitives/geojson_types/geometry.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry::Geometry::elicit` — `src/primitives/geojson_types/geometry.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:92` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:111` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:116` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:126` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::confirm` — `src/primitives/geojson_types/helpers.rs:10` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::elicit_optional_bbox` — `src/primitives/geojson_types/helpers.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::elicit_optional_bbox` — `src/primitives/geojson_types/helpers.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::elicit_optional_json_object` — `src/primitives/geojson_types/helpers.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::elicit_optional_json_object` — `src/primitives/geojson_types/helpers.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::elicit_optional_geometry` — `src/primitives/geojson_types/helpers.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::elicit_optional_geometry` — `src/primitives/geojson_types/helpers.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::elicit_optional_id` — `src/primitives/geojson_types/helpers.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::helpers::elicit_optional_id` — `src/primitives/geojson_types/helpers.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::id::GeoJsonId::elicit` — `src/primitives/geojson_types/id.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::id::GeoJsonId::elicit` — `src/primitives/geojson_types/id.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::geojson_types::id::GeoJsonId::elicit` — `src/primitives/geojson_types/id.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::color_type::ColorType::elicit` — `src/primitives/georaster_types/color_type.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::color_type::ColorType::elicit` — `src/primitives/georaster_types/color_type.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::coordinate::Coordinate::elicit` — `src/primitives/georaster_types/coordinate.rs:23` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::coordinate::Coordinate::elicit` — `src/primitives/georaster_types/coordinate.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::image_info::ImageInfo::elicit` — `src/primitives/georaster_types/image_info.rs:23` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::image_info::ImageInfo::elicit` — `src/primitives/georaster_types/image_info.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::image_info::ImageInfo::elicit` — `src/primitives/georaster_types/image_info.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::image_info::ImageInfo::elicit` — `src/primitives/georaster_types/image_info.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::image_info::ImageInfo::elicit` — `src/primitives/georaster_types/image_info.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::photometric_interpretation::PhotometricInterpretation::elicit` — `src/primitives/georaster_types/photometric_interpretation.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::planar_configuration::PlanarConfiguration::elicit` — `src/primitives/georaster_types/planar_configuration.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:124` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:126` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:127` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:130` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:135` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:142` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:146` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:147` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:148` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:152` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:154` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::body::Body::elicit` — `src/primitives/http/body.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::bytes::Bytes::elicit` — `src/primitives/http/bytes.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::error::Error::elicit` — `src/primitives/http/error.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::error::Error::elicit` — `src/primitives/http/error.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::header_map::HeaderMap::elicit` — `src/primitives/http/header_map.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::header_name::HeaderName::elicit` — `src/primitives/http/header_name.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::header_value::HeaderValue::elicit` — `src/primitives/http/header_value.rs:26` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::http_error::Error::elicit` — `src/primitives/http/http_error.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::http_error::Error::elicit` — `src/primitives/http/http_error.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::http_error::Error::elicit` — `src/primitives/http/http_error.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::http_error::Error::elicit` — `src/primitives/http/http_error.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::http_error::Error::elicit` — `src/primitives/http/http_error.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::http_error::Error::elicit` — `src/primitives/http/http_error.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::http_error::elicit_error_variant` — `src/primitives/http/http_error.rs:279` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::method::Method::elicit` — `src/primitives/http/method.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::proxy::ReqwestProxy::elicit` — `src/primitives/http/proxy.rs:226` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::redirect::ReqwestRedirectPolicy::elicit` — `src/primitives/http/redirect.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::request::Request::elicit` — `src/primitives/http/request.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::request::Request::elicit` — `src/primitives/http/request.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::request::Request::elicit` — `src/primitives/http/request.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::request::Request::elicit` — `src/primitives/http/request.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::request::Request::elicit` — `src/primitives/http/request.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::request::Request::elicit` — `src/primitives/http/request.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::request_builder::RequestBuilder::elicit` — `src/primitives/http/request_builder.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::request_builder::RequestBuilder::elicit` — `src/primitives/http/request_builder.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::response::capture_reqwest_response` — `src/primitives/http/response.rs:39` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::response::Response::elicit` — `src/primitives/http/response.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::response::Response::elicit` — `src/primitives/http/response.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::response::Response::elicit` — `src/primitives/http/response.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::retry::ReqwestRetryBuilder::elicit` — `src/primitives/http/retry.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::status_code::StatusCode::elicit` — `src/primitives/http/status_code.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::status_code::StatusCodeValid::elicit` — `src/primitives/http/status_code.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::tls::ReqwestCertificate::elicit` — `src/primitives/http/tls.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::tls::ReqwestIdentity::elicit` — `src/primitives/http/tls.rs:301` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::tls::ReqwestTlsInfo::elicit` — `src/primitives/http/tls.rs:488` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::tls::ReqwestCertificateRevocationList::elicit` — `src/primitives/http/tls.rs:645` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::tls_version::Version::elicit` — `src/primitives/http/tls_version.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::http::version::Version::elicit` — `src/primitives/http/version.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::integers::i64::elicit` — `src/primitives/integers.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosClientMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:308` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosAxumMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:395` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosDisplayMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:482` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosCustomRouteDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:551` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosCustomRouteDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:552` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosCustomRouteDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:553` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosResponseHeaderDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:627` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosResponseHeaderDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:628` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosAxumDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:692` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosAxumDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:693` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosAxumDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:694` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::axum_ssr::LeptosAxumDescriptor::elicit` — `src/primitives/leptos_types/axum_ssr.rs:695` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosPropDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:164` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosPropDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosPropDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:166` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosPropDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:167` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosPropDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:168` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosComponentDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:256` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosComponentDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:257` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosComponentDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:258` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosComponentDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:259` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosComponentDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:260` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosViewNode::elicit` — `src/primitives/leptos_types/descriptors.rs:350` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosViewNode::elicit` — `src/primitives/leptos_types/descriptors.rs:351` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosViewNode::elicit` — `src/primitives/leptos_types/descriptors.rs:352` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosRouteDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:434` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosRouteDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:435` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosAppDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:512` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosAppDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:513` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosAppDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:514` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::descriptors::LeptosAppDescriptor::elicit` — `src/primitives/leptos_types/descriptors.rs:515` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::enums::LeptosMode::elicit` — `src/primitives/leptos_types/enums.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::leptos_types::enums::LeptosHtmlTag::elicit` — `src/primitives/leptos_types/enums.rs:282` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::network::IpAddr::elicit` — `src/primitives/network.rs:28` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::network::Ipv4Addr::elicit` — `src/primitives/network.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::network::Ipv6Addr::elicit` — `src/primitives/network.rs:116` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::network::SocketAddr::elicit` — `src/primitives/network.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::network::SocketAddrV4::elicit` — `src/primitives/network.rs:204` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::network::SocketAddrV6::elicit` — `src/primitives/network.rs:248` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::palette_types::srgb::PaletteSrgb::elicit` — `src/primitives/palette_types/srgb.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::palette_types::srgb::PaletteSrgb::elicit` — `src/primitives/palette_types/srgb.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::palette_types::srgb::PaletteSrgb::elicit` — `src/primitives/palette_types/srgb.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::pathbuf::PathBuf::elicit` — `src/primitives/pathbuf.rs:23` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::descriptors::PolarsPipelineStep::elicit` — `src/primitives/polars_types/descriptors.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::descriptors::PolarsPipelineStep::elicit` — `src/primitives/polars_types/descriptors.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::descriptors::PolarsPipelineDescriptor::elicit` — `src/primitives/polars_types/descriptors.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::descriptors::PolarsPipelineDescriptor::elicit` — `src/primitives/polars_types/descriptors.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::descriptors::PolarsPipelineDescriptor::elicit` — `src/primitives/polars_types/descriptors.rs:130` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsJoinType::elicit` — `src/primitives/polars_types/enums.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsDType::elicit` — `src/primitives/polars_types/enums.rs:313` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:469` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:479` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:480` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:484` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:488` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:492` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:496` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:500` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:504` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:505` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:509` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:510` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:511` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:512` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:521` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:522` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:526` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:530` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:534` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:538` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:542` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::proj_types::area::ProjArea::elicit` — `src/primitives/proj_types/area.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::proj_types::area::ProjArea::elicit` — `src/primitives/proj_types/area.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::proj_types::area::ProjArea::elicit` — `src/primitives/proj_types/area.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::proj_types::area::ProjArea::elicit` — `src/primitives/proj_types/area.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::alignment::Alignment::elicit` — `src/primitives/ratatui_types/alignment.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::border_type::BorderType::elicit` — `src/primitives/ratatui_types/border_type.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:103` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::direction::Direction::elicit` — `src/primitives/ratatui_types/direction.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::margin::RatatuiMargin::elicit` — `src/primitives/ratatui_types/margin.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::margin::RatatuiMargin::elicit` — `src/primitives/ratatui_types/margin.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::padding::RatatuiPadding::elicit` — `src/primitives/ratatui_types/padding.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::padding::RatatuiPadding::elicit` — `src/primitives/ratatui_types/padding.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::padding::RatatuiPadding::elicit` — `src/primitives/ratatui_types/padding.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::padding::RatatuiPadding::elicit` — `src/primitives/ratatui_types/padding.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::style::RatatuiStyle::elicit` — `src/primitives/ratatui_types/style.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::style::RatatuiStyle::elicit` — `src/primitives/ratatui_types/style.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::style::RatatuiStyle::elicit` — `src/primitives/ratatui_types/style.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::style::RatatuiStyle::elicit` — `src/primitives/ratatui_types/style.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::style::RatatuiStyle::elicit` — `src/primitives/ratatui_types/style.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::trenchcoats::Borders::elicit` — `src/primitives/ratatui_types/trenchcoats.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::ratatui_types::trenchcoats::ScrollbarOrientation::elicit` — `src/primitives/ratatui_types/trenchcoats.rs:301` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::cache_stats::CacheStats::elicit` — `src/primitives/redb_types/cache_stats.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::cache_stats::CacheStats::elicit` — `src/primitives/redb_types/cache_stats.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::cache_stats::CacheStats::elicit` — `src/primitives/redb_types/cache_stats.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::cache_stats::CacheStats::elicit` — `src/primitives/redb_types/cache_stats.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::cache_stats::CacheStats::elicit` — `src/primitives/redb_types/cache_stats.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::cache_stats::CacheStats::elicit` — `src/primitives/redb_types/cache_stats.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::database_stats::DatabaseStats::elicit` — `src/primitives/redb_types/database_stats.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::database_stats::DatabaseStats::elicit` — `src/primitives/redb_types/database_stats.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::database_stats::DatabaseStats::elicit` — `src/primitives/redb_types/database_stats.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::database_stats::DatabaseStats::elicit` — `src/primitives/redb_types/database_stats.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::database_stats::DatabaseStats::elicit` — `src/primitives/redb_types/database_stats.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::database_stats::DatabaseStats::elicit` — `src/primitives/redb_types/database_stats.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::database_stats::DatabaseStats::elicit` — `src/primitives/redb_types/database_stats.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::database_stats::DatabaseStats::elicit` — `src/primitives/redb_types/database_stats.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::durability::Durability::elicit` — `src/primitives/redb_types/durability.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::table_stats::TableStats::elicit` — `src/primitives/redb_types/table_stats.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::table_stats::TableStats::elicit` — `src/primitives/redb_types/table_stats.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::table_stats::TableStats::elicit` — `src/primitives/redb_types/table_stats.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::table_stats::TableStats::elicit` — `src/primitives/redb_types/table_stats.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::table_stats::TableStats::elicit` — `src/primitives/redb_types/table_stats.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::table_stats::TableStats::elicit` — `src/primitives/redb_types/table_stats.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::redb_types::type_name::TypeName::elicit` — `src/primitives/redb_types/type_name.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::rstar_types::aabb::RstarAabb::elicit` — `src/primitives/rstar_types/aabb.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::rstar_types::aabb::RstarAabb::elicit` — `src/primitives/rstar_types/aabb.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::rstar_types::line::RstarLine::elicit` — `src/primitives/rstar_types/line.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::rstar_types::line::RstarLine::elicit` — `src/primitives/rstar_types/line.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::rstar_types::point2::elicit_point2` — `src/primitives/rstar_types/point2.rs:9` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::rstar_types::point2::elicit_point2` — `src/primitives/rstar_types/point2.rs:10` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::rstar_types::rectangle::RstarRectangle::elicit` — `src/primitives/rstar_types/rectangle.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::rstar_types::rectangle::RstarRectangle::elicit` — `src/primitives/rstar_types/rectangle.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::any_query_result::AnyQueryResult::elicit` — `src/primitives/sqlx_types/any_query_result.rs:27` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::any_query_result::AnyQueryResult::elicit` — `src/primitives/sqlx_types/any_query_result.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::any_type_info::AnyTypeInfo::elicit` — `src/primitives/sqlx_types/any_type_info.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::column_descriptor::ColumnDescriptor::elicit` — `src/primitives/sqlx_types/column_descriptor.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::column_descriptor::ColumnDescriptor::elicit` — `src/primitives/sqlx_types/column_descriptor.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::column_descriptor::ColumnDescriptor::elicit` — `src/primitives/sqlx_types/column_descriptor.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::column_value::ColumnValue::elicit` — `src/primitives/sqlx_types/column_value.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::driver_kind::DriverKind::elicit` — `src/primitives/sqlx_types/driver_kind.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::error_kind::ErrorKind::elicit` — `src/primitives/sqlx_types/error_kind.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::row_data::ColumnEntry::elicit` — `src/primitives/sqlx_types/row_data.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::row_data::ColumnEntry::elicit` — `src/primitives/sqlx_types/row_data.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::row_data::RowData::elicit` — `src/primitives/sqlx_types/row_data.rs:163` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::row_data::RowData::elicit` — `src/primitives/sqlx_types/row_data.rs:176` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::sql_type_kind::SqlTypeKind::elicit` — `src/primitives/sqlx_types/sql_type_kind.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::sqlx_types::type_info_kind::AnyTypeInfoKind::elicit` — `src/primitives/sqlx_types/type_info_kind.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::string::StringStyle::elicit` — `src/primitives/string.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::string::String::elicit` — `src/primitives/string.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::systemtime::SystemTimeGenerationMode::elicit` — `src/primitives/systemtime.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::systemtime::SystemTimeGenerationMode::elicit` — `src/primitives/systemtime.rs:135` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::systemtime::SystemTimeGenerationMode::elicit` — `src/primitives/systemtime.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::systemtime::SystemTime::elicit` — `src/primitives/systemtime.rs:235` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::date::TomlDate::elicit` — `src/primitives/toml_types/date.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::date::TomlDate::elicit` — `src/primitives/toml_types/date.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::date::TomlDate::elicit` — `src/primitives/toml_types/date.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:237` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:238` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:239` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:245` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:246` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:252` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:258` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::de_error::TomlDeError::elicit` — `src/primitives/toml_types/de_error.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::offset::TomlOffset::elicit` — `src/primitives/toml_types/offset.rs:104` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::offset::TomlOffset::elicit` — `src/primitives/toml_types/offset.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::offset::TomlOffset::elicit` — `src/primitives/toml_types/offset.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::ser_error::TomlSerError::elicit` — `src/primitives/toml_types/ser_error.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::time::TomlTime::elicit` — `src/primitives/toml_types/time.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::time::TomlTime::elicit` — `src/primitives/toml_types/time.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::time::TomlTime::elicit` — `src/primitives/toml_types/time.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::time::TomlTime::elicit` — `src/primitives/toml_types/time.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:206` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:207` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:209` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:211` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:214` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_vec` — `src/primitives/toml_types/value.rs:240` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_vec` — `src/primitives/toml_types/value.rs:243` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_table` — `src/primitives/toml_types/value.rs:257` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_table` — `src/primitives/toml_types/value.rs:260` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::toml_types::value::elicit_toml_value_table` — `src/primitives/toml_types/value.rs:261` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::backoff::TowerExponentialBackoffMaker::elicit` — `src/primitives/tower_types/backoff.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::backoff::TowerExponentialBackoffMaker::elicit` — `src/primitives/tower_types/backoff.rs:47` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::backoff::TowerExponentialBackoffMaker::elicit` — `src/primitives/tower_types/backoff.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::backoff::TowerTpsBudget::elicit` — `src/primitives/tower_types/backoff.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::backoff::TowerTpsBudget::elicit` — `src/primitives/tower_types/backoff.rs:163` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::backoff::TowerTpsBudget::elicit` — `src/primitives/tower_types/backoff.rs:164` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::builder_types::TowerLayerKind::elicit` — `src/primitives/tower_types/builder_types.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::builder_types::TowerServiceBuilder::elicit` — `src/primitives/tower_types/builder_types.rs:230` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::builder_types::TowerServiceBuilder::elicit` — `src/primitives/tower_types/builder_types.rs:231` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::errors::TowerServiceError::elicit` — `src/primitives/tower_types/errors.rs:137` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_handles::TowerHttpServiceHandle::elicit` — `src/primitives/tower_types/http_handles.rs:37` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerNormalizePathLayer::elicit` — `src/primitives/tower_types/http_layers.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerPropagateHeaderLayer::elicit` — `src/primitives/tower_types/http_layers.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerSetStatusLayer::elicit` — `src/primitives/tower_types/http_layers.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerSetSensitiveRequestHeadersLayer::elicit` — `src/primitives/tower_types/http_layers.rs:281` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerSetSensitiveResponseHeadersLayer::elicit` — `src/primitives/tower_types/http_layers.rs:362` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCompressionLayer::elicit` — `src/primitives/tower_types/http_layers.rs:522` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCompressionLayer::elicit` — `src/primitives/tower_types/http_layers.rs:523` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCompressionLayer::elicit` — `src/primitives/tower_types/http_layers.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCompressionLayer::elicit` — `src/primitives/tower_types/http_layers.rs:525` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerDecompressionLayer::elicit` — `src/primitives/tower_types/http_layers.rs:648` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerDecompressionLayer::elicit` — `src/primitives/tower_types/http_layers.rs:649` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerDecompressionLayer::elicit` — `src/primitives/tower_types/http_layers.rs:650` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerDecompressionLayer::elicit` — `src/primitives/tower_types/http_layers.rs:651` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerHttpTimeoutLayer::elicit` — `src/primitives/tower_types/http_layers.rs:771` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCorsLayer::elicit` — `src/primitives/tower_types/http_layers.rs:932` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCorsLayer::elicit` — `src/primitives/tower_types/http_layers.rs:933` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCorsLayer::elicit` — `src/primitives/tower_types/http_layers.rs:934` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCorsLayer::elicit` — `src/primitives/tower_types/http_layers.rs:935` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerCorsLayer::elicit` — `src/primitives/tower_types/http_layers.rs:936` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerValidateRequestHeaderLayer::elicit` — `src/primitives/tower_types/http_layers.rs:1082` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerValidateRequestHeaderLayer::elicit` — `src/primitives/tower_types/http_layers.rs:1083` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerSetRequestHeaderLayer::elicit` — `src/primitives/tower_types/http_layers.rs:1187` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerSetRequestHeaderLayer::elicit` — `src/primitives/tower_types/http_layers.rs:1188` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerSetResponseHeaderLayer::elicit` — `src/primitives/tower_types/http_layers.rs:1286` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::http_layers::TowerSetResponseHeaderLayer::elicit` — `src/primitives/tower_types/http_layers.rs:1287` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::layers::TowerTimeoutLayer::elicit` — `src/primitives/tower_types/layers.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::layers::TowerConcurrencyLimitLayer::elicit` — `src/primitives/tower_types/layers.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::layers::TowerRateLimitLayer::elicit` — `src/primitives/tower_types/layers.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::layers::TowerRateLimitLayer::elicit` — `src/primitives/tower_types/layers.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::layers::TowerBufferLayer::elicit` — `src/primitives/tower_types/layers.rs:316` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::layers::TowerFilterLayer::elicit` — `src/primitives/tower_types/layers.rs:546` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::layers::TowerRetryLayer::elicit` — `src/primitives/tower_types/layers.rs:631` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::load_types::TowerPeakEwma::elicit` — `src/primitives/tower_types/load_types.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::load_types::TowerPeakEwma::elicit` — `src/primitives/tower_types/load_types.rs:47` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::load_types::TowerPeakEwma::elicit` — `src/primitives/tower_types/load_types.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::load_types::TowerPendingRequests::elicit` — `src/primitives/tower_types/load_types.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::load_types::TowerSteer::elicit` — `src/primitives/tower_types/load_types.rs:229` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::load_types::TowerSteer::elicit` — `src/primitives/tower_types/load_types.rs:230` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::load_types::TowerBalance::elicit` — `src/primitives/tower_types/load_types.rs:326` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::load_types::TowerBalance::elicit` — `src/primitives/tower_types/load_types.rs:327` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::rate::TowerRate::elicit` — `src/primitives/tower_types/rate.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::rate::TowerRate::elicit` — `src/primitives/tower_types/rate.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::util_layers::TowerBoxServiceConfig::elicit` — `src/primitives/tower_types/util_layers.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::util_layers::TowerBoxServiceConfig::elicit` — `src/primitives/tower_types/util_layers.rs:196` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::util_layers::TowerBoxServiceConfig::elicit` — `src/primitives/tower_types/util_layers.rs:197` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::util_layers::TowerBoxCloneServiceConfig::elicit` — `src/primitives/tower_types/util_layers.rs:300` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::util_layers::TowerBoxCloneServiceConfig::elicit` — `src/primitives/tower_types/util_layers.rs:301` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::tower_types::util_layers::TowerBoxCloneServiceConfig::elicit` — `src/primitives/tower_types/util_layers.rs:302` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::descriptors::UomStep::elicit` — `src/primitives/uom_types/descriptors.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::descriptors::UomStep::elicit` — `src/primitives/uom_types/descriptors.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::descriptors::UomStep::elicit` — `src/primitives/uom_types/descriptors.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::descriptors::UomFormula::elicit` — `src/primitives/uom_types/descriptors.rs:161` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::descriptors::UomFormula::elicit` — `src/primitives/uom_types/descriptors.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::descriptors::UomFormula::elicit` — `src/primitives/uom_types/descriptors.rs:163` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::descriptors::UomFormula::elicit` — `src/primitives/uom_types/descriptors.rs:164` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::descriptors::UomFormula::elicit` — `src/primitives/uom_types/descriptors.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::enums::UomQuantityKind::elicit` — `src/primitives/uom_types/enums.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uom_types::enums::UomUnitSystem::elicit` — `src/primitives/uom_types/enums.rs:284` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::url::Url::elicit` — `src/primitives/url.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::url::SyntaxViolation::elicit` — `src/primitives/url.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uuid::UuidGenerationMode::elicit` — `src/primitives/uuid.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::uuid::Uuid::elicit` — `src/primitives/uuid.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuExtent3d::elicit` — `src/primitives/wgpu_types/structs.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuExtent3d::elicit` — `src/primitives/wgpu_types/structs.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuExtent3d::elicit` — `src/primitives/wgpu_types/structs.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuColor::elicit` — `src/primitives/wgpu_types/structs.rs:228` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuColor::elicit` — `src/primitives/wgpu_types/structs.rs:229` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuColor::elicit` — `src/primitives/wgpu_types/structs.rs:230` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuColor::elicit` — `src/primitives/wgpu_types/structs.rs:231` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuOrigin3d::elicit` — `src/primitives/wgpu_types/structs.rs:374` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuOrigin3d::elicit` — `src/primitives/wgpu_types/structs.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wgpu_types::structs::WgpuOrigin3d::elicit` — `src/primitives/wgpu_types/structs.rs:376` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::cursor_icon::CursorIcon::elicit` — `src/primitives/winit_types/cursor_icon.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitPhysicalSize::elicit` — `src/primitives/winit_types/dpi.rs:135` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitPhysicalSize::elicit` — `src/primitives/winit_types/dpi.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitLogicalSize::elicit` — `src/primitives/winit_types/dpi.rs:226` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitLogicalSize::elicit` — `src/primitives/winit_types/dpi.rs:227` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitLogicalPosition::elicit` — `src/primitives/winit_types/dpi.rs:317` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitLogicalPosition::elicit` — `src/primitives/winit_types/dpi.rs:318` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:408` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:409` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:410` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:411` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:412` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:413` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:414` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:415` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:416` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:417` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:418` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:419` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:420` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::dpi::WinitWindowAttributes::elicit` — `src/primitives/winit_types/dpi.rs:421` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::element_state::ElementState::elicit` — `src/primitives/winit_types/element_state.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::key_code::KeyCode::elicit` — `src/primitives/winit_types/key_code.rs:260` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::mouse_button::MouseButton::elicit` — `src/primitives/winit_types/mouse_button.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::theme::Theme::elicit` — `src/primitives/winit_types/theme.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::touch_phase::TouchPhase::elicit` — `src/primitives/winit_types/touch_phase.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::winit_types::window_level::WindowLevel::elicit` — `src/primitives/winit_types/window_level.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkb_types::dimension::WkbDimension::elicit` — `src/primitives/wkb_types/dimension.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkb_types::endianness::WkbEndianness::elicit` — `src/primitives/wkb_types/endianness.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkb_types::geometry_type::WkbGeometryType::elicit` — `src/primitives/wkb_types/geometry_type.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkb_types::wkb_bytes::WkbBytes::elicit` — `src/primitives/wkb_types/wkb_bytes.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkb_types::write_options::WkbWriteOptions::elicit` — `src/primitives/wkb_types/write_options.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::coord::WktCoord::elicit` — `src/primitives/wkt_types/coord.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::coord::WktCoord::elicit` — `src/primitives/wkt_types/coord.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::geometry_collection::WktGeometryCollection::elicit` — `src/primitives/wkt_types/geometry_collection.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::linestring::WktLineString::elicit` — `src/primitives/wkt_types/linestring.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::multilinestring::WktMultiLineString::elicit` — `src/primitives/wkt_types/multilinestring.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::multipoint::WktMultiPoint::elicit` — `src/primitives/wkt_types/multipoint.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::multipolygon::WktMultiPolygon::elicit` — `src/primitives/wkt_types/multipolygon.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::point::WktPoint::elicit` — `src/primitives/wkt_types/point.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::polygon::WktPolygon::elicit` — `src/primitives/wkt_types/polygon.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::polygon::WktPolygon::elicit` — `src/primitives/wkt_types/polygon.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:153` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:163` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:164` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:167` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:170` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:173` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `primitives::wkt_types::wkt_string::WktString::elicit` — `src/primitives/wkt_types/wkt_string.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `rand_rng::StdRng::elicit` — `src/rand_rng.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `rand_rng::ChaCha8Rng::elicit` — `src/rand_rng.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `server::ElicitServer::send_prompt` — `src/server.rs:75` — `ERROR-SITE-MAP-ERR` — source `…`
- [ ] `server::ElicitServer::send_prompt` — `src/server.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `….map_err(…)`
- [ ] `tool::then` — `src/tool.rs:402` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `tool::then` — `src/tool.rs:404` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `tool::both_tools` — `src/tool.rs:464` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `tool::both_tools` — `src/tool.rs:465` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `traits` — `src/traits.rs:241` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::JsonType::elicit` — `src/value_impl.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_with_depth` — `src/value_impl.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_with_depth` — `src/value_impl.rs:161` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_with_depth` — `src/value_impl.rs:166` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_number` — `src/value_impl.rs:192` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_array` — `src/value_impl.rs:233` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_array` — `src/value_impl.rs:249` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_object` — `src/value_impl.rs:278` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_object` — `src/value_impl.rs:296` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `value_impl::elicit_object` — `src/value_impl.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::kani` — `src/verification/kani.rs:114` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::VerifierBackend::verify` — `src/verification/mod.rs:630` — `ERROR-SITE-RETURN-ERR` — source `….to_string(…)`
- [ ] `verification::VerifierBackend::verify` — `src/verification/mod.rs:635` — `ERROR-SITE-RETURN-ERR` — source `….to_string(…)`
- [ ] `verification::VerifierBackend::verify` — `src/verification/mod.rs:643` — `ERROR-SITE-RETURN-ERR` — source `….to_string(…)`
- [ ] `verification::VerifierBackend::verify` — `src/verification/mod.rs:648` — `ERROR-SITE-RETURN-ERR` — source `….to_string(…)`
- [ ] `verification::ContractedElicitation::elicit` — `src/verification/mod.rs:716` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::bools::BoolTrue::elicit` — `src/verification/types/bools.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::bools::BoolFalse::elicit` — `src/verification/types/bools.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::bools::BoolDefault::elicit` — `src/verification/types/bools.rs:294` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::chars::CharAlphabetic::elicit` — `src/verification/types/chars.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::chars::CharNumeric::elicit` — `src/verification/types/chars.rs:184` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::chars::CharAlphanumeric::elicit` — `src/verification/types/chars.rs:285` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::VecNonEmpty::elicit` — `src/verification/types/collections.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::VecAllSatisfy::elicit` — `src/verification/types/collections.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::OptionSome::elicit` — `src/verification/types/collections.rs:191` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::ResultOk::elicit` — `src/verification/types/collections.rs:264` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::BoxSatisfies::elicit` — `src/verification/types/collections.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::ArcSatisfies::elicit` — `src/verification/types/collections.rs:374` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::RcSatisfies::elicit` — `src/verification/types/collections.rs:429` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::HashMapNonEmpty::elicit` — `src/verification/types/collections.rs:650` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::BTreeMapNonEmpty::elicit` — `src/verification/types/collections.rs:783` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::HashSetNonEmpty::elicit` — `src/verification/types/collections.rs:913` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::BTreeSetNonEmpty::elicit` — `src/verification/types/collections.rs:1038` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::VecDequeNonEmpty::elicit` — `src/verification/types/collections.rs:1167` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::LinkedListNonEmpty::elicit` — `src/verification/types/collections.rs:1292` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::collections::ArrayAllSatisfy::elicit` — `src/verification/types/collections.rs:1369` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::DateTimeUtcAfter::elicit` — `src/verification/types/datetimes.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::DateTimeUtcBefore::elicit` — `src/verification/types/datetimes.rs:251` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::NaiveDateTimeAfter::elicit` — `src/verification/types/datetimes.rs:380` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::TimestampAfter::elicit` — `src/verification/types/datetimes.rs:578` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::TimestampBefore::elicit` — `src/verification/types/datetimes.rs:706` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::OffsetDateTimeWrap::elicit` — `src/verification/types/datetimes.rs:834` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::PrimitiveDateTimeWrap::elicit` — `src/verification/types/datetimes.rs:918` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::TimeWrap::elicit` — `src/verification/types/datetimes.rs:996` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::DateWrap::elicit` — `src/verification/types/datetimes.rs:1072` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::DurationWrap::elicit` — `src/verification/types/datetimes.rs:1151` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::MonthWrap::elicit` — `src/verification/types/datetimes.rs:1234` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::WeekdayWrap::elicit` — `src/verification/types/datetimes.rs:1339` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::UtcDateTimeWrap::elicit` — `src/verification/types/datetimes.rs:1436` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::ConversionRangeWrap::elicit` — `src/verification/types/datetimes.rs:1536` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::ComponentRangeWrap::elicit` — `src/verification/types/datetimes.rs:1642` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::UtcOffsetWrap::elicit` — `src/verification/types/datetimes.rs:1742` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::OffsetDateTimeAfter::elicit` — `src/verification/types/datetimes.rs:1886` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::datetimes::OffsetDateTimeBefore::elicit` — `src/verification/types/datetimes.rs:2025` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::durations::DurationPositive::elicit` — `src/verification/types/durations.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::floats::F32Positive::elicit` — `src/verification/types/floats.rs:237` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::floats::F32NonNegative::elicit` — `src/verification/types/floats.rs:336` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::floats::F32Finite::elicit` — `src/verification/types/floats.rs:429` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::floats::F64Positive::elicit` — `src/verification/types/floats.rs:528` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::floats::F64NonNegative::elicit` — `src/verification/types/floats.rs:627` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::floats::F64Finite::elicit` — `src/verification/types/floats.rs:705` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::I8Positive::elicit` — `src/verification/types/integers.rs:299` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::I8NonNegative::elicit` — `src/verification/types/integers.rs:423` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::I8NonZero::elicit` — `src/verification/types/integers.rs:513` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::I8Range::elicit` — `src/verification/types/integers.rs:636` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::I16Positive::elicit` — `src/verification/types/integers.rs:797` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::I16NonNegative::elicit` — `src/verification/types/integers.rs:881` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::I16NonZero::elicit` — `src/verification/types/integers.rs:963` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::I16Range::elicit` — `src/verification/types/integers.rs:1084` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::U8NonZero::elicit` — `src/verification/types/integers.rs:1276` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::U8Range::elicit` — `src/verification/types/integers.rs:1397` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::U16NonZero::elicit` — `src/verification/types/integers.rs:1481` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::U16Range::elicit` — `src/verification/types/integers.rs:1602` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::U8Positive::elicit` — `src/verification/types/integers.rs:1810` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::integers::U16Positive::elicit` — `src/verification/types/integers.rs:1870` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::networks::IpPrivate::elicit` — `src/verification/types/networks.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::networks::IpPublic::elicit` — `src/verification/types/networks.rs:136` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::networks::IpV4::elicit` — `src/verification/types/networks.rs:205` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::networks::IpV6::elicit` — `src/verification/types/networks.rs:274` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::networks::Ipv4Loopback::elicit` — `src/verification/types/networks.rs:344` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::networks::Ipv6Loopback::elicit` — `src/verification/types/networks.rs:414` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::pathbufs::PathBufExists::elicit` — `src/verification/types/pathbufs.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::pathbufs::PathBufReadable::elicit` — `src/verification/types/pathbufs.rs:135` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::pathbufs::PathBufIsDir::elicit` — `src/verification/types/pathbufs.rs:216` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::pathbufs::PathBufIsFile::elicit` — `src/verification/types/pathbufs.rs:295` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::pathbytes::PathBytes::from_slice` — `src/verification/types/pathbytes.rs:56` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::regexbytes::BalancedDelimiters::from_slice` — `src/verification/types/regexbytes.rs:39` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::regexbytes::ValidEscapes::from_slice` — `src/verification/types/regexbytes.rs:151` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::regexbytes::ValidQuantifiers::from_slice` — `src/verification/types/regexbytes.rs:240` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::regexbytes::ValidCharClass::from_slice` — `src/verification/types/regexbytes.rs:373` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::regexes::RegexValid::elicit` — `src/verification/types/regexes.rs:587` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::regexes::RegexSetValid::elicit` — `src/verification/types/regexes.rs:635` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::regexes::RegexCaseInsensitive::elicit` — `src/verification/types/regexes.rs:683` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::regexes::RegexMultiline::elicit` — `src/verification/types/regexes.rs:731` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::regexes::RegexSetNonEmpty::elicit` — `src/verification/types/regexes.rs:779` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::strings::StringNonEmpty::new` — `src/verification/types/strings.rs:52` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::strings::StringNonEmpty::elicit` — `src/verification/types/strings.rs:135` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::strings::StringDefault::elicit` — `src/verification/types/strings.rs:291` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple2::elicit` — `src/verification/types/tuples.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple2::elicit` — `src/verification/types/tuples.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple3::elicit` — `src/verification/types/tuples.rs:115` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple3::elicit` — `src/verification/types/tuples.rs:116` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple3::elicit` — `src/verification/types/tuples.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple4::elicit` — `src/verification/types/tuples.rs:175` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple4::elicit` — `src/verification/types/tuples.rs:176` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple4::elicit` — `src/verification/types/tuples.rs:177` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::tuples::Tuple4::elicit` — `src/verification/types/tuples.rs:178` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::urlbytes::SchemeBytes::from_slice` — `src/verification/types/urlbytes.rs:35` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::urlbytes::AuthorityBytes::from_slice` — `src/verification/types/urlbytes.rs:102` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::urlbytes::UrlBytes::from_slice` — `src/verification/types/urlbytes.rs:171` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::urls::UrlValid::elicit` — `src/verification/types/urls.rs:517` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::urls::UrlHttps::elicit` — `src/verification/types/urls.rs:554` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::urls::UrlHttp::elicit` — `src/verification/types/urls.rs:582` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::urls::UrlWithHost::elicit` — `src/verification/types/urls.rs:610` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::urls::UrlCanBeBase::elicit` — `src/verification/types/urls.rs:638` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::utf8::Utf8Bytes::new` — `src/verification/types/utf8.rs:51` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::uuid_bytes::UuidV4Bytes::new` — `src/verification/types/uuid_bytes.rs:142` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::uuid_bytes::UuidV7Bytes::new` — `src/verification/types/uuid_bytes.rs:192` — `ERROR-SITE-RETURN-ERR` — source `…`
- [ ] `verification::types::uuids::UuidV4::elicit` — `src/verification/types/uuids.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::uuids::UuidNonNil::elicit` — `src/verification/types/uuids.rs:170` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::values::ValueObject::elicit` — `src/verification/types/values.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::values::ValueArray::elicit` — `src/verification/types/values.rs:250` — `ERROR-SITE-QUESTION-MARK` — source `…`
- [ ] `verification::types::values::ValueNonNull::elicit` — `src/verification/types/values.rs:392` — `ERROR-SITE-QUESTION-MARK` — source `…`

#### `unknown-return`

- [ ] `cli::generate::verus_gen::generate_verus_file` — `src/cli/generate/verus_gen.rs:172` — `ERROR-SITE-RETURN-ERR` — source `format!(…)`
- [ ] `collections::choice_set::ChoiceSet::elicit` — `src/collections/choice_set.rs:103` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `datetime_chrono::IsoWeek::elicit` — `src/datetime_chrono.rs:2488` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `datetime_chrono::ParseErrorWrap::deserialize` — `src/datetime_chrono.rs:3928` — `ERROR-SITE-RETURN-ERR` — source `D::Error::unknown_variant(…)`
- [ ] `plugin_registry::Toolchain::call_tool` — `src/plugin_registry.rs:250` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `primitives::http::error::Error::elicit` — `src/primitives/http/error.rs:45` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `primitives::http::header_map::parse_header_map` — `src/primitives/http/header_map.rs:119` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::build_raw` — `src/primitives/http/proxy.rs:482` — `ERROR-SITE-RETURN-ERR` — source `crate::ElicitError::new(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:89` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:187` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `type_graph::builder::TypeGraph::from_roots` — `src/type_graph/builder.rs:105` — `ERROR-SITE-RETURN-ERR` — source `TypeGraphError::UnknownRoot(…)`
- [ ] `type_graph::plugin::TypeGraphPlugin::call_tool` — `src/type_graph/plugin.rs:320` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `type_spec::type_spec_plugin::TypeSpecPlugin::call_tool` — `src/type_spec/type_spec_plugin.rs:232` — `ERROR-SITE-RETURN-ERR` — source `ErrorData::invalid_params(…)`
- [ ] `value_impl::elicit_with_depth` — `src/value_impl.rs:142` — `ERROR-SITE-RETURN-ERR` — source `ElicitError::new(…)`
- [ ] `verification::kani` — `src/verification/kani.rs:100` — `ERROR-SITE-RETURN-ERR` — source `crate::ElicitErrorKind::ParseError(…).into(…)`
- [ ] `verification::kani` — `src/verification/kani.rs:121` — `ERROR-SITE-RETURN-ERR` — source `crate::ElicitErrorKind::ParseError(…).into(…)`
- [ ] `verification::ContractedElicitation::elicit` — `src/verification/mod.rs:726` — `ERROR-SITE-RETURN-ERR` — source `crate::ElicitError::new(…)`
- [ ] `verification::ContractedElicitation::elicit` — `src/verification/mod.rs:738` — `ERROR-SITE-RETURN-ERR` — source `crate::ElicitError::new(…)`
- [ ] `verification::ContractedElicitation::elicit` — `src/verification/mod.rs:749` — `ERROR-SITE-RETURN-ERR` — source `crate::ElicitError::new(…)`
- [ ] `verification::types::collections::VecNonEmpty::deserialize` — `src/verification/types/collections.rs:1540` — `ERROR-SITE-RETURN-ERR` — source `serde::de::Error::custom(…)`
- [ ] `verification::types::pathbytes::PathBytes::from_slice` — `src/verification/types/pathbytes.rs:75` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PathContainsNull`
- [ ] `verification::types::pathbytes::PathBytes::from_slice` — `src/verification/types/pathbytes.rs:82` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PathContainsNull`
- [ ] `verification::types::pathbytes::PathAbsolute::from_slice` — `src/verification/types/pathbytes.rs:203` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PathNotAbsolute(…)`
- [ ] `verification::types::pathbytes::PathAbsolute::from_slice` — `src/verification/types/pathbytes.rs:210` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PathNotAbsolute(…)`
- [ ] `verification::types::pathbytes::PathRelative::from_slice` — `src/verification/types/pathbytes.rs:265` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PathNotRelative(…)`
- [ ] `verification::types::pathbytes::PathRelative::from_slice` — `src/verification/types/pathbytes.rs:272` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PathNotRelative(…)`
- [ ] `verification::types::pathbytes::PathNonEmpty::from_slice` — `src/verification/types/pathbytes.rs:322` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::EmptyString`
- [ ] `verification::types::regexbytes::BalancedDelimiters::from_slice` — `src/verification/types/regexbytes.rs:76` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::BalancedDelimiters::from_slice` — `src/verification/types/regexbytes.rs:84` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidEscapes::from_slice` — `src/verification/types/regexbytes.rs:165` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidEscapes::from_slice` — `src/verification/types/regexbytes.rs:170` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidQuantifiers::from_slice` — `src/verification/types/regexbytes.rs:258` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidQuantifiers::from_slice` — `src/verification/types/regexbytes.rs:264` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidQuantifiers::from_slice` — `src/verification/types/regexbytes.rs:275` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidQuantifiers::from_slice` — `src/verification/types/regexbytes.rs:280` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidCharClass::from_slice` — `src/verification/types/regexbytes.rs:394` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidCharClass::from_slice` — `src/verification/types/regexbytes.rs:407` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexbytes::ValidCharClass::from_slice` — `src/verification/types/regexbytes.rs:418` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidRegexSyntax`
- [ ] `verification::types::regexes::RegexSetNonEmpty::new` — `src/verification/types/regexes.rs:467` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::EmptyCollection`
- [ ] `verification::types::regexes::RegexSetNonEmpty::new` — `src/verification/types/regexes.rs:519` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::EmptyCollection`
- [ ] `verification::types::socketaddr::SocketAddrV4NonZero::new` — `src/verification/types/socketaddr.rs:152` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PortIsZero`
- [ ] `verification::types::socketaddr::SocketAddrV6NonZero::new` — `src/verification/types/socketaddr.rs:190` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PortIsZero`
- [ ] `verification::types::socketaddr::SocketAddrV4Privileged::new` — `src/verification/types/socketaddr.rs:232` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PortNotPrivileged(…)`
- [ ] `verification::types::socketaddr::SocketAddrV6Privileged::new` — `src/verification/types/socketaddr.rs:265` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PortNotPrivileged(…)`
- [ ] `verification::types::socketaddr::SocketAddrV4Unprivileged::new` — `src/verification/types/socketaddr.rs:302` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PortIsPrivileged(…)`
- [ ] `verification::types::socketaddr::SocketAddrV6Unprivileged::new` — `src/verification/types/socketaddr.rs:335` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::PortIsPrivileged(…)`
- [ ] `verification::types::strings::StringNonEmpty::new` — `src/verification/types/strings.rs:47` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::EmptyString`
- [ ] `verification::types::urlbytes::SchemeBytes::from_slice` — `src/verification/types/urlbytes.rs:31` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUrlSyntax`
- [ ] `verification::types::urlbytes::SchemeBytes::from_slice` — `src/verification/types/urlbytes.rs:47` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUrlSyntax`
- [ ] `verification::types::urlbytes::SchemeBytes::from_slice` — `src/verification/types/urlbytes.rs:54` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUrlSyntax`
- [ ] `verification::types::urlbytes::UrlWithAuthorityBytes::from_slice` — `src/verification/types/urlbytes.rs:294` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::UrlMissingAuthority`
- [ ] `verification::types::urlbytes::UrlAbsoluteBytes::from_slice` — `src/verification/types/urlbytes.rs:329` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::UrlNotAbsolute`
- [ ] `verification::types::urlbytes::UrlHttpBytes::from_slice` — `src/verification/types/urlbytes.rs:364` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::UrlNotHttp`
- [ ] `verification::types::urlbytes::parse_url_bounded` — `src/verification/types/urlbytes.rs:397` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUrlSyntax`
- [ ] `verification::types::urlbytes::find_scheme_end` — `src/verification/types/urlbytes.rs:430` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUrlSyntax`
- [ ] `verification::types::urlbytes::find_scheme_end` — `src/verification/types/urlbytes.rs:442` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUrlSyntax`
- [ ] `verification::types::utf8::Utf8Bytes::new` — `src/verification/types/utf8.rs:63` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUtf8`
- [ ] `verification::types::utf8::Utf8Bytes::new` — `src/verification/types/utf8.rs:70` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUtf8`
- [ ] `verification::types::uuid_bytes::UuidBytes::new` — `src/verification/types/uuid_bytes.rs:58` — `ERROR-SITE-RETURN-ERR` — source `ValidationError::InvalidUuidVariant`

### ERROR-ORIGIN-OTHER

#### `AuthorityBytes`

- [ ] `verification::types::urlbytes::UrlBytes::from_slice` — `src/verification/types/urlbytes.rs:193` — `ERROR-SITE-QUESTION-MARK` — source `AuthorityBytes::from_slice(…)`
- [ ] `verification::types::urlbytes::parse_url_bounded` — `src/verification/types/urlbytes.rs:415` — `ERROR-SITE-QUESTION-MARK` — source `AuthorityBytes::from_slice(…)`
- [ ] `verification::types::urlbytes::parse_url_bounded` — `src/verification/types/urlbytes.rs:418` — `ERROR-SITE-QUESTION-MARK` — source `AuthorityBytes::from_slice(…)`

#### `BalancedDelimiters`

- [ ] `verification::types::regexbytes::ValidEscapes::from_slice` — `src/verification/types/regexbytes.rs:180` — `ERROR-SITE-QUESTION-MARK` — source `BalancedDelimiters::from_slice(…)`

#### `BevyFalloffKind`

- [ ] `primitives::bevy_types::atmosphere::BevyFalloff::elicit` — `src/primitives/bevy_types/atmosphere.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `BevyFalloffKind::from_label(…).ok_or_else(…)`

#### `BevyPhaseFunctionKind`

- [ ] `primitives::bevy_types::atmosphere::BevyPhaseFunction::elicit` — `src/primitives/bevy_types/atmosphere.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `BevyPhaseFunctionKind::from_label(…).ok_or_else(…)`

#### `BevyValKind`

- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:583` — `ERROR-SITE-QUESTION-MARK` — source `BevyValKind::from_label(…).ok_or_else(…)`

#### `BevyWindowModeKind`

- [ ] `primitives::bevy_types::window::BevyWindowMode::elicit` — `src/primitives/bevy_types/window.rs:376` — `ERROR-SITE-QUESTION-MARK` — source `BevyWindowModeKind::from_label(…).ok_or_else(…)`

#### `CivilDateTime`

- [ ] `datetime_jiff::Timestamp::elicit` — `src/datetime_jiff.rs:256` — `ERROR-SITE-MAP-ERR` — source `CivilDateTime::new(…)`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:378` — `ERROR-SITE-MAP-ERR` — source `CivilDateTime::new(…)`
- [ ] `datetime_jiff::CivilDateTime::elicit` — `src/datetime_jiff.rs:478` — `ERROR-SITE-MAP-ERR` — source `CivilDateTime::new(…)`

#### `Command`

- [ ] `cli::prove::find_package_dir` — `src/cli/prove.rs:577` — `ERROR-SITE-QUESTION-MARK` — source `Command::new(…).args(…).output(…).context(…)`
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `Command::new(…).args(…).output(…).ok(…)`
- [ ] `verification::runner::ProofHarness::run` — `src/verification/runner.rs:784` — `ERROR-SITE-QUESTION-MARK` — source `Command::new(…).args(…).stdout(…).stderr(…).output(…).context(…)`

#### `ContextualEntry`

- [ ] `dynamic::DynamicToolRegistry::register_contextual` — `src/dynamic/mod.rs:306` — `ERROR-SITE-MATCH-ERR` — source `ContextualEntry::new(…)`

#### `Date`

- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:859` — `ERROR-SITE-MAP-ERR` — source `Date::from_calendar_date(…)`

#### `DateTime`

- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:435` — `ERROR-SITE-MAP-ERR` — source `DateTime::parse_from_rfc3339(…).map(…)`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:535` — `ERROR-SITE-MAP-ERR` — source `DateTime::parse_from_rfc3339(…)`

#### `Duration`

- [ ] `datetime_chrono::OutOfRangeError::elicit` — `src/datetime_chrono.rs:3524` — `ERROR-SITE-QUESTION-MARK` — source `Duration::try_seconds(…).ok_or_else(…)`
- [ ] `datetime_chrono::OutOfRangeErrorWrap::deserialize` — `src/datetime_chrono.rs:3604` — `ERROR-SITE-QUESTION-MARK` — source `Duration::try_seconds(…).ok_or_else(…)`

#### `FixedOffset`

- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:559` — `ERROR-SITE-QUESTION-MARK` — source `FixedOffset::east_opt(…).ok_or_else(…)`

#### `HeaderMap`

- [ ] `primitives::http::http_error::build_max_size_reached_error` — `src/primitives/http/http_error.rs:355` — `ERROR-SITE-MATCH-ERR` — source `HeaderMap::try_with_capacity(…)`

#### `HeaderName`

- [ ] `primitives::http::header_map::parse_header_map` — `src/primitives/http/header_map.rs:127` — `ERROR-SITE-MAP-ERR` — source `HeaderName::from_bytes(…)`
- [ ] `primitives::http::header_name::parse_header_name` — `src/primitives/http/header_name.rs:90` — `ERROR-SITE-MAP-ERR` — source `HeaderName::from_bytes(…)`
- [ ] `primitives::http::http_error::build_invalid_header_name_error` — `src/primitives/http/http_error.rs:335` — `ERROR-SITE-MATCH-ERR` — source `HeaderName::from_bytes(…)`

#### `HeaderValue`

- [ ] `primitives::http::header_map::parse_header_map` — `src/primitives/http/header_map.rs:129` — `ERROR-SITE-MAP-ERR` — source `HeaderValue::from_str(…)`
- [ ] `primitives::http::header_value::parse_header_value` — `src/primitives/http/header_value.rs:90` — `ERROR-SITE-MAP-ERR` — source `HeaderValue::from_str(…)`
- [ ] `primitives::http::http_error::build_invalid_header_value_error` — `src/primitives/http/http_error.rs:345` — `ERROR-SITE-MATCH-ERR` — source `HeaderValue::from_str(…)`
- [ ] `primitives::http::proxy::ProxyHeaderValue::build_raw` — `src/primitives/http/proxy.rs:73` — `ERROR-SITE-MAP-ERR` — source `HeaderValue::from_bytes(…)`

#### `IpPrivate`

- [ ] `verification::types::networks::IpPublic::new` — `src/verification/types/networks.rs:104` — `ERROR-SITE-MATCH-ERR` — source `IpPrivate::new(…)`

#### `Method`

- [ ] `primitives::http::http_error::build_invalid_method_error` — `src/primitives/http/http_error.rs:302` — `ERROR-SITE-MATCH-ERR` — source `Method::from_bytes(…)`

#### `Month`

- [ ] `datetime_chrono::OutOfRange::elicit` — `src/datetime_chrono.rs:3324` — `ERROR-SITE-MATCH-ERR` — source `Month::try_from(…)`
- [ ] `datetime_chrono::OutOfRangeWrap::deserialize` — `src/datetime_chrono.rs:3400` — `ERROR-SITE-QUESTION-MARK` — source `Month::try_from(…).err(…).ok_or_else(…)`

#### `NaiveDate`

- [ ] `datetime_chrono::NaiveDate::elicit` — `src/datetime_chrono.rs:890` — `ERROR-SITE-MAP-ERR` — source `NaiveDate::parse_from_str(…)`

#### `NaiveDateTime`

- [ ] `datetime_chrono::NaiveDateTime::elicit` — `src/datetime_chrono.rs:653` — `ERROR-SITE-MAP-ERR` — source `NaiveDateTime::parse_from_str(…)`

#### `NaiveTime`

- [ ] `datetime_chrono::NaiveTime::elicit` — `src/datetime_chrono.rs:976` — `ERROR-SITE-MAP-ERR` — source `NaiveTime::parse_from_str(…).or_else(…)`

#### `OffsetDateTime`

- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:549` — `ERROR-SITE-MAP-ERR` — source `OffsetDateTime::parse(…)`

#### `ParsedHelper`

- [ ] `datetime_chrono::ParsedWrap::deserialize` — `src/datetime_chrono.rs:5355` — `ERROR-SITE-QUESTION-MARK` — source `ParsedHelper::deserialize(…)`

#### `PathBytes`

- [ ] `verification::types::pathbytes::PathAbsolute::from_slice` — `src/verification/types/pathbytes.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `PathBytes::from_slice(…)`
- [ ] `verification::types::pathbytes::PathRelative::from_slice` — `src/verification/types/pathbytes.rs:257` — `ERROR-SITE-QUESTION-MARK` — source `PathBytes::from_slice(…)`
- [ ] `verification::types::pathbytes::PathNonEmpty::from_slice` — `src/verification/types/pathbytes.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `PathBytes::from_slice(…)`

#### `PrimitiveDateTime`

- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:671` — `ERROR-SITE-MAP-ERR` — source `PrimitiveDateTime::parse(…)`

#### `Reader`

- [ ] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:324` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).with_context(…)`
- [ ] `verification::creusot_runner::show_summary` — `src/verification/creusot_runner.rs:443` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).with_context(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:775` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).with_context(…)`
- [ ] `verification::runner::already_passed` — `src/verification/runner.rs:1036` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).context(…)`
- [ ] `verification::runner::show_summary` — `src/verification/runner.rs:1060` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).context(…)`
- [ ] `verification::runner::show_failed` — `src/verification/runner.rs:1100` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).context(…)`
- [ ] `verification::verus_runner::run_all_proofs` — `src/verification/verus_runner.rs:723` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).with_context(…)`
- [ ] `verification::verus_runner::summarize_results` — `src/verification/verus_runner.rs:847` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).with_context(…)`
- [ ] `verification::verus_runner::list_failed_proofs` — `src/verification/verus_runner.rs:870` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…).with_context(…)`

#### `Regex`

- [ ] `verification::types::regexes::RegexValid::new` — `src/verification/types/regexes.rs:48` — `ERROR-SITE-MAP-ERR` — source `Regex::new(…).map(…)`

#### `RegexBuilder`

- [ ] `verification::types::regexes::RegexCaseInsensitive::new` — `src/verification/types/regexes.rs:269` — `ERROR-SITE-MAP-ERR` — source `RegexBuilder::new(…).case_insensitive(…).build(…).map(…)`
- [ ] `verification::types::regexes::RegexMultiline::new` — `src/verification/types/regexes.rs:367` — `ERROR-SITE-MAP-ERR` — source `RegexBuilder::new(…).multi_line(…).build(…).map(…)`

#### `RegexSet`

- [ ] `verification::types::regexes::RegexSetValid::new` — `src/verification/types/regexes.rs:154` — `ERROR-SITE-MAP-ERR` — source `RegexSet::new(…).map(…)`
- [ ] `verification::types::regexes::RegexSetNonEmpty::new` — `src/verification/types/regexes.rs:470` — `ERROR-SITE-MAP-ERR` — source `RegexSet::new(…).map(…)`

#### `ReqwestCertificateSnapshot`

- [ ] `primitives::http::tls::ReqwestCertificate::deserialize` — `src/primitives/http/tls.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `ReqwestCertificateSnapshot::deserialize(…)`

#### `ReqwestIdentitySnapshot`

- [ ] `primitives::http::tls::ReqwestIdentity::deserialize` — `src/primitives/http/tls.rs:273` — `ERROR-SITE-QUESTION-MARK` — source `ReqwestIdentitySnapshot::deserialize(…)`

#### `ReqwestProxySnapshot`

- [ ] `primitives::http::proxy::ReqwestProxy::deserialize` — `src/primitives/http/proxy.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `ReqwestProxySnapshot::deserialize(…)`

#### `ReqwestRedirectPolicyRecipe`

- [ ] `primitives::http::redirect::ReqwestRedirectPolicy::deserialize` — `src/primitives/http/redirect.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `ReqwestRedirectPolicyRecipe::deserialize(…)`

#### `ReqwestRetryBuilderRecipe`

- [ ] `primitives::http::retry::ReqwestRetryBuilder::deserialize` — `src/primitives/http/retry.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `ReqwestRetryBuilderRecipe::deserialize(…)`

#### `ReqwestTlsInfoSnapshot`

- [ ] `primitives::http::tls::ReqwestTlsInfo::deserialize` — `src/primitives/http/tls.rs:460` — `ERROR-SITE-QUESTION-MARK` — source `ReqwestTlsInfoSnapshot::deserialize(…)`

#### `SchemeBytes`

- [ ] `verification::types::urlbytes::UrlBytes::from_slice` — `src/verification/types/urlbytes.rs:187` — `ERROR-SITE-QUESTION-MARK` — source `SchemeBytes::from_slice(…)`
- [ ] `verification::types::urlbytes::parse_url_bounded` — `src/verification/types/urlbytes.rs:404` — `ERROR-SITE-QUESTION-MARK` — source `SchemeBytes::from_slice(…)`

#### `Self`

- [ ] `datetime_chrono::DateTimeUtcGenerationMode::elicit` — `src/datetime_chrono.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_label(…).ok_or_else(…)`
- [ ] `datetime_chrono::NaiveDateTimeGenerationMode::elicit` — `src/datetime_chrono.rs:291` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_label(…).ok_or_else(…)`
- [ ] `datetime_jiff::TimestampGenerationMode::elicit` — `src/datetime_jiff.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_label(…).ok_or_else(…)`
- [ ] `datetime_time::InstantGenerationMode::elicit` — `src/datetime_time.rs:154` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_label(…).ok_or_else(…)`
- [ ] `datetime_time::OffsetDateTimeGenerationMode::elicit` — `src/datetime_time.rs:408` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_label(…).ok_or_else(…)`
- [ ] `primitives::duration::DurationGenerationMode::elicit` — `src/primitives/duration.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_label(…).ok_or_else(…)`
- [ ] `primitives::errors::IoErrorGenerationMode::elicit` — `src/primitives/errors.rs:167` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_label(…).ok_or_else(…)`
- [ ] `primitives::systemtime::SystemTimeGenerationMode::elicit` — `src/primitives/systemtime.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_label(…).ok_or_else(…)`
- [ ] `primitives::wkb_types::wkb_bytes::WkbBytes::elicit` — `src/primitives/wkb_types/wkb_bytes.rs:70` — `ERROR-SITE-MAP-ERR` — source `Self::from_hex(…)`
- [ ] `verification::types::bools::BoolTrue::elicit` — `src/verification/types/bools.rs:73` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::bools::BoolFalse::elicit` — `src/verification/types/bools.rs:159` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::chars::CharAlphabetic::elicit` — `src/verification/types/chars.rs:87` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::chars::CharNumeric::elicit` — `src/verification/types/chars.rs:186` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::chars::CharAlphanumeric::elicit` — `src/verification/types/chars.rs:287` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::collections::VecNonEmpty::elicit` — `src/verification/types/collections.rs:63` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::collections::OptionSome::elicit` — `src/verification/types/collections.rs:192` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::collections::HashMapNonEmpty::elicit` — `src/verification/types/collections.rs:651` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::collections::BTreeMapNonEmpty::elicit` — `src/verification/types/collections.rs:784` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::collections::HashSetNonEmpty::elicit` — `src/verification/types/collections.rs:914` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::collections::BTreeSetNonEmpty::elicit` — `src/verification/types/collections.rs:1039` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::collections::VecDequeNonEmpty::elicit` — `src/verification/types/collections.rs:1168` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::collections::LinkedListNonEmpty::elicit` — `src/verification/types/collections.rs:1293` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::datetimes::DateTimeUtcAfter::elicit` — `src/verification/types/datetimes.rs:124` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::datetimes::DateTimeUtcBefore::elicit` — `src/verification/types/datetimes.rs:252` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::datetimes::NaiveDateTimeAfter::elicit` — `src/verification/types/datetimes.rs:381` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::datetimes::TimestampAfter::elicit` — `src/verification/types/datetimes.rs:579` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::datetimes::TimestampBefore::elicit` — `src/verification/types/datetimes.rs:707` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::datetimes::OffsetDateTimeAfter::elicit` — `src/verification/types/datetimes.rs:1887` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::datetimes::OffsetDateTimeBefore::elicit` — `src/verification/types/datetimes.rs:2026` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::durations::DurationPositive::elicit` — `src/verification/types/durations.rs:65` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::floats::F32Positive::elicit` — `src/verification/types/floats.rs:239` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::floats::F32NonNegative::elicit` — `src/verification/types/floats.rs:338` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::floats::F32Finite::elicit` — `src/verification/types/floats.rs:431` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::floats::F64Positive::elicit` — `src/verification/types/floats.rs:530` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::floats::F64NonNegative::elicit` — `src/verification/types/floats.rs:629` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::floats::F64Finite::elicit` — `src/verification/types/floats.rs:707` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::I8Positive::elicit` — `src/verification/types/integers.rs:302` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::I8NonNegative::elicit` — `src/verification/types/integers.rs:425` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::I8NonZero::elicit` — `src/verification/types/integers.rs:515` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::I8Range::elicit` — `src/verification/types/integers.rs:638` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::I16Positive::elicit` — `src/verification/types/integers.rs:799` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::I16NonNegative::elicit` — `src/verification/types/integers.rs:883` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::I16NonZero::elicit` — `src/verification/types/integers.rs:965` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::I16Range::elicit` — `src/verification/types/integers.rs:1086` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::U8NonZero::elicit` — `src/verification/types/integers.rs:1278` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::U8Range::elicit` — `src/verification/types/integers.rs:1399` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::U16NonZero::elicit` — `src/verification/types/integers.rs:1483` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::integers::U16Range::elicit` — `src/verification/types/integers.rs:1604` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::networks::IpPrivate::elicit` — `src/verification/types/networks.rs:67` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::networks::IpPublic::elicit` — `src/verification/types/networks.rs:137` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::networks::IpV4::elicit` — `src/verification/types/networks.rs:206` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::networks::IpV6::elicit` — `src/verification/types/networks.rs:275` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::networks::Ipv4Loopback::elicit` — `src/verification/types/networks.rs:345` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::networks::Ipv6Loopback::elicit` — `src/verification/types/networks.rs:415` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::pathbufs::PathBufExists::elicit` — `src/verification/types/pathbufs.rs:61` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::pathbufs::PathBufReadable::elicit` — `src/verification/types/pathbufs.rs:136` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::pathbufs::PathBufIsDir::elicit` — `src/verification/types/pathbufs.rs:217` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::pathbufs::PathBufIsFile::elicit` — `src/verification/types/pathbufs.rs:296` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::regexes::RegexValid::elicit` — `src/verification/types/regexes.rs:590` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::regexes::RegexSetValid::elicit` — `src/verification/types/regexes.rs:638` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::regexes::RegexCaseInsensitive::elicit` — `src/verification/types/regexes.rs:686` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::regexes::RegexMultiline::elicit` — `src/verification/types/regexes.rs:734` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::regexes::RegexSetNonEmpty::elicit` — `src/verification/types/regexes.rs:782` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::strings::StringNonEmpty::deserialize` — `src/verification/types/strings.rs:99` — `ERROR-SITE-MAP-ERR` — source `Self::new(…)`
- [ ] `verification::types::strings::StringNonEmpty::elicit` — `src/verification/types/strings.rs:137` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::urls::UrlHttps::elicit` — `src/verification/types/urls.rs:555` — `ERROR-SITE-MAP-ERR` — source `Self::from_url(…)`
- [ ] `verification::types::urls::UrlHttp::elicit` — `src/verification/types/urls.rs:583` — `ERROR-SITE-MAP-ERR` — source `Self::from_url(…)`
- [ ] `verification::types::urls::UrlWithHost::elicit` — `src/verification/types/urls.rs:611` — `ERROR-SITE-MAP-ERR` — source `Self::from_url(…)`
- [ ] `verification::types::urls::UrlCanBeBase::elicit` — `src/verification/types/urls.rs:639` — `ERROR-SITE-MAP-ERR` — source `Self::from_url(…)`
- [ ] `verification::types::uuids::UuidV4::elicit` — `src/verification/types/uuids.rs:83` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::uuids::UuidNonNil::elicit` — `src/verification/types/uuids.rs:171` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::values::ValueObject::elicit` — `src/verification/types/values.rs:103` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::values::ValueObject::deserialize` — `src/verification/types/values.rs:140` — `ERROR-SITE-MAP-ERR` — source `Self::new(…)`
- [ ] `verification::types::values::ValueArray::elicit` — `src/verification/types/values.rs:251` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::values::ValueArray::deserialize` — `src/verification/types/values.rs:288` — `ERROR-SITE-MAP-ERR` — source `Self::new(…)`
- [ ] `verification::types::values::ValueNonNull::elicit` — `src/verification/types/values.rs:393` — `ERROR-SITE-MATCH-ERR` — source `Self::new(…)`
- [ ] `verification::types::values::ValueNonNull::deserialize` — `src/verification/types/values.rs:430` — `ERROR-SITE-MAP-ERR` — source `Self::new(…)`

#### `StatusCode`

- [ ] `primitives::http::http_error::build_invalid_status_code_error` — `src/primitives/http/http_error.rs:292` — `ERROR-SITE-MATCH-ERR` — source `StatusCode::from_u16(…)`

#### `StatusCodeValid`

- [ ] `primitives::http::status_code::StatusCodeValid::elicit` — `src/primitives/http/status_code.rs:106` — `ERROR-SITE-MAP-ERR` — source `StatusCodeValid::new(…)`

#### `String`

- [ ] `datetime_chrono::ParseErrorWrap::deserialize` — `src/datetime_chrono.rs:3911` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`
- [ ] `verification::types::strings::StringNonEmpty::deserialize` — `src/verification/types/strings.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `String::deserialize(…)`

#### `T`

- [ ] `mcp::parsing::parse_integer` — `src/mcp/parsing.rs:78` — `ERROR-SITE-MAP-ERR` — source `T::try_from(…)`
- [ ] `mcp::parsing::parse_integer` — `src/mcp/parsing.rs:92` — `ERROR-SITE-MAP-ERR` — source `T::try_from(…)`
- [ ] `verification::types::collections::OptionSome::deserialize` — `src/verification/types/collections.rs:1569` — `ERROR-SITE-QUESTION-MARK` — source `T::deserialize(…)`
- [ ] `verification::types::collections::ResultOk::deserialize` — `src/verification/types/collections.rs:1591` — `ERROR-SITE-QUESTION-MARK` — source `T::deserialize(…)`

#### `Time`

- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:783` — `ERROR-SITE-MAP-ERR` — source `Time::from_hms(…)`

#### `TimeZone`

- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:370` — `ERROR-SITE-MAP-ERR` — source `TimeZone::get(…)`

#### `TokenStream`

- [ ] `primitives::http::proxy::ctor_tokens` — `src/primitives/http/proxy.rs:588` — `ERROR-SITE-MATCH-ERR` — source `TokenStream::from_str(…)`

#### `TypeGraph`

- [ ] `cli::handle_graph` — `src/cli/mod.rs:581` — `ERROR-SITE-MAP-ERR` — source `TypeGraph::from_root(…)`
- [ ] `type_graph::plugin::graph_type` — `src/type_graph/plugin.rs:89` — `ERROR-SITE-MATCH-ERR` — source `TypeGraph::from_root(…)`
- [ ] `type_graph::plugin::describe_edges` — `src/type_graph/plugin.rs:130` — `ERROR-SITE-MATCH-ERR` — source `TypeGraph::from_root(…)`

#### `Uri`

- [ ] `primitives::http::http_error::build_invalid_uri_error` — `src/primitives/http/http_error.rs:312` — `ERROR-SITE-MATCH-ERR` — source `Uri::from_str(…)`
- [ ] `primitives::http::http_error::build_invalid_uri_parts_error` — `src/primitives/http/http_error.rs:325` — `ERROR-SITE-MATCH-ERR` — source `Uri::from_parts(…)`

#### `Url`

- [ ] `verification::types::urls::UrlValid::new` — `src/verification/types/urls.rs:41` — `ERROR-SITE-MAP-ERR` — source `Url::parse(…).map(…)`
- [ ] `verification::types::urls::UrlHttps::new` — `src/verification/types/urls.rs:118` — `ERROR-SITE-MAP-ERR` — source `Url::parse(…)`
- [ ] `verification::types::urls::UrlHttp::new` — `src/verification/types/urls.rs:217` — `ERROR-SITE-MAP-ERR` — source `Url::parse(…)`
- [ ] `verification::types::urls::UrlWithHost::new` — `src/verification/types/urls.rs:316` — `ERROR-SITE-MAP-ERR` — source `Url::parse(…)`
- [ ] `verification::types::urls::UrlCanBeBase::new` — `src/verification/types/urls.rs:415` — `ERROR-SITE-MAP-ERR` — source `Url::parse(…)`

#### `UrlBytes`

- [ ] `verification::types::urlbytes::UrlWithAuthorityBytes::from_slice` — `src/verification/types/urlbytes.rs:291` — `ERROR-SITE-QUESTION-MARK` — source `UrlBytes::from_slice(…)`
- [ ] `verification::types::urlbytes::UrlAbsoluteBytes::from_slice` — `src/verification/types/urlbytes.rs:326` — `ERROR-SITE-QUESTION-MARK` — source `UrlBytes::from_slice(…)`
- [ ] `verification::types::urlbytes::UrlHttpBytes::from_slice` — `src/verification/types/urlbytes.rs:361` — `ERROR-SITE-QUESTION-MARK` — source `UrlBytes::from_slice(…)`

#### `UtcOffset`

- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:574` — `ERROR-SITE-MAP-ERR` — source `UtcOffset::from_hms(…)`
- [ ] `datetime_time::UtcOffset::elicit` — `src/datetime_time.rs:1288` — `ERROR-SITE-MAP-ERR` — source `UtcOffset::from_whole_seconds(…)`

#### `Utf8Bytes`

- [ ] `verification::types::pathbytes::PathBytes::from_slice` — `src/verification/types/pathbytes.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `Utf8Bytes::new(…)`
- [ ] `verification::types::regexbytes::BalancedDelimiters::from_slice` — `src/verification/types/regexbytes.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `Utf8Bytes::new(…)`
- [ ] `verification::types::strings::StringNonEmpty::new` — `src/verification/types/strings.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `Utf8Bytes::new(…)`
- [ ] `verification::types::urlbytes::SchemeBytes::from_slice` — `src/verification/types/urlbytes.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `Utf8Bytes::new(…)`
- [ ] `verification::types::urlbytes::AuthorityBytes::from_slice` — `src/verification/types/urlbytes.rs:114` — `ERROR-SITE-QUESTION-MARK` — source `Utf8Bytes::new(…)`
- [ ] `verification::types::urlbytes::UrlBytes::from_slice` — `src/verification/types/urlbytes.rs:180` — `ERROR-SITE-QUESTION-MARK` — source `Utf8Bytes::new(…)`

#### `UuidBytes`

- [ ] `verification::types::uuid_bytes::UuidV4Bytes::new` — `src/verification/types/uuid_bytes.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `UuidBytes::new(…)`
- [ ] `verification::types::uuid_bytes::UuidV7Bytes::new` — `src/verification/types/uuid_bytes.rs:188` — `ERROR-SITE-QUESTION-MARK` — source `UuidBytes::new(…)`

#### `ValidCharClass`

- [ ] `verification::types::regexbytes::RegexBytes::from_slice` — `src/verification/types/regexbytes.rs:452` — `ERROR-SITE-QUESTION-MARK` — source `ValidCharClass::from_slice(…)`

#### `ValidEscapes`

- [ ] `verification::types::regexbytes::ValidQuantifiers::from_slice` — `src/verification/types/regexbytes.rs:310` — `ERROR-SITE-QUESTION-MARK` — source `ValidEscapes::from_slice(…)`

#### `ValidQuantifiers`

- [ ] `verification::types::regexbytes::ValidCharClass::from_slice` — `src/verification/types/regexbytes.rs:426` — `ERROR-SITE-QUESTION-MARK` — source `ValidQuantifiers::from_slice(…)`

#### `Value`

- [ ] `verification::types::values::ValueObject::deserialize` — `src/verification/types/values.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `Value::deserialize(…)`
- [ ] `verification::types::values::ValueArray::deserialize` — `src/verification/types/values.rs:287` — `ERROR-SITE-QUESTION-MARK` — source `Value::deserialize(…)`
- [ ] `verification::types::values::ValueNonNull::deserialize` — `src/verification/types/values.rs:429` — `ERROR-SITE-QUESTION-MARK` — source `Value::deserialize(…)`

#### `Vec`

- [ ] `verification::types::collections::VecNonEmpty::deserialize` — `src/verification/types/collections.rs:1538` — `ERROR-SITE-QUESTION-MARK` — source `Vec::deserialize(…)`

#### `Writer`

- [ ] `verification::creusot_runner::run_all_modules` — `src/verification/creusot_runner.rs:336` — `ERROR-SITE-QUESTION-MARK` — source `Writer::from_path(…).with_context(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:786` — `ERROR-SITE-QUESTION-MARK` — source `Writer::from_path(…).with_context(…)`
- [ ] `verification::runner::run_all` — `src/verification/runner.rs:945` — `ERROR-SITE-QUESTION-MARK` — source `Writer::from_path(…).context(…)`
- [ ] `verification::verus_runner::run_all_proofs` — `src/verification/verus_runner.rs:735` — `ERROR-SITE-QUESTION-MARK` — source `Writer::from_path(…).with_context(…)`

#### `crate`

- [ ] `cli::handle_creusot` — `src/cli/mod.rs:407` — `ERROR-SITE-QUESTION-MARK` — source `crate::verification::creusot_runner::run_all_modules(…)`
- [ ] `cli::handle_creusot` — `src/cli/mod.rs:421` — `ERROR-SITE-QUESTION-MARK` — source `crate::verification::creusot_runner::run_all_modules_prove(…)`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitRenderer::elicit` — `src/primitives/egui_winit_types/descriptor.rs:233` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::extract_value(…)`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitRenderer::elicit` — `src/primitives/egui_winit_types/descriptor.rs:234` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::parse_string(…)`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitTheme::elicit` — `src/primitives/egui_winit_types/descriptor.rs:345` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::extract_value(…)`
- [ ] `primitives::egui_winit_types::descriptor::EguiWinitTheme::elicit` — `src/primitives/egui_winit_types/descriptor.rs:346` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::parse_string(…)`
- [ ] `primitives::redb_types::durability::Durability::elicit` — `src/primitives/redb_types/durability.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::extract_value(…)`
- [ ] `primitives::redb_types::durability::Durability::elicit` — `src/primitives/redb_types/durability.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::parse_string(…)`
- [ ] `primitives::uom_types::enums::UomQuantityKind::elicit` — `src/primitives/uom_types/enums.rs:138` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::extract_value(…)`
- [ ] `primitives::uom_types::enums::UomQuantityKind::elicit` — `src/primitives/uom_types/enums.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::parse_string(…)`
- [ ] `primitives::uom_types::enums::UomUnitSystem::elicit` — `src/primitives/uom_types/enums.rs:290` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::extract_value(…)`
- [ ] `primitives::uom_types::enums::UomUnitSystem::elicit` — `src/primitives/uom_types/enums.rs:291` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::parse_string(…)`
- [ ] `verification::types::strings::StringDefault::elicit` — `src/verification/types/strings.rs:298` — `ERROR-SITE-QUESTION-MARK` — source `crate::mcp::extract_value(…)`

#### `creusot_gen`

- [ ] `cli::generate::proof_crate_gen::write_creusot_files` — `src/cli/generate/proof_crate_gen.rs:209` — `ERROR-SITE-MAP-ERR` — source `creusot_gen::generate_creusot_file_with_style(…)`
- [ ] `cli::handle_generate` — `src/cli/mod.rs:855` — `ERROR-SITE-MAP-ERR` — source `creusot_gen::generate_creusot_file_with_style(…)`

#### `dotenvy`

- [ ] `cli::prove::ProveConfig::resolve` — `src/cli/prove.rs:108` — `ERROR-SITE-MATCH-ERR` — source `dotenvy::dotenv_override(…)`

#### `fs`

- [ ] `cli::prove::load_passed_harnesses` — `src/cli/prove.rs:621` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_to_string(…).with_context(…)`
- [ ] `cli::prove::write_csv_header` — `src/cli/prove.rs:646` — `ERROR-SITE-QUESTION-MARK` — source `fs::File::create(…).with_context(…)`
- [ ] `cli::prove::append_csv_row` — `src/cli/prove.rs:660` — `ERROR-SITE-QUESTION-MARK` — source `fs::OpenOptions::new(…).append(…).open(…).with_context(…)`
- [ ] `cli::prove::run_verus_dir` — `src/cli/prove.rs:743` — `ERROR-SITE-QUESTION-MARK` — source `fs::read_dir(…).with_context(…)`
- [ ] `cli::prove::execute_with_progress` — `src/cli/prove.rs:1094` — `ERROR-SITE-QUESTION-MARK` — source `fs::OpenOptions::new(…).create(…).write(…).truncate(…).open(…).with_cont…`
- [ ] `cli::prove::execute_timed` — `src/cli/prove.rs:1207` — `ERROR-SITE-QUESTION-MARK` — source `fs::OpenOptions::new(…).create(…).write(…).truncate(…).open(…).with_cont…`

#### `hex`

- [ ] `primitives::wkb_types::wkb_bytes::WkbBytes::from_hex` — `src/primitives/wkb_types/wkb_bytes.rs:25` — `ERROR-SITE-MAP-ERR` — source `hex::decode(…)`

#### `http`

- [ ] `primitives::http::error::build_status_error` — `src/primitives/http/error.rs:17` — `ERROR-SITE-QUESTION-MARK` — source `http::Response::builder(…).status(…).url(…).body(…)`
- [ ] `primitives::http::proxy::ProxyHeaderMap::build_raw` — `src/primitives/http/proxy.rs:111` — `ERROR-SITE-MAP-ERR` — source `http::HeaderName::from_bytes(…)`
- [ ] `primitives::http::response::Response::elicit` — `src/primitives/http/response.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `http::Response::builder(…).status(…).url(…).body(…)`

#### `kani_gen`

- [ ] `cli::generate::proof_crate_gen::write_kani_files` — `src/cli/generate/proof_crate_gen.rs:191` — `ERROR-SITE-MAP-ERR` — source `kani_gen::generate_kani_file_with_style(…)`
- [ ] `cli::handle_generate` — `src/cli/mod.rs:827` — `ERROR-SITE-MAP-ERR` — source `kani_gen::generate_kani_file_with_style(…)`

#### `mcp`

- [ ] `collections::choice_set::ChoiceSet::elicit` — `src/collections/choice_set.rs:122` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `collections::choice_set::ChoiceSet::elicit` — `src/collections/choice_set.rs:123` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::DateTimeUtcGenerationMode::elicit` — `src/datetime_chrono.rs:114` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::DateTimeUtcGenerationMode::elicit` — `src/datetime_chrono.rs:115` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::NaiveDateTimeGenerationMode::elicit` — `src/datetime_chrono.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::NaiveDateTimeGenerationMode::elicit` — `src/datetime_chrono.rs:289` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:431` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:432` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:531` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:532` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:556` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::DateTime::elicit` — `src/datetime_chrono.rs:557` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_chrono::NaiveDateTime::elicit` — `src/datetime_chrono.rs:649` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::NaiveDateTime::elicit` — `src/datetime_chrono.rs:650` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::Weekday::elicit` — `src/datetime_chrono.rs:786` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::Weekday::elicit` — `src/datetime_chrono.rs:787` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::NaiveDate::elicit` — `src/datetime_chrono.rs:888` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::NaiveDate::elicit` — `src/datetime_chrono.rs:889` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::NaiveTime::elicit` — `src/datetime_chrono.rs:974` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::NaiveTime::elicit` — `src/datetime_chrono.rs:975` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::Month::elicit` — `src/datetime_chrono.rs:1129` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::Month::elicit` — `src/datetime_chrono.rs:1130` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::TimeDelta::elicit` — `src/datetime_chrono.rs:1243` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::TimeDelta::elicit` — `src/datetime_chrono.rs:1244` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_chrono::Days::elicit` — `src/datetime_chrono.rs:1699` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::Days::elicit` — `src/datetime_chrono.rs:1700` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_chrono::Months::elicit` — `src/datetime_chrono.rs:1871` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::Months::elicit` — `src/datetime_chrono.rs:1872` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_chrono::FixedOffset::elicit` — `src/datetime_chrono.rs:2303` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::FixedOffset::elicit` — `src/datetime_chrono.rs:2304` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_chrono::IsoWeek::elicit` — `src/datetime_chrono.rs:2482` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::IsoWeek::elicit` — `src/datetime_chrono.rs:2483` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::WeekdaySet::elicit` — `src/datetime_chrono.rs:2882` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::WeekdaySet::elicit` — `src/datetime_chrono.rs:2883` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::OffsetFormat::elicit` — `src/datetime_chrono.rs:3100` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::OffsetFormat::elicit` — `src/datetime_chrono.rs:3100` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::InternalFixed::elicit` — `src/datetime_chrono.rs:4778` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::InternalFixed::elicit` — `src/datetime_chrono.rs:4779` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::LocalResult::elicit` — `src/datetime_chrono.rs:6134` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::LocalResult::elicit` — `src/datetime_chrono.rs:6134` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6549` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_chrono::OwnedItem::elicit` — `src/datetime_chrono.rs:6550` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_common::DateTimeInputMethod::elicit` — `src/datetime_common.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_common::DateTimeInputMethod::elicit` — `src/datetime_common.rs:78` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:139` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:140` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:161` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:162` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:172` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:173` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_common::DateTimeComponents::elicit` — `src/datetime_common.rs:184` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_jiff::TimestampGenerationMode::elicit` — `src/datetime_jiff.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_jiff::TimestampGenerationMode::elicit` — `src/datetime_jiff.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_jiff::Timestamp::elicit` — `src/datetime_jiff.rs:240` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_jiff::Timestamp::elicit` — `src/datetime_jiff.rs:241` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:342` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:343` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:367` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_jiff::Zoned::elicit` — `src/datetime_jiff.rs:368` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_jiff::CivilDateTime::elicit` — `src/datetime_jiff.rs:462` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_jiff::CivilDateTime::elicit` — `src/datetime_jiff.rs:463` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_time::InstantGenerationMode::elicit` — `src/datetime_time.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::InstantGenerationMode::elicit` — `src/datetime_time.rs:152` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_time::OffsetDateTimeGenerationMode::elicit` — `src/datetime_time.rs:405` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::OffsetDateTimeGenerationMode::elicit` — `src/datetime_time.rs:406` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:545` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:546` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:571` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:572` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:667` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:668` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:763` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:763` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:772` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:772` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:781` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Time::elicit` — `src/datetime_time.rs:781` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:836` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:836` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:845` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:845` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:857` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:857` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::Duration::elicit` — `src/datetime_time.rs:912` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Duration::elicit` — `src/datetime_time.rs:912` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::Duration::elicit` — `src/datetime_time.rs:921` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Duration::elicit` — `src/datetime_time.rs:921` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::Month::elicit` — `src/datetime_time.rs:1028` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Month::elicit` — `src/datetime_time.rs:1029` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_time::Weekday::elicit` — `src/datetime_time.rs:1147` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::Weekday::elicit` — `src/datetime_time.rs:1148` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `datetime_time::UtcOffset::elicit` — `src/datetime_time.rs:1287` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::UtcOffset::elicit` — `src/datetime_time.rs:1287` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `datetime_time::ComponentRange::elicit` — `src/datetime_time.rs:1377` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `datetime_time::ComponentRange::elicit` — `src/datetime_time.rs:1378` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::action::Action::elicit` — `src/primitives/accesskit_types/action.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::action::Action::elicit` — `src/primitives/accesskit_types/action.rs:77` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:89` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::action_data::ActionData::elicit` — `src/primitives/accesskit_types/action_data.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::aria_current::AriaCurrent::elicit` — `src/primitives/accesskit_types/aria_current.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::aria_current::AriaCurrent::elicit` — `src/primitives/accesskit_types/aria_current.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::auto_complete::AutoComplete::elicit` — `src/primitives/accesskit_types/auto_complete.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::auto_complete::AutoComplete::elicit` — `src/primitives/accesskit_types/auto_complete.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::has_popup::HasPopup::elicit` — `src/primitives/accesskit_types/has_popup.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::has_popup::HasPopup::elicit` — `src/primitives/accesskit_types/has_popup.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::invalid::Invalid::elicit` — `src/primitives/accesskit_types/invalid.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::invalid::Invalid::elicit` — `src/primitives/accesskit_types/invalid.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::list_style::ListStyle::elicit` — `src/primitives/accesskit_types/list_style.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::list_style::ListStyle::elicit` — `src/primitives/accesskit_types/list_style.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::live::Live::elicit` — `src/primitives/accesskit_types/live.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::live::Live::elicit` — `src/primitives/accesskit_types/live.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::orientation::Orientation::elicit` — `src/primitives/accesskit_types/orientation.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::orientation::Orientation::elicit` — `src/primitives/accesskit_types/orientation.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::role::Role::elicit` — `src/primitives/accesskit_types/role.rs:238` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::role::Role::elicit` — `src/primitives/accesskit_types/role.rs:239` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::scroll_hint::ScrollHint::elicit` — `src/primitives/accesskit_types/scroll_hint.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::scroll_hint::ScrollHint::elicit` — `src/primitives/accesskit_types/scroll_hint.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::scroll_unit::ScrollUnit::elicit` — `src/primitives/accesskit_types/scroll_unit.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::scroll_unit::ScrollUnit::elicit` — `src/primitives/accesskit_types/scroll_unit.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::sort_direction::SortDirection::elicit` — `src/primitives/accesskit_types/sort_direction.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::sort_direction::SortDirection::elicit` — `src/primitives/accesskit_types/sort_direction.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::text_align::TextAlign::elicit` — `src/primitives/accesskit_types/text_align.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::text_align::TextAlign::elicit` — `src/primitives/accesskit_types/text_align.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::text_decoration_style::TextDecorationStyle::elicit` — `src/primitives/accesskit_types/text_decoration_style.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::text_decoration_style::TextDecorationStyle::elicit` — `src/primitives/accesskit_types/text_decoration_style.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::text_direction::TextDirection::elicit` — `src/primitives/accesskit_types/text_direction.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::text_direction::TextDirection::elicit` — `src/primitives/accesskit_types/text_direction.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::toggled::Toggled::elicit` — `src/primitives/accesskit_types/toggled.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::toggled::Toggled::elicit` — `src/primitives/accesskit_types/toggled.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::accesskit_types::vertical_offset::VerticalOffset::elicit` — `src/primitives/accesskit_types/vertical_offset.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::accesskit_types::vertical_offset::VerticalOffset::elicit` — `src/primitives/accesskit_types/vertical_offset.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::axum_types::enums::AxumHttpMethod::elicit` — `src/primitives/axum_types/enums.rs:166` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::axum_types::enums::AxumHttpMethod::elicit` — `src/primitives/axum_types/enums.rs:166` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::axum_types::enums::AxumExtractorKind::elicit` — `src/primitives/axum_types/enums.rs:297` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::axum_types::enums::AxumExtractorKind::elicit` — `src/primitives/axum_types/enums.rs:297` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::axum_types::enums::AxumResponseKind::elicit` — `src/primitives/axum_types/enums.rs:405` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::axum_types::enums::AxumResponseKind::elicit` — `src/primitives/axum_types/enums.rs:405` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::animation::BevyRepeatAnimation::elicit` — `src/primitives/bevy_types/animation.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::animation::BevyRepeatAnimation::elicit` — `src/primitives/bevy_types/animation.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::atmosphere::BevyFalloff::elicit` — `src/primitives/bevy_types/atmosphere.rs:127` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::atmosphere::BevyFalloff::elicit` — `src/primitives/bevy_types/atmosphere.rs:128` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::atmosphere::BevyPhaseFunction::elicit` — `src/primitives/bevy_types/atmosphere.rs:317` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::atmosphere::BevyPhaseFunction::elicit` — `src/primitives/bevy_types/atmosphere.rs:318` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::audio::BevyPlaybackMode::elicit` — `src/primitives/bevy_types/audio.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::audio::BevyPlaybackMode::elicit` — `src/primitives/bevy_types/audio.rs:101` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::audio::BevyVolume::elicit` — `src/primitives/bevy_types/audio.rs:221` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::audio::BevyVolume::elicit` — `src/primitives/bevy_types/audio.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:209` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::camera::BevyScalingMode::elicit` — `src/primitives/bevy_types/camera.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:446` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::color::BevyColor::elicit` — `src/primitives/bevy_types/color.rs:447` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::input::BevyKeyCode::elicit` — `src/primitives/bevy_types/input.rs:788` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::input::BevyKeyCode::elicit` — `src/primitives/bevy_types/input.rs:789` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::input::BevyMouseButton::elicit` — `src/primitives/bevy_types/input.rs:963` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::input::BevyMouseButton::elicit` — `src/primitives/bevy_types/input.rs:964` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::input::BevyGamepadButton::elicit` — `src/primitives/bevy_types/input.rs:1225` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::input::BevyGamepadButton::elicit` — `src/primitives/bevy_types/input.rs:1226` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::input::BevyGamepadAxis::elicit` — `src/primitives/bevy_types/input.rs:1414` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::input::BevyGamepadAxis::elicit` — `src/primitives/bevy_types/input.rs:1415` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::picking::PickingInteraction::elicit` — `src/primitives/bevy_types/picking.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::picking::PickingInteraction::elicit` — `src/primitives/bevy_types/picking.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::render_enums::BevyAlphaMode::elicit` — `src/primitives/bevy_types/render_enums.rs:164` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::render_enums::BevyAlphaMode::elicit` — `src/primitives/bevy_types/render_enums.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::render_enums::BevyTonemapping::elicit` — `src/primitives/bevy_types/render_enums.rs:438` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::render_enums::BevyTonemapping::elicit` — `src/primitives/bevy_types/render_enums.rs:439` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::render_enums::render_primitives::Face::elicit` — `src/primitives/bevy_types/render_enums.rs:596` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::render_enums::render_primitives::Face::elicit` — `src/primitives/bevy_types/render_enums.rs:597` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::render_enums::render_primitives::FrontFace::elicit` — `src/primitives/bevy_types/render_enums.rs:694` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::render_enums::render_primitives::FrontFace::elicit` — `src/primitives/bevy_types/render_enums.rs:695` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::render_enums::render_primitives::PrimitiveTopology::elicit` — `src/primitives/bevy_types/render_enums.rs:807` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::render_enums::render_primitives::PrimitiveTopology::elicit` — `src/primitives/bevy_types/render_enums.rs:808` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::sprite::SpriteScalingMode::elicit` — `src/primitives/bevy_types/sprite.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::sprite::SpriteScalingMode::elicit` — `src/primitives/bevy_types/sprite.rs:72` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::text::BevyFontSize::elicit` — `src/primitives/bevy_types/text.rs:504` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::text::BevyFontSize::elicit` — `src/primitives/bevy_types/text.rs:505` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::text::BevyFontStyle::elicit` — `src/primitives/bevy_types/text.rs:669` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::text::BevyFontStyle::elicit` — `src/primitives/bevy_types/text.rs:670` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::time::TimerMode::elicit` — `src/primitives/bevy_types/time.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::time::TimerMode::elicit` — `src/primitives/bevy_types/time.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:581` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::ui::BevyVal::elicit` — `src/primitives/bevy_types/ui.rs:582` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::ui::BevyMinTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1301` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::ui::BevyMinTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1302` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::ui::BevyMaxTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1584` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::ui::BevyMaxTrackSizingFunction::elicit` — `src/primitives/bevy_types/ui.rs:1585` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::ui::BevyGridTrackRepetition::elicit` — `src/primitives/bevy_types/ui.rs:1788` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::ui::BevyGridTrackRepetition::elicit` — `src/primitives/bevy_types/ui.rs:1789` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::window::BevyMonitorSelection::elicit` — `src/primitives/bevy_types/window.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::window::BevyMonitorSelection::elicit` — `src/primitives/bevy_types/window.rs:224` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::bevy_types::window::BevyWindowMode::elicit` — `src/primitives/bevy_types/window.rs:374` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::bevy_types::window::BevyWindowMode::elicit` — `src/primitives/bevy_types/window.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::char::char::elicit` — `src/primitives/char.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::char::char::elicit` — `src/primitives/char.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::arg::Arg::elicit` — `src/primitives/clap_types/arg.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::arg::Arg::elicit` — `src/primitives/clap_types/arg.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::arg::Arg::elicit` — `src/primitives/clap_types/arg.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::arg::Arg::elicit` — `src/primitives/clap_types/arg.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::arg_action::ArgAction::elicit` — `src/primitives/clap_types/arg_action.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::arg_action::ArgAction::elicit` — `src/primitives/clap_types/arg_action.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::arg_group::ArgGroup::elicit` — `src/primitives/clap_types/arg_group.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::arg_group::ArgGroup::elicit` — `src/primitives/clap_types/arg_group.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::arg_group::ArgGroup::elicit` — `src/primitives/clap_types/arg_group.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::arg_group::ArgGroup::elicit` — `src/primitives/clap_types/arg_group.rs:46` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::color_choice::ColorChoice::elicit` — `src/primitives/clap_types/color_choice.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::color_choice::ColorChoice::elicit` — `src/primitives/clap_types/color_choice.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:36` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:48` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::command::Command::elicit` — `src/primitives/clap_types/command.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::error_kind::ErrorKind::elicit` — `src/primitives/clap_types/error_kind.rs:104` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::error_kind::ErrorKind::elicit` — `src/primitives/clap_types/error_kind.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::id::Id::elicit` — `src/primitives/clap_types/id.rs:30` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::id::Id::elicit` — `src/primitives/clap_types/id.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::possible_value::PossibleValue::elicit` — `src/primitives/clap_types/possible_value.rs:31` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::possible_value::PossibleValue::elicit` — `src/primitives/clap_types/possible_value.rs:32` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::possible_value::PossibleValue::elicit` — `src/primitives/clap_types/possible_value.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::possible_value::PossibleValue::elicit` — `src/primitives/clap_types/possible_value.rs:43` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::value_hint::ValueHint::elicit` — `src/primitives/clap_types/value_hint.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::value_hint::ValueHint::elicit` — `src/primitives/clap_types/value_hint.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::value_range::ValueRange::elicit` — `src/primitives/clap_types/value_range.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::value_range::ValueRange::elicit` — `src/primitives/clap_types/value_range.rs:35` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::clap_types::value_source::ValueSource::elicit` — `src/primitives/clap_types/value_source.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::clap_types::value_source::ValueSource::elicit` — `src/primitives/clap_types/value_source.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::csv_types::error_kind::CsvErrorKind::elicit` — `src/primitives/csv_types/error_kind.rs:143` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::csv_types::error_kind::CsvErrorKind::elicit` — `src/primitives/csv_types/error_kind.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::csv_types::quote_style::CsvQuoteStyle::elicit` — `src/primitives/csv_types/quote_style.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::csv_types::quote_style::CsvQuoteStyle::elicit` — `src/primitives/csv_types/quote_style.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::csv_types::terminator::CsvTerminator::elicit` — `src/primitives/csv_types/terminator.rs:94` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::csv_types::terminator::CsvTerminator::elicit` — `src/primitives/csv_types/terminator.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::csv_types::trim::CsvTrim::elicit` — `src/primitives/csv_types/trim.rs:105` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::csv_types::trim::CsvTrim::elicit` — `src/primitives/csv_types/trim.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::duration::DurationGenerationMode::elicit` — `src/primitives/duration.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::duration::DurationGenerationMode::elicit` — `src/primitives/duration.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::align::Align::elicit` — `src/primitives/egui_types/align.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::align::Align::elicit` — `src/primitives/egui_types/align.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::cursor_icon::CursorIcon::elicit` — `src/primitives/egui_types/cursor_icon.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::cursor_icon::CursorIcon::elicit` — `src/primitives/egui_types/cursor_icon.rs:92` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::direction::Direction::elicit` — `src/primitives/egui_types/direction.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::direction::Direction::elicit` — `src/primitives/egui_types/direction.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::font_family::FontFamily::elicit` — `src/primitives/egui_types/font_family.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::font_family::FontFamily::elicit` — `src/primitives/egui_types/font_family.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::key::Key::elicit` — `src/primitives/egui_types/key.rs:156` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::key::Key::elicit` — `src/primitives/egui_types/key.rs:157` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::order::Order::elicit` — `src/primitives/egui_types/order.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::order::Order::elicit` — `src/primitives/egui_types/order.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::pointer_button::PointerButton::elicit` — `src/primitives/egui_types/pointer_button.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::pointer_button::PointerButton::elicit` — `src/primitives/egui_types/pointer_button.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::text_style::TextStyle::elicit` — `src/primitives/egui_types/text_style.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::text_style::TextStyle::elicit` — `src/primitives/egui_types/text_style.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::text_wrap_mode::TextWrapMode::elicit` — `src/primitives/egui_types/text_wrap_mode.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::text_wrap_mode::TextWrapMode::elicit` — `src/primitives/egui_types/text_wrap_mode.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::texture_filter::TextureFilter::elicit` — `src/primitives/egui_types/texture_filter.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::texture_filter::TextureFilter::elicit` — `src/primitives/egui_types/texture_filter.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::texture_wrap_mode::TextureWrapMode::elicit` — `src/primitives/egui_types/texture_wrap_mode.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::texture_wrap_mode::TextureWrapMode::elicit` — `src/primitives/egui_types/texture_wrap_mode.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::theme::Theme::elicit` — `src/primitives/egui_types/theme.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::theme::Theme::elicit` — `src/primitives/egui_types/theme.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::theme_preference::ThemePreference::elicit` — `src/primitives/egui_types/theme_preference.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::theme_preference::ThemePreference::elicit` — `src/primitives/egui_types/theme_preference.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::touch_phase::TouchPhase::elicit` — `src/primitives/egui_types/touch_phase.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::touch_phase::TouchPhase::elicit` — `src/primitives/egui_types/touch_phase.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::ui_kind::UiKind::elicit` — `src/primitives/egui_types/ui_kind.rs:100` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::ui_kind::UiKind::elicit` — `src/primitives/egui_types/ui_kind.rs:101` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::egui_types::widget_type::WidgetType::elicit` — `src/primitives/egui_types/widget_type.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::egui_types::widget_type::WidgetType::elicit` — `src/primitives/egui_types/widget_type.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::errors::IoErrorGenerationMode::elicit` — `src/primitives/errors.rs:164` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::errors::IoErrorGenerationMode::elicit` — `src/primitives/errors.rs:165` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::errors::json_error::JsonErrorGenerationMode::elicit` — `src/primitives/errors.rs:368` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::errors::json_error::JsonErrorGenerationMode::elicit` — `src/primitives/errors.rs:369` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::geo_types::geometry::GeoGeometry::elicit` — `src/primitives/geo_types/geometry.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::geojson_types::geojson::GeoJson::elicit` — `src/primitives/geojson_types/geojson.rs:70` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::geojson_types::geojson::GeoJson::elicit` — `src/primitives/geojson_types/geojson.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::geojson_types::geometry_value::GeometryValue::elicit` — `src/primitives/geojson_types/geometry_value.rs:103` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::geojson_types::helpers::confirm` — `src/primitives/geojson_types/helpers.rs:16` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::geojson_types::id::GeoJsonId::elicit` — `src/primitives/geojson_types/id.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::geojson_types::id::GeoJsonId::elicit` — `src/primitives/geojson_types/id.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::georaster_types::color_type::ColorType::elicit` — `src/primitives/georaster_types/color_type.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::georaster_types::color_type::ColorType::elicit` — `src/primitives/georaster_types/color_type.rs:88` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::georaster_types::photometric_interpretation::PhotometricInterpretation::elicit` — `src/primitives/georaster_types/photometric_interpretation.rs:73` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::georaster_types::photometric_interpretation::PhotometricInterpretation::elicit` — `src/primitives/georaster_types/photometric_interpretation.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::georaster_types::planar_configuration::PlanarConfiguration::elicit` — `src/primitives/georaster_types/planar_configuration.rs:49` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::georaster_types::planar_configuration::PlanarConfiguration::elicit` — `src/primitives/georaster_types/planar_configuration.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::georaster_types::raster_value::RasterValue::elicit` — `src/primitives/georaster_types/raster_value.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::http::header_map::HeaderMap::elicit` — `src/primitives/http/header_map.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::http::header_map::HeaderMap::elicit` — `src/primitives/http/header_map.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::http::header_name::HeaderName::elicit` — `src/primitives/http/header_name.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::http::header_name::HeaderName::elicit` — `src/primitives/http/header_name.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::http::header_value::HeaderValue::elicit` — `src/primitives/http/header_value.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::http::header_value::HeaderValue::elicit` — `src/primitives/http/header_value.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::http::http_error::elicit_error_variant` — `src/primitives/http/http_error.rs:286` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::http::method::Method::elicit` — `src/primitives/http/method.rs:81` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::http::method::Method::elicit` — `src/primitives/http/method.rs:82` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::http::status_code::StatusCodeValid::elicit` — `src/primitives/http/status_code.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::http::status_code::StatusCodeValid::elicit` — `src/primitives/http/status_code.rs:99` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_integer(…)`
- [ ] `primitives::http::tls_version::Version::elicit` — `src/primitives/http/tls_version.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::http::tls_version::Version::elicit` — `src/primitives/http/tls_version.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::http::version::Version::elicit` — `src/primitives/http/version.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::http::version::Version::elicit` — `src/primitives/http/version.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::leptos_types::axum_ssr::LeptosClientMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:314` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::leptos_types::axum_ssr::LeptosClientMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:314` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::leptos_types::axum_ssr::LeptosAxumMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:401` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::leptos_types::axum_ssr::LeptosAxumMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:401` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::leptos_types::axum_ssr::LeptosDisplayMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:488` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::leptos_types::axum_ssr::LeptosDisplayMode::elicit` — `src/primitives/leptos_types/axum_ssr.rs:488` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::leptos_types::enums::LeptosMode::elicit` — `src/primitives/leptos_types/enums.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::leptos_types::enums::LeptosMode::elicit` — `src/primitives/leptos_types/enums.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::leptos_types::enums::LeptosHtmlTag::elicit` — `src/primitives/leptos_types/enums.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::leptos_types::enums::LeptosHtmlTag::elicit` — `src/primitives/leptos_types/enums.rs:288` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::polars_types::enums::PolarsJoinType::elicit` — `src/primitives/polars_types/enums.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::polars_types::enums::PolarsJoinType::elicit` — `src/primitives/polars_types/enums.rs:208` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::polars_types::enums::PolarsDType::elicit` — `src/primitives/polars_types/enums.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::polars_types::enums::PolarsDType::elicit` — `src/primitives/polars_types/enums.rs:319` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:475` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::polars_types::enums::PolarsPipelineOp::elicit` — `src/primitives/polars_types/enums.rs:475` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::ratatui_types::alignment::Alignment::elicit` — `src/primitives/ratatui_types/alignment.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::ratatui_types::alignment::Alignment::elicit` — `src/primitives/ratatui_types/alignment.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::ratatui_types::border_type::BorderType::elicit` — `src/primitives/ratatui_types/border_type.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::ratatui_types::border_type::BorderType::elicit` — `src/primitives/ratatui_types/border_type.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:74` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:86` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:109` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::ratatui_types::direction::Direction::elicit` — `src/primitives/ratatui_types/direction.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::ratatui_types::direction::Direction::elicit` — `src/primitives/ratatui_types/direction.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::ratatui_types::trenchcoats::Borders::elicit` — `src/primitives/ratatui_types/trenchcoats.rs:129` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::ratatui_types::trenchcoats::Borders::elicit` — `src/primitives/ratatui_types/trenchcoats.rs:130` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::ratatui_types::trenchcoats::ScrollbarOrientation::elicit` — `src/primitives/ratatui_types/trenchcoats.rs:307` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::ratatui_types::trenchcoats::ScrollbarOrientation::elicit` — `src/primitives/ratatui_types/trenchcoats.rs:308` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::any_query_result::AnyQueryResult::elicit` — `src/primitives/sqlx_types/any_query_result.rs:33` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::any_query_result::AnyQueryResult::elicit` — `src/primitives/sqlx_types/any_query_result.rs:34` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::any_query_result::AnyQueryResult::elicit` — `src/primitives/sqlx_types/any_query_result.rs:44` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::any_query_result::AnyQueryResult::elicit` — `src/primitives/sqlx_types/any_query_result.rs:45` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::column_descriptor::ColumnDescriptor::elicit` — `src/primitives/sqlx_types/column_descriptor.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::column_descriptor::ColumnDescriptor::elicit` — `src/primitives/sqlx_types/column_descriptor.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::column_descriptor::ColumnDescriptor::elicit` — `src/primitives/sqlx_types/column_descriptor.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::column_descriptor::ColumnDescriptor::elicit` — `src/primitives/sqlx_types/column_descriptor.rs:80` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::column_value::ColumnValue::elicit` — `src/primitives/sqlx_types/column_value.rs:149` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::column_value::ColumnValue::elicit` — `src/primitives/sqlx_types/column_value.rs:150` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::driver_kind::DriverKind::elicit` — `src/primitives/sqlx_types/driver_kind.rs:112` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::driver_kind::DriverKind::elicit` — `src/primitives/sqlx_types/driver_kind.rs:113` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::error_kind::ErrorKind::elicit` — `src/primitives/sqlx_types/error_kind.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::error_kind::ErrorKind::elicit` — `src/primitives/sqlx_types/error_kind.rs:69` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::row_data::ColumnEntry::elicit` — `src/primitives/sqlx_types/row_data.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::row_data::ColumnEntry::elicit` — `src/primitives/sqlx_types/row_data.rs:98` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::row_data::RowData::elicit` — `src/primitives/sqlx_types/row_data.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::row_data::RowData::elicit` — `src/primitives/sqlx_types/row_data.rs:170` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::sql_type_kind::SqlTypeKind::elicit` — `src/primitives/sqlx_types/sql_type_kind.rs:183` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::sql_type_kind::SqlTypeKind::elicit` — `src/primitives/sqlx_types/sql_type_kind.rs:184` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::sqlx_types::type_info_kind::AnyTypeInfoKind::elicit` — `src/primitives/sqlx_types/type_info_kind.rs:84` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::sqlx_types::type_info_kind::AnyTypeInfoKind::elicit` — `src/primitives/sqlx_types/type_info_kind.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::systemtime::SystemTimeGenerationMode::elicit` — `src/primitives/systemtime.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::systemtime::SystemTimeGenerationMode::elicit` — `src/primitives/systemtime.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:230` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::toml_types::datetime::TomlDatetime::elicit` — `src/primitives/toml_types/datetime.rs:231` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::toml_types::offset::TomlOffset::elicit` — `src/primitives/toml_types/offset.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::toml_types::offset::TomlOffset::elicit` — `src/primitives/toml_types/offset.rs:111` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::toml_types::value::elicit_toml_value_inner` — `src/primitives/toml_types/value.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::url::SyntaxViolation::elicit` — `src/primitives/url.rs:144` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::url::SyntaxViolation::elicit` — `src/primitives/url.rs:145` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::uuid::UuidGenerationMode::elicit` — `src/primitives/uuid.rs:106` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::uuid::UuidGenerationMode::elicit` — `src/primitives/uuid.rs:107` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::winit_types::cursor_icon::CursorIcon::elicit` — `src/primitives/winit_types/cursor_icon.rs:95` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::winit_types::cursor_icon::CursorIcon::elicit` — `src/primitives/winit_types/cursor_icon.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::winit_types::element_state::ElementState::elicit` — `src/primitives/winit_types/element_state.rs:55` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::winit_types::element_state::ElementState::elicit` — `src/primitives/winit_types/element_state.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::winit_types::key_code::KeyCode::elicit` — `src/primitives/winit_types/key_code.rs:266` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::winit_types::key_code::KeyCode::elicit` — `src/primitives/winit_types/key_code.rs:267` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::winit_types::mouse_button::MouseButton::elicit` — `src/primitives/winit_types/mouse_button.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::winit_types::mouse_button::MouseButton::elicit` — `src/primitives/winit_types/mouse_button.rs:65` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::winit_types::theme::Theme::elicit` — `src/primitives/winit_types/theme.rs:52` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::winit_types::theme::Theme::elicit` — `src/primitives/winit_types/theme.rs:53` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::winit_types::touch_phase::TouchPhase::elicit` — `src/primitives/winit_types/touch_phase.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::winit_types::touch_phase::TouchPhase::elicit` — `src/primitives/winit_types/touch_phase.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::winit_types::window_level::WindowLevel::elicit` — `src/primitives/winit_types/window_level.rs:60` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::winit_types::window_level::WindowLevel::elicit` — `src/primitives/winit_types/window_level.rs:61` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::wkb_types::dimension::WkbDimension::elicit` — `src/primitives/wkb_types/dimension.rs:102` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::wkb_types::dimension::WkbDimension::elicit` — `src/primitives/wkb_types/dimension.rs:103` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::wkb_types::endianness::WkbEndianness::elicit` — `src/primitives/wkb_types/endianness.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::wkb_types::endianness::WkbEndianness::elicit` — `src/primitives/wkb_types/endianness.rs:88` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::wkb_types::geometry_type::WkbGeometryType::elicit` — `src/primitives/wkb_types/geometry_type.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::wkb_types::geometry_type::WkbGeometryType::elicit` — `src/primitives/wkb_types/geometry_type.rs:132` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:159` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `primitives::wkt_types::wkt_geom::WktGeom::elicit` — `src/primitives/wkt_types/wkt_geom.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `value_impl::JsonType::elicit` — `src/value_impl.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `value_impl::JsonType::elicit` — `src/value_impl.rs:88` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `value_impl::elicit_number` — `src/value_impl.rs:199` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `value_impl::elicit_number` — `src/value_impl.rs:200` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`
- [ ] `value_impl::elicit_array` — `src/value_impl.rs:240` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `value_impl::elicit_array` — `src/value_impl.rs:241` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_bool(…)`
- [ ] `value_impl::elicit_object` — `src/value_impl.rs:285` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `value_impl::elicit_object` — `src/value_impl.rs:286` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_bool(…)`
- [ ] `value_impl::elicit_object` — `src/value_impl.rs:303` — `ERROR-SITE-QUESTION-MARK` — source `mcp::extract_value(…)`
- [ ] `value_impl::elicit_object` — `src/value_impl.rs:304` — `ERROR-SITE-QUESTION-MARK` — source `mcp::parse_string(…)`

#### `proof_crate_gen`

- [ ] `cli::handle_generate` — `src/cli/mod.rs:709` — `ERROR-SITE-QUESTION-MARK` — source `proof_crate_gen::generate_proof_crate(…)`

#### `prove`

- [ ] `cli::execute` — `src/cli/mod.rs:375` — `ERROR-SITE-QUESTION-MARK` — source `prove::ProveConfig::resolve(…)`

#### `reqwest`

- [ ] `primitives::http::error::build_status_error` — `src/primitives/http/error.rs:22` — `ERROR-SITE-MATCH-ERR` — source `reqwest::Response::from(…).error_for_status(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::http` — `src/primitives/http/proxy.rs:437` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Proxy::http(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::https` — `src/primitives/http/proxy.rs:444` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Proxy::https(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::all` — `src/primitives/http/proxy.rs:451` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Proxy::all(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::build_raw` — `src/primitives/http/proxy.rs:475` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Proxy::http(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::build_raw` — `src/primitives/http/proxy.rs:476` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Proxy::https(…)`
- [ ] `primitives::http::proxy::ReqwestProxy::build_raw` — `src/primitives/http/proxy.rs:477` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Proxy::all(…)`
- [ ] `primitives::http::redirect::deserialize_status_code` — `src/primitives/http/redirect.rs:371` — `ERROR-SITE-MAP-ERR` — source `reqwest::StatusCode::from_u16(…)`
- [ ] `primitives::http::tls::ReqwestCertificate::from_der` — `src/primitives/http/tls.rs:199` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Certificate::from_der(…)`
- [ ] `primitives::http::tls::ReqwestCertificate::from_pem` — `src/primitives/http/tls.rs:212` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Certificate::from_pem(…)`
- [ ] `primitives::http::tls::ReqwestCertificate::build_raw` — `src/primitives/http/tls.rs:230` — `ERROR-SITE-MAP-ERR` — source `reqwest::Certificate::from_der(…)`
- [ ] `primitives::http::tls::ReqwestCertificate::build_raw` — `src/primitives/http/tls.rs:232` — `ERROR-SITE-MAP-ERR` — source `reqwest::Certificate::from_pem(…)`
- [ ] `primitives::http::tls::ReqwestIdentity::from_pem` — `src/primitives/http/tls.rs:406` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::Identity::from_pem(…)`
- [ ] `primitives::http::tls::ReqwestIdentity::build_raw` — `src/primitives/http/tls.rs:420` — `ERROR-SITE-MAP-ERR` — source `reqwest::Identity::from_pem(…)`
- [ ] `primitives::http::tls::ReqwestCertificateRevocationList::from_pem` — `src/primitives/http/tls.rs:770` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::tls::CertificateRevocationList::from_pem(…)`
- [ ] `primitives::http::tls::ReqwestCertificateRevocationList::from_pem_bundle` — `src/primitives/http/tls.rs:782` — `ERROR-SITE-QUESTION-MARK` — source `reqwest::tls::CertificateRevocationList::from_pem_bundle(…)`
- [ ] `primitives::http::tls::ReqwestCertificateRevocationList::build_raw` — `src/primitives/http/tls.rs:797` — `ERROR-SITE-MAP-ERR` — source `reqwest::tls::CertificateRevocationList::from_pem(…)`
- [ ] `primitives::http::tls::ReqwestCertificateRevocationList::build_raw` — `src/primitives/http/tls.rs:800` — `ERROR-SITE-MAP-ERR` — source `reqwest::tls::CertificateRevocationList::from_pem_bundle(…)`
- [ ] `verification::types::http::status_code::StatusCodeValid::new` — `src/verification/types/http/status_code.rs:34` — `ERROR-SITE-MAP-ERR` — source `reqwest::StatusCode::from_u16(…).map(…)`

#### `serde`

- [ ] `datetime_chrono::OutOfRangeWrap::deserialize` — `src/datetime_chrono.rs:3399` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::Deserialize::deserialize(…)`
- [ ] `datetime_chrono::OutOfRangeErrorWrap::deserialize` — `src/datetime_chrono.rs:3603` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::Deserialize::deserialize(…)`
- [ ] `datetime_chrono::ParseMonthErrorWrap::deserialize` — `src/datetime_chrono.rs:4154` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::Deserialize::deserialize(…)`
- [ ] `datetime_chrono::ParseWeekdayErrorWrap::deserialize` — `src/datetime_chrono.rs:4363` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::Deserialize::deserialize(…)`
- [ ] `datetime_chrono::InternalNumericWrap::deserialize` — `src/datetime_chrono.rs:4587` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::Deserialize::deserialize(…)`
- [ ] `primitives::http::redirect::deserialize_status_code` — `src/primitives/http/redirect.rs:370` — `ERROR-SITE-QUESTION-MARK` — source `serde::Deserialize::deserialize(…)`
- [ ] `verification::types::datetimes::ConversionRangeWrap::deserialize` — `src/verification/types/datetimes.rs:1494` — `ERROR-SITE-QUESTION-MARK` — source `serde::de::Deserialize::deserialize(…)`
- [ ] `verification::types::datetimes::ComponentRangeWrap::deserialize` — `src/verification/types/datetimes.rs:1594` — `ERROR-SITE-QUESTION-MARK` — source `serde::Deserialize::deserialize(…)`

#### `serde_json`

- [ ] `cli::prove::find_package_dir` — `src/cli/prove.rs:583` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::from_slice(…).context(…)`
- [ ] `dynamic::DynamicToolRegistry::register_convert` — `src/dynamic/mod.rs:239` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `dynamic::DynamicToolRegistry::register_convert` — `src/dynamic/mod.rs:242` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_value(…)`
- [ ] `dynamic::DynamicToolRegistry::register_convert` — `src/dynamic/mod.rs:245` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `dynamic::DynamicToolRegistry::register_convert` — `src/dynamic/mod.rs:251` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string(…)`
- [ ] `elicit_json::T::elicit_json` — `src/elicit_json.rs:57` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_string_pretty(…)`
- [ ] `elicit_json::T::elicit_json` — `src/elicit_json.rs:78` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_str(…)`
- [ ] `plugin::descriptor::make_descriptor` — `src/plugin/descriptor.rs:159` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_value(…)`
- [ ] `plugin::descriptor::make_descriptor_ctx` — `src/plugin/descriptor.rs:229` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_value(…)`
- [ ] `primitives::geojson_types::id::GeoJsonId::elicit` — `src/primitives/geojson_types/id.rs:69` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `primitives::tower_types::builder_types::TowerLayerKind::elicit` — `src/primitives/tower_types/builder_types.rs:140` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_str(…)`
- [ ] `type_graph::plugin::TypeGraphPlugin::call_tool` — `src/type_graph/plugin.rs:307` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `type_graph::plugin::TypeGraphPlugin::call_tool` — `src/type_graph/plugin.rs:314` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `type_spec::type_spec_plugin::TypeSpecPlugin::call_tool` — `src/type_spec/type_spec_plugin.rs:219` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `type_spec::type_spec_plugin::TypeSpecPlugin::call_tool` — `src/type_spec/type_spec_plugin.rs:226` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`
- [ ] `verification::creusot_runner::parse_proof_goals` — `src/verification/creusot_runner.rs:609` — `ERROR-SITE-MATCH-ERR` — source `serde_json::from_str(…)`
- [ ] `verification::types::strings::StringDefault::elicit` — `src/verification/types/strings.rs:302` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::from_value(…)`
- [ ] `verification::verus_runner::parse_verus_json_for_proof` — `src/verification/verus_runner.rs:680` — `ERROR-SITE-QUESTION-MARK` — source `serde_json::from_str(…).context(…)`

#### `std`

- [ ] `cli::generate::foundation_gen::scan_elicit_types` — `src/cli/generate/foundation_gen.rs:84` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:315` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::remove_file(…).with_context(…)`
- [ ] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:322` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…).with_context(…)`
- [ ] `cli::generate::proof_crate_gen::patch_module_tree_kani_reexports` — `src/cli/generate/proof_crate_gen.rs:364` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…).with_context(…)`
- [ ] `cli::generate::proof_crate_gen::find_elicitation_paths` — `src/cli/generate/proof_crate_gen.rs:583` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::generate::proof_crate_gen::read_existing_elicitation_dep` — `src/cli/generate/proof_crate_gen.rs:661` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…).ok(…)`
- [ ] `cli::generate::proof_crate_gen::read_workspace_dep_names` — `src/cli/generate/proof_crate_gen.rs:684` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::generate::proof_crate_gen::read_workspace_package_fields` — `src/cli/generate/proof_crate_gen.rs:704` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::generate::proof_crate_gen::read_crate_version` — `src/cli/generate/proof_crate_gen.rs:723` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_to_string(…).ok(…)`
- [ ] `cli::generate::proof_crate_gen::write_why3find_json` — `src/cli/generate/proof_crate_gen.rs:782` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…).with_context(…)`
- [ ] `cli::generate::proof_crate_gen::write_readme_if_absent` — `src/cli/generate/proof_crate_gen.rs:803` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…).with_context(…)`
- [ ] `cli::generate::proof_crate_gen::collect_extra_deps` — `src/cli/generate/proof_crate_gen.rs:882` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::generate::proof_crate_gen::read_kani_skip_features` — `src/cli/generate/proof_crate_gen.rs:936` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::generate::proof_crate_gen::read_default_features` — `src/cli/generate/proof_crate_gen.rs:962` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::generate::proof_crate_gen::write_file` — `src/cli/generate/proof_crate_gen.rs:1066` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…).with_context(…)`
- [ ] `cli::generate::proof_crate_gen::write_file` — `src/cli/generate/proof_crate_gen.rs:1068` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…).with_context(…)`
- [ ] `cli::generate::scanner::scan_vsms` — `src/cli/generate/scanner.rs:265` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::generate::type_resolver::TypeResolver::build` — `src/cli/generate/type_resolver.rs:72` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `cli::handle_creusot` — `src/cli/mod.rs:420` — `ERROR-SITE-QUESTION-MARK` — source `std::env::current_dir(…)`
- [ ] `cli::handle_graph` — `src/cli/mod.rs:598` — `ERROR-SITE-MAP-ERR` — source `std::fs::File::create(…)`
- [ ] `cli::handle_generate::emit_content` — `src/cli/mod.rs:749` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `cli::handle_generate::emit_content` — `src/cli/mod.rs:751` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `cli::handle_generate::emit_content` — `src/cli/mod.rs:775` — `ERROR-SITE-QUESTION-MARK` — source `std::io::stdout(…).write_all(…)`
- [ ] `cli::prove::write_csv_header` — `src/cli/prove.rs:648` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `cli::prove::append_csv_row` — `src/cli/prove.rs:668` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `cli::prove::log_command_context` — `src/cli/prove.rs:1044` — `ERROR-SITE-QUESTION-MARK` — source `std::env::current_dir(…).context(…)`
- [ ] `cli::prove::log_command_context` — `src/cli/prove.rs:1064` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `cli::prove::log_command_context` — `src/cli/prove.rs:1065` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `cli::prove::log_command_context` — `src/cli/prove.rs:1067` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `cli::prove::log_command_context` — `src/cli/prove.rs:1069` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `cli::prove::log_command_context` — `src/cli/prove.rs:1071` — `ERROR-SITE-QUESTION-MARK` — source `writeln!(…)`
- [ ] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:616` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::create_dir_all(…)`
- [ ] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:620` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `emit_code::BinaryScaffold::emit_to_disk` — `src/emit_code.rs:623` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::write(…)`
- [ ] `emit_code::compile` — `src/emit_code.rs:636` — `ERROR-SITE-MAP-ERR` — source `std::process::Command::new(…).args(…).current_dir(…).output(…)`
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:216` — `ERROR-SITE-QUESTION-MARK` — source `std::env::var(…).ok(…).map(…).or_else(…)`
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_dir(…).ok(…)`
- [ ] `verification::creusot_runner::creusot_lib_path` — `src/verification/creusot_runner.rs:223` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::read_dir(…).ok(…)?.find_map(…)`
- [ ] `verification::creusot_runner::parse_proof_goals` — `src/verification/creusot_runner.rs:572` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_dir(…)`
- [ ] `verification::creusot_runner::parse_proof_goals` — `src/verification/creusot_runner.rs:601` — `ERROR-SITE-MATCH-ERR` — source `std::fs::read_to_string(…)`
- [ ] `verification::creusot_runner::run_all_modules_prove` — `src/verification/creusot_runner.rs:791` — `ERROR-SITE-QUESTION-MARK` — source `std::fs::OpenOptions::new(…).create(…).append(…).open(…).with_context(…)`

#### `syn`

- [ ] `cli::generate::foundation_gen::scan_elicit_types` — `src/cli/generate/foundation_gen.rs:91` — `ERROR-SITE-MATCH-ERR` — source `syn::parse_str(…)`
- [ ] `cli::generate::proof_crate_gen::collect_extra_deps` — `src/cli/generate/proof_crate_gen.rs:886` — `ERROR-SITE-MATCH-ERR` — source `syn::parse_file(…)`
- [ ] `cli::generate::scanner::scan_vsms` — `src/cli/generate/scanner.rs:272` — `ERROR-SITE-MATCH-ERR` — source `syn::parse_str(…)`
- [ ] `cli::generate::type_resolver::TypeResolver::build` — `src/cli/generate/type_resolver.rs:76` — `ERROR-SITE-MATCH-ERR` — source `syn::parse_file(…)`
- [ ] `emit_code::BinaryScaffold::to_source` — `src/emit_code.rs:554` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`

#### `time`

- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:582` — `ERROR-SITE-MAP-ERR` — source `time::Date::from_calendar_date(…)`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:584` — `ERROR-SITE-MAP-ERR` — source `time::Month::try_from(…)`
- [ ] `datetime_time::OffsetDateTime::elicit` — `src/datetime_time.rs:597` — `ERROR-SITE-MAP-ERR` — source `time::Time::from_hms(…)`
- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:687` — `ERROR-SITE-MAP-ERR` — source `time::Date::from_calendar_date(…)`
- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:689` — `ERROR-SITE-MAP-ERR` — source `time::Month::try_from(…)`
- [ ] `datetime_time::PrimitiveDateTime::elicit` — `src/datetime_time.rs:702` — `ERROR-SITE-MAP-ERR` — source `time::Time::from_hms(…)`
- [ ] `datetime_time::Date::elicit` — `src/datetime_time.rs:846` — `ERROR-SITE-MAP-ERR` — source `time::Month::try_from(…)`
- [ ] `datetime_time::UtcDateTime::elicit` — `src/datetime_time.rs:1221` — `ERROR-SITE-MAP-ERR` — source `time::Date::from_calendar_date(…)`
- [ ] `datetime_time::UtcDateTime::elicit` — `src/datetime_time.rs:1223` — `ERROR-SITE-MAP-ERR` — source `time::Month::try_from(…)`
- [ ] `datetime_time::UtcDateTime::elicit` — `src/datetime_time.rs:1232` — `ERROR-SITE-MAP-ERR` — source `time::Time::from_hms(…)`

#### `u16`

- [ ] `primitives::http::status_code::StatusCodeValid::elicit` — `src/primitives/http/status_code.rs:100` — `ERROR-SITE-MAP-ERR` — source `u16::try_from(…)`

#### `u8`

- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:93` — `ERROR-SITE-MAP-ERR` — source `u8::from_str_radix(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:95` — `ERROR-SITE-MAP-ERR` — source `u8::from_str_radix(…)`
- [ ] `primitives::ratatui_types::color::Color::elicit` — `src/primitives/ratatui_types/color.rs:97` — `ERROR-SITE-MAP-ERR` — source `u8::from_str_radix(…)`

#### `url`

- [ ] `verification::types::urls::UrlValid::elicit` — `src/verification/types/urls.rs:520` — `ERROR-SITE-MAP-ERR` — source `url::Url::parse(…)`

#### `verus_gen`

- [ ] `cli::generate::proof_crate_gen::write_verus_files` — `src/cli/generate/proof_crate_gen.rs:231` — `ERROR-SITE-MAP-ERR` — source `verus_gen::generate_verus_file(…)`
- [ ] `cli::handle_generate` — `src/cli/mod.rs:841` — `ERROR-SITE-MAP-ERR` — source `verus_gen::generate_verus_file(…)`

#### `verus_runner`

- [ ] `cli::run_verus_proofs` — `src/cli/mod.rs:495` — `ERROR-SITE-QUESTION-MARK` — source `verus_runner::run_all_proofs(…)`
- [ ] `cli::show_verus_summary` — `src/cli/mod.rs:503` — `ERROR-SITE-QUESTION-MARK` — source `verus_runner::summarize_results(…)`
- [ ] `cli::show_verus_failed` — `src/cli/mod.rs:522` — `ERROR-SITE-QUESTION-MARK` — source `verus_runner::list_failed_proofs(…)`

#### `wkb`

- [ ] `primitives::wkb_types::wkb_bytes::WkbBytes::new` — `src/primitives/wkb_types/wkb_bytes.rs:19` — `ERROR-SITE-MAP-ERR` — source `wkb::reader::read_wkb(…)`

#### `wkt`

- [ ] `primitives::wkt_types::wkt_string::WktString::elicit` — `src/primitives/wkt_types/wkt_string.rs:34` — `ERROR-SITE-MAP-ERR` — source `wkt::Wkt::from_str(…)`

## `elicitation_creusot`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `ui_types::verify_builder_root_is_zero` — `src/ui_types.rs:367` — `ERROR-SITE-MATCH-ERR` — source `layout.verify_a(…)`

### ERROR-ORIGIN-OTHER

#### `AuthorityBytes`

- [ ] `urlbytes::verify_authority_as_str` — `src/urlbytes.rs:203` — `ERROR-SITE-QUESTION-MARK` — source `AuthorityBytes::from_slice(…)`

#### `BalancedDelimiters`

- [ ] `regexbytes::verify_balanced_as_str` — `src/regexbytes.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `BalancedDelimiters::from_slice(…)`

#### `I8Positive`

- [ ] `mechanisms::verify_mechanism_trenchcoat_preservation` — `src/mechanisms.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `I8Positive::new(…)`
- [ ] `mechanisms::verify_trenchcoat_identity_preservation` — `src/mechanisms.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `I8Positive::new(…)`
- [ ] `serde_boundary::verify_i8_positive_round_trip` — `src/serde_boundary.rs:342` — `ERROR-SITE-QUESTION-MARK` — source `I8Positive::new(…)`

#### `Ipv4Private`

- [ ] `ipaddr_bytes::verify_ipv4_private_get` — `src/ipaddr_bytes.rs:119` — `ERROR-SITE-QUESTION-MARK` — source `Ipv4Private::new(…)`

#### `Ipv4Public`

- [ ] `ipaddr_bytes::verify_ipv4_public_get` — `src/ipaddr_bytes.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `Ipv4Public::new(…)`

#### `Ipv6Private`

- [ ] `ipaddr_bytes::verify_ipv6_private_get` — `src/ipaddr_bytes.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `Ipv6Private::new(…)`

#### `Ipv6Public`

- [ ] `ipaddr_bytes::verify_ipv6_public_get` — `src/ipaddr_bytes.rs:244` — `ERROR-SITE-QUESTION-MARK` — source `Ipv6Public::new(…)`

#### `PathAbsolute`

- [ ] `pathbytes::verify_absolute_get_accessor` — `src/pathbytes.rs:160` — `ERROR-SITE-QUESTION-MARK` — source `PathAbsolute::from_slice(…)`
- [ ] `pathbytes::verify_absolute_as_str` — `src/pathbytes.rs:169` — `ERROR-SITE-QUESTION-MARK` — source `PathAbsolute::from_slice(…)`

#### `PathBytes`

- [ ] `pathbytes::verify_path_as_str_valid` — `src/pathbytes.rs:90` — `ERROR-SITE-QUESTION-MARK` — source `PathBytes::from_slice(…)`

#### `PathNonEmpty`

- [ ] `pathbytes::verify_non_empty_get_accessor` — `src/pathbytes.rs:271` — `ERROR-SITE-QUESTION-MARK` — source `PathNonEmpty::from_slice(…)`
- [ ] `pathbytes::verify_non_empty_as_str` — `src/pathbytes.rs:280` — `ERROR-SITE-QUESTION-MARK` — source `PathNonEmpty::from_slice(…)`

#### `PathRelative`

- [ ] `pathbytes::verify_relative_get_accessor` — `src/pathbytes.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `PathRelative::from_slice(…)`
- [ ] `pathbytes::verify_relative_as_str` — `src/pathbytes.rs:228` — `ERROR-SITE-QUESTION-MARK` — source `PathRelative::from_slice(…)`

#### `RegexBytes`

- [ ] `regexbytes::verify_regex_as_str` — `src/regexbytes.rs:373` — `ERROR-SITE-QUESTION-MARK` — source `RegexBytes::from_slice(…)`

#### `SchemeBytes`

- [ ] `urlbytes::verify_scheme_as_str` — `src/urlbytes.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `SchemeBytes::from_slice(…)`
- [ ] `urlbytes::verify_scheme_is_http` — `src/urlbytes.rs:121` — `ERROR-SITE-QUESTION-MARK` — source `SchemeBytes::from_slice(…)`

#### `UrlAbsoluteBytes`

- [ ] `urlbytes::verify_url_absolute_get` — `src/urlbytes.rs:424` — `ERROR-SITE-QUESTION-MARK` — source `UrlAbsoluteBytes::from_slice(…)`

#### `UrlBytes`

- [ ] `urlbytes::verify_url_as_str` — `src/urlbytes.rs:328` — `ERROR-SITE-QUESTION-MARK` — source `UrlBytes::from_slice(…)`

#### `UrlHttpBytes`

- [ ] `urlbytes::verify_url_http_get` — `src/urlbytes.rs:476` — `ERROR-SITE-QUESTION-MARK` — source `UrlHttpBytes::from_slice(…)`

#### `UrlWithAuthorityBytes`

- [ ] `urlbytes::verify_url_with_authority_get` — `src/urlbytes.rs:382` — `ERROR-SITE-QUESTION-MARK` — source `UrlWithAuthorityBytes::from_slice(…)`

#### `UuidBytes`

- [ ] `uuid_bytes::verify_uuid_bytes_accessor` — `src/uuid_bytes.rs:38` — `ERROR-SITE-QUESTION-MARK` — source `UuidBytes::new(…)`
- [ ] `uuid_bytes::verify_uuid_version_extraction` — `src/uuid_bytes.rs:50` — `ERROR-SITE-QUESTION-MARK` — source `UuidBytes::new(…)`
- [ ] `uuid_bytes::verify_uuid_has_version` — `src/uuid_bytes.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `UuidBytes::new(…)`

#### `UuidV4Bytes`

- [ ] `uuid_bytes::verify_uuid_v4_get` — `src/uuid_bytes.rs:108` — `ERROR-SITE-QUESTION-MARK` — source `UuidV4Bytes::new(…)`
- [ ] `uuid_bytes::verify_uuid_v4_bytes` — `src/uuid_bytes.rs:120` — `ERROR-SITE-QUESTION-MARK` — source `UuidV4Bytes::new(…)`
- [ ] `uuid_bytes::verify_uuid_v4_version` — `src/uuid_bytes.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `UuidV4Bytes::new(…)`

#### `UuidV7Bytes`

- [ ] `uuid_bytes::verify_uuid_v7_get` — `src/uuid_bytes.rs:170` — `ERROR-SITE-QUESTION-MARK` — source `UuidV7Bytes::new(…)`
- [ ] `uuid_bytes::verify_uuid_v7_bytes` — `src/uuid_bytes.rs:182` — `ERROR-SITE-QUESTION-MARK` — source `UuidV7Bytes::new(…)`
- [ ] `uuid_bytes::verify_uuid_v7_version` — `src/uuid_bytes.rs:195` — `ERROR-SITE-QUESTION-MARK` — source `UuidV7Bytes::new(…)`
- [ ] `uuid_bytes::verify_uuid_v7_timestamp` — `src/uuid_bytes.rs:207` — `ERROR-SITE-QUESTION-MARK` — source `UuidV7Bytes::new(…)`

#### `ValidCharClass`

- [ ] `regexbytes::verify_charclass_as_str` — `src/regexbytes.rs:280` — `ERROR-SITE-QUESTION-MARK` — source `ValidCharClass::from_slice(…)`

#### `ValidEscapes`

- [ ] `regexbytes::verify_escapes_as_str` — `src/regexbytes.rs:151` — `ERROR-SITE-QUESTION-MARK` — source `ValidEscapes::from_slice(…)`

#### `ValidQuantifiers`

- [ ] `regexbytes::verify_quantifiers_as_str` — `src/regexbytes.rs:219` — `ERROR-SITE-QUESTION-MARK` — source `ValidQuantifiers::from_slice(…)`

#### `serde_json`

- [ ] `serde_boundary::verify_i8_positive_round_trip` — `src/serde_boundary.rs:344` — `ERROR-SITE-MAP-ERR` — source `serde_json::to_value(…)`
- [ ] `serde_boundary::verify_i8_positive_round_trip` — `src/serde_boundary.rs:345` — `ERROR-SITE-MAP-ERR` — source `serde_json::from_value(…)`

## `elicitation_derive`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `contract_type::contract_type_impl` — `src/contract_type.rs:37` — `ERROR-SITE-MATCH-ERR` — source `parser.parse(…)`
- [ ] `derive_elicit_plugin::extract_plugin_name` — `src/derive_elicit_plugin.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `attr.parse_args(…)`
- [ ] `derive_kani_compose::first_generic` — `src/derive_kani_compose.rs:112` — `ERROR-SITE-QUESTION-MARK` — source `path.segments.last(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:63` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:64` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:67` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:71` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:75` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:79` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:84` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:96` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_prop::extract_prop_args` — `src/derive_prop.rs:117` — `ERROR-SITE-QUESTION-MARK` — source `attr.parse_args(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:447` — `ERROR-SITE-QUESTION-MARK` — source `attr.parse_nested_meta(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:449` — `ERROR-SITE-QUESTION-MARK` — source `meta.value(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:450` — `ERROR-SITE-QUESTION-MARK` — source `value.parse(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:451` — `ERROR-SITE-MAP-ERR` — source `path.value(…).parse(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:482` — `ERROR-SITE-QUESTION-MARK` — source `meta.value(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:483` — `ERROR-SITE-QUESTION-MARK` — source `value.parse(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:484` — `ERROR-SITE-MAP-ERR` — source `expr.value(…).parse(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:495` — `ERROR-SITE-QUESTION-MARK` — source `meta.value(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:496` — `ERROR-SITE-QUESTION-MARK` — source `value.parse(…)`
- [ ] `derive_to_code_literal::parse_options` — `src/derive_to_code_literal.rs:497` — `ERROR-SITE-MAP-ERR` — source `expr.value(…).parse(…)`
- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:524` — `ERROR-SITE-QUESTION-MARK` — source `attr.parse_nested_meta(…)`
- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:526` — `ERROR-SITE-QUESTION-MARK` — source `meta.value(…)`
- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:527` — `ERROR-SITE-QUESTION-MARK` — source `value.parse(…)`
- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:545` — `ERROR-SITE-QUESTION-MARK` — source `meta.value(…)`
- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:546` — `ERROR-SITE-QUESTION-MARK` — source `value.parse(…)`
- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:547` — `ERROR-SITE-MAP-ERR` — source `path.value(…).parse(…)`
- [ ] `derive_to_code_literal::parse_variant_options` — `src/derive_to_code_literal.rs:574` — `ERROR-SITE-QUESTION-MARK` — source `attr.parse_nested_meta(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:847` — `ERROR-SITE-QUESTION-MARK` — source `all_fields.iter(…).zip(…).zip(…).map(…).collect(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:924` — `ERROR-SITE-QUESTION-MARK` — source `all_fields.iter(…).zip(…).zip(…).map(…).collect(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1125` — `ERROR-SITE-MATCH-ERR` — source `named.named.iter(…).zip(…).zip(…).map(…).collect(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1196` — `ERROR-SITE-MATCH-ERR` — source `named.named.iter(…).zip(…).zip(…).map(…).collect(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1260` — `ERROR-SITE-MATCH-ERR` — source `unnamed.unnamed.iter(…).zip(…).zip(…).enumerate(…).map(…).collect(…)`
- [ ] `derive_vsm::VsmArgs::parse` — `src/derive_vsm.rs:83` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_vsm::VsmArgs::parse` — `src/derive_vsm.rs:84` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_vsm::VsmArgs::parse` — `src/derive_vsm.rs:88` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_vsm::VsmArgs::parse` — `src/derive_vsm.rs:91` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_vsm::VsmArgs::parse` — `src/derive_vsm.rs:97` — `ERROR-SITE-QUESTION-MARK` — source `content.parse_terminated(…)`
- [ ] `derive_vsm::VsmArgs::parse` — `src/derive_vsm.rs:112` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `derive_vsm::expand` — `src/derive_vsm.rs:154` — `ERROR-SITE-MATCH-ERR` — source `attr.parse_args(…)`
- [ ] `elicit_tool::EmitCtxPair::parse` — `src/elicit_tool.rs:23` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `elicit_tool::EmitCtxPair::parse` — `src/elicit_tool.rs:24` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `elicit_tool::EmitCtxPair::parse` — `src/elicit_tool.rs:25` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:199` — `ERROR-SITE-QUESTION-MARK` — source `name.ok_or_else(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:202` — `ERROR-SITE-QUESTION-MARK` — source `description.ok_or_else(…)`
- [ ] `emit_rewriter::find_workspace_root` — `src/emit_rewriter.rs:454` — `ERROR-SITE-QUESTION-MARK` — source `dir.parent(…)`
- [ ] `formal_method::creusot_delegation_rewrite` — `src/formal_method.rs:110` — `ERROR-SITE-QUESTION-MARK` — source `new_path.segments.last_mut(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:185` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:186` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:201` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:210` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:222` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `formal_method::extract_established_inner` — `src/formal_method.rs:323` — `ERROR-SITE-QUESTION-MARK` — source `type_path.path.segments.last(…)`
- [ ] `kani_variants::extract_first_generic` — `src/kani_variants.rs:85` — `ERROR-SITE-QUESTION-MARK` — source `tp.path.segments.last(…)`
- [ ] `rand_contract_parser::parse_rand_meta` — `src/rand_contract_parser.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `path.path.get_ident(…).ok_or_else(…)`
- [ ] `rand_contract_parser::extract_literal` — `src/rand_contract_parser.rs:145` — `ERROR-SITE-MAP-ERR` — source `lit_int.base10_parse(…)`
- [ ] `rand_contract_parser::parse_contract_expr` — `src/rand_contract_parser.rs:172` — `ERROR-SITE-QUESTION-MARK` — source `path.path.get_ident(…).ok_or_else(…)`
- [ ] `rand_generator_impl::generate_named_struct_impl` — `src/rand_generator_impl.rs:269` — `ERROR-SITE-QUESTION-MARK` — source `fields.named.iter(…).map(…).collect(…)`
- [ ] `rand_generator_impl::generate_enum_impl` — `src/rand_generator_impl.rs:352` — `ERROR-SITE-QUESTION-MARK` — source `data_enum.variants.iter(…).enumerate(…).map(…).collect(…)`
- [ ] `rand_generator_impl::generate_enum_impl` — `src/rand_generator_impl.rs:366` — `ERROR-SITE-QUESTION-MARK` — source `fields.unnamed.iter(…).map(…).collect(…)`
- [ ] `rand_generator_impl::generate_enum_impl` — `src/rand_generator_impl.rs:391` — `ERROR-SITE-QUESTION-MARK` — source `fields.named.iter(…).map(…).collect(…)`
- [ ] `struct_impl::extract_prompts` — `src/struct_impl.rs:841` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `struct_impl::extract_prompts` — `src/struct_impl.rs:845` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `struct_impl::extract_prompts` — `src/struct_impl.rs:849` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `struct_impl::extract_prompts` — `src/struct_impl.rs:851` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `struct_impl::extract_prompts` — `src/struct_impl.rs:852` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `trait_reflection::ReflectTraitAttr::parse` — `src/trait_reflection/mod.rs:57` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `trait_reflection::ReflectTraitAttr::parse` — `src/trait_reflection/mod.rs:62` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `trait_reflection::ReflectTraitAttr::parse` — `src/trait_reflection/mod.rs:66` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `trait_reflection::ReflectTraitAttr::parse` — `src/trait_reflection/mod.rs:68` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `trait_reflection::expand` — `src/trait_reflection/mod.rs:180` — `ERROR-SITE-QUESTION-MARK` — source `parsed_trait.as_ref(…).ok_or_else(…)`
- [ ] `trait_reflection::shadow_trait::bridge_macro_tokens` — `src/trait_reflection/shadow_trait.rs:218` — `ERROR-SITE-QUESTION-MARK` — source `methods.iter(…).map(…).collect(…)`
- [ ] `trait_reflection::type_map::TypeMapEntry::parse` — `src/trait_reflection/type_map.rs:40` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `trait_reflection::type_map::TypeMapEntry::parse` — `src/trait_reflection/type_map.rs:41` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `trait_reflection::type_map::TypeMapEntry::parse` — `src/trait_reflection/type_map.rs:42` — `ERROR-SITE-QUESTION-MARK` — source `input.parse(…)`
- [ ] `trait_reflection::type_map::TypeMap::parse` — `src/trait_reflection/type_map.rs:54` — `ERROR-SITE-QUESTION-MARK` — source `content.parse(…)`
- [ ] `trait_reflection::type_map::TypeMap::parse` — `src/trait_reflection/type_map.rs:56` — `ERROR-SITE-QUESTION-MARK` — source `content.parse(…)`

#### `opaque`

- [ ] `derive_to_code_literal::transparent_type_tokens` — `src/derive_to_code_literal.rs:686` — `ERROR-SITE-OK-OR` — source `…`
- [ ] `derive_to_code_literal::transparent_type_tokens` — `src/derive_to_code_literal.rs:686` — `ERROR-SITE-QUESTION-MARK` — source `….ok_or_else(…)`

#### `unknown-return`

- [ ] `derive_elicit_plugin::context_source_expr` — `src/derive_elicit_plugin.rs:104` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `derive_elicit_plugin::extract_plugin_name` — `src/derive_elicit_plugin.rs:133` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `derive_elicit_plugin::extract_plugin_name` — `src/derive_elicit_plugin.rs:139` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `derive_elicit_plugin::extract_plugin_name` — `src/derive_elicit_plugin.rs:142` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `derive_elicit_plugin::extract_plugin_name` — `src/derive_elicit_plugin.rs:145` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `derive_prop::PropArgs::parse` — `src/derive_prop.rs:87` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new(…)`
- [ ] `derive_to_code_literal::gen_transparent_body` — `src/derive_to_code_literal.rs:608` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_transparent_body` — `src/derive_to_code_literal.rs:617` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_transparent_body` — `src/derive_to_code_literal.rs:623` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_transparent_body` — `src/derive_to_code_literal.rs:647` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_transparent_body` — `src/derive_to_code_literal.rs:656` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_transparent_body` — `src/derive_to_code_literal.rs:662` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::raw_tuple_type_tokens` — `src/derive_to_code_literal.rs:722` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new(…)`
- [ ] `derive_to_code_literal::raw_tuple_type_tokens` — `src/derive_to_code_literal.rs:729` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:854` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:860` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:866` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:931` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:948` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:1037` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:1043` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_struct_body` — `src/derive_to_code_literal.rs:1069` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1133` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1139` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1145` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1204` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1269` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1275` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_to_code_literal::gen_variant_arm` — `src/derive_to_code_literal.rs:1281` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `derive_vsm::VsmArgs::parse` — `src/derive_vsm.rs:101` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:79` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:95` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:101` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:110` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:116` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:125` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:131` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:156` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:171` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:179` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:190` — `ERROR-SITE-RETURN-ERR` — source `Error::new_spanned(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:213` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new(…)`
- [ ] `formal_method::expand` — `src/formal_method.rs:539` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `method_reflection::validation::validate_generic_bounds` — `src/method_reflection/validation.rs:49` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new(…)`
- [ ] `method_reflection::validation::validate_generic_bounds` — `src/method_reflection/validation.rs:61` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new(…)`
- [ ] `rand_contract_parser::parse_rand_meta` — `src/rand_contract_parser.rs:64` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `rand_contract_parser::parse_rand_meta` — `src/rand_contract_parser.rs:77` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `rand_contract_parser::parse_rand_meta` — `src/rand_contract_parser.rs:90` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `rand_contract_parser::parse_contract_expr` — `src/rand_contract_parser.rs:179` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `rand_contract_parser::parse_contract_expr` — `src/rand_contract_parser.rs:190` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `rand_contract_parser::parse_contract_expr` — `src/rand_contract_parser.rs:201` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `rand_generator_impl::generate_enum_impl` — `src/rand_generator_impl.rs:345` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `trait_reflection::ReflectTraitAttr::parse` — `src/trait_reflection/mod.rs:72` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `trait_reflection::expand` — `src/trait_reflection/mod.rs:135` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new(…)`
- [ ] `trait_reflection::params::MethodInfo::from_sig` — `src/trait_reflection/params.rs:103` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`
- [ ] `trait_reflection::shadow_trait::shadow_items` — `src/trait_reflection/shadow_trait.rs:171` — `ERROR-SITE-RETURN-ERR` — source `syn::Error::new_spanned(…)`

### ERROR-ORIGIN-OTHER

#### `MethodInfo`

- [ ] `trait_reflection::expand` — `src/trait_reflection/mod.rs:125` — `ERROR-SITE-QUESTION-MARK` — source `MethodInfo::from_trait_items(…)`
- [ ] `trait_reflection::expand` — `src/trait_reflection/mod.rs:131` — `ERROR-SITE-QUESTION-MARK` — source `MethodInfo::from_impl_items(…)`
- [ ] `trait_reflection::shadow_trait::bridge_macro_tokens` — `src/trait_reflection/shadow_trait.rs:216` — `ERROR-SITE-QUESTION-MARK` — source `MethodInfo::from_trait_items(…)`

#### `Punctuated`

- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:59` — `ERROR-SITE-QUESTION-MARK` — source `Punctuated::parse_terminated(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:191` — `ERROR-SITE-QUESTION-MARK` — source `Punctuated::parse_terminated(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:197` — `ERROR-SITE-QUESTION-MARK` — source `Punctuated::parse_terminated(…)`
- [ ] `formal_method::FormalMethodArgs::parse` — `src/formal_method.rs:206` — `ERROR-SITE-QUESTION-MARK` — source `Punctuated::parse_terminated(…)`

#### `Self`

- [ ] `trait_reflection::params::MethodInfo::from_trait_items` — `src/trait_reflection/params.rs:58` — `ERROR-SITE-QUESTION-MARK` — source `Self::from_sig(…)`

#### `shadow_trait`

- [ ] `trait_reflection::expand` — `src/trait_reflection/mod.rs:186` — `ERROR-SITE-QUESTION-MARK` — source `shadow_trait::shadow_trait_tokens(…)`

#### `syn`

- [ ] `derive_elicit_plugin::expand_inner` — `src/derive_elicit_plugin.rs:29` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`
- [ ] `derive_to_code_literal::parse_field_options` — `src/derive_to_code_literal.rs:528` — `ERROR-SITE-MAP-ERR` — source `syn::parse_str(…)`
- [ ] `elicit_tool::ElicitToolArgs::parse` — `src/elicit_tool.rs:76` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`
- [ ] `elicit_tool::expand_inner` — `src/elicit_tool.rs:239` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`
- [ ] `elicit_tool::expand_inner` — `src/elicit_tool.rs:240` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`
- [ ] `formal_method::expand` — `src/formal_method.rs:338` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`
- [ ] `formal_method::expand` — `src/formal_method.rs:339` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`
- [ ] `elicit_tools` — `src/lib.rs:825` — `ERROR-SITE-MATCH-ERR` — source `syn::parse_str(…)`
- [ ] `elicit_trait_tools_router` — `src/lib.rs:951` — `ERROR-SITE-MATCH-ERR` — source `syn::parse_str(…)`
- [ ] `elicit_trait_tools_router` — `src/lib.rs:963` — `ERROR-SITE-MATCH-ERR` — source `syn::parse_str(…)`
- [ ] `rand_contract_parser::parse_rand_meta` — `src/rand_contract_parser.rs:51` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`
- [ ] `trait_reflection::expand` — `src/trait_reflection/mod.rs:118` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`
- [ ] `trait_reflection::expand` — `src/trait_reflection/mod.rs:130` — `ERROR-SITE-QUESTION-MARK` — source `syn::parse2(…)`

#### `trait_reflection`

- [ ] `reflect_trait` — `src/lib.rs:1580` — `ERROR-SITE-MATCH-ERR` — source `trait_reflection::expand(…)`

## `elicitation_kani`

### ERROR-ORIGIN-OTHER

#### `BoolFalse`

- [ ] `bools::verify_bool_false` — `src/bools.rs:27` — `ERROR-SITE-MATCH-ERR` — source `BoolFalse::new(…)`

#### `BoolTrue`

- [ ] `bools::verify_bool_true` — `src/bools.rs:12` — `ERROR-SITE-MATCH-ERR` — source `BoolTrue::new(…)`

#### `DurationPositive`

- [ ] `durations::verify_duration_positive` — `src/durations.rs:19` — `ERROR-SITE-MATCH-ERR` — source `DurationPositive::new(…)`

#### `I128NonNegative`

- [ ] `collections::verify_i128_non_negative` — `src/collections.rs:526` — `ERROR-SITE-MATCH-ERR` — source `I128NonNegative::new(…)`

#### `I128Positive`

- [ ] `collections::verify_i128_positive` — `src/collections.rs:512` — `ERROR-SITE-MATCH-ERR` — source `I128Positive::new(…)`

#### `I128Range`

- [ ] `collections::verify_i128_range` — `src/collections.rs:543` — `ERROR-SITE-MATCH-ERR` — source `I128Range::new(…)`

#### `I16Positive`

- [ ] `integers::verify_i16_positive` — `src/integers.rs:66` — `ERROR-SITE-MATCH-ERR` — source `I16Positive::new(…)`

#### `I16Range`

- [ ] `collections::verify_i16_range_concrete` — `src/collections.rs:360` — `ERROR-SITE-MATCH-ERR` — source `I16Range::new(…)`

#### `I32NonNegative`

- [ ] `collections::verify_i32_non_negative` — `src/collections.rs:420` — `ERROR-SITE-MATCH-ERR` — source `I32NonNegative::new(…)`

#### `I32Positive`

- [ ] `collections::verify_i32_positive` — `src/collections.rs:404` — `ERROR-SITE-MATCH-ERR` — source `I32Positive::new(…)`

#### `I32Range`

- [ ] `collections::verify_i32_range` — `src/collections.rs:439` — `ERROR-SITE-MATCH-ERR` — source `I32Range::new(…)`

#### `I64NonNegative`

- [ ] `collections::verify_i64_non_negative` — `src/collections.rs:477` — `ERROR-SITE-MATCH-ERR` — source `I64NonNegative::new(…)`

#### `I64Positive`

- [ ] `collections::verify_i64_positive` — `src/collections.rs:461` — `ERROR-SITE-MATCH-ERR` — source `I64Positive::new(…)`

#### `I64Range`

- [ ] `collections::verify_i64_range` — `src/collections.rs:494` — `ERROR-SITE-MATCH-ERR` — source `I64Range::new(…)`

#### `I8NonNegative`

- [ ] `integers::verify_i8_non_negative` — `src/integers.rs:34` — `ERROR-SITE-MATCH-ERR` — source `I8NonNegative::new(…)`

#### `I8Positive`

- [ ] `integers::verify_i8_positive` — `src/integers.rs:13` — `ERROR-SITE-MATCH-ERR` — source `I8Positive::new(…)`

#### `I8Range`

- [ ] `collections::verify_i8_range_concrete` — `src/collections.rs:275` — `ERROR-SITE-MATCH-ERR` — source `I8Range::new(…)`
- [ ] `collections::verify_i8_range_positive` — `src/collections.rs:302` — `ERROR-SITE-MATCH-ERR` — source `I8Range::new(…)`
- [ ] `collections::verify_i8_range_singleton` — `src/collections.rs:342` — `ERROR-SITE-MATCH-ERR` — source `I8Range::new(…)`

#### `IsizeNonNegative`

- [ ] `collections::verify_isize_non_negative` — `src/collections.rs:684` — `ERROR-SITE-MATCH-ERR` — source `IsizeNonNegative::new(…)`

#### `IsizePositive`

- [ ] `collections::verify_isize_positive` — `src/collections.rs:668` — `ERROR-SITE-MATCH-ERR` — source `IsizePositive::new(…)`

#### `IsizeRange`

- [ ] `collections::verify_isize_range` — `src/collections.rs:701` — `ERROR-SITE-MATCH-ERR` — source `IsizeRange::new(…)`

#### `OptionSome`

- [ ] `durations::verify_option_some` — `src/durations.rs:69` — `ERROR-SITE-MATCH-ERR` — source `OptionSome::new(…)`
- [ ] `durations::verify_option_some_rejects_none` — `src/durations.rs:84` — `ERROR-SITE-MATCH-ERR` — source `OptionSome::new(…)`

#### `U128NonZero`

- [ ] `collections::verify_u128_non_zero` — `src/collections.rs:633` — `ERROR-SITE-MATCH-ERR` — source `U128NonZero::new(…)`

#### `U128Range`

- [ ] `collections::verify_u128_range` — `src/collections.rs:650` — `ERROR-SITE-MATCH-ERR` — source `U128Range::new(…)`

#### `U16NonZero`

- [ ] `integers::verify_u16_non_zero` — `src/integers.rs:81` — `ERROR-SITE-MATCH-ERR` — source `U16NonZero::new(…)`

#### `U16Range`

- [ ] `collections::verify_u16_range_concrete` — `src/collections.rs:382` — `ERROR-SITE-MATCH-ERR` — source `U16Range::new(…)`

#### `U32NonZero`

- [ ] `collections::verify_u32_non_zero` — `src/collections.rs:561` — `ERROR-SITE-MATCH-ERR` — source `U32NonZero::new(…)`

#### `U32Range`

- [ ] `collections::verify_u32_range` — `src/collections.rs:580` — `ERROR-SITE-MATCH-ERR` — source `U32Range::new(…)`

#### `U64NonZero`

- [ ] `collections::verify_u64_non_zero` — `src/collections.rs:598` — `ERROR-SITE-MATCH-ERR` — source `U64NonZero::new(…)`

#### `U64Range`

- [ ] `collections::verify_u64_range` — `src/collections.rs:615` — `ERROR-SITE-MATCH-ERR` — source `U64Range::new(…)`

#### `U8NonZero`

- [ ] `integers::verify_u8_non_zero` — `src/integers.rs:50` — `ERROR-SITE-MATCH-ERR` — source `U8NonZero::new(…)`

#### `U8Range`

- [ ] `collections::verify_u8_range_concrete` — `src/collections.rs:320` — `ERROR-SITE-MATCH-ERR` — source `U8Range::new(…)`

#### `UsizeNonZero`

- [ ] `collections::verify_usize_non_zero` — `src/collections.rs:719` — `ERROR-SITE-MATCH-ERR` — source `UsizeNonZero::new(…)`

#### `UsizeRange`

- [ ] `collections::verify_usize_range` — `src/collections.rs:738` — `ERROR-SITE-MATCH-ERR` — source `UsizeRange::new(…)`

## `elicitation_rand`

### ERROR-ORIGIN-EDGE

#### `method-call`

- [ ] `verification::runner::write_results_csv` — `src/verification/runner.rs:136` — `ERROR-SITE-MAP-ERR` — source `writer.serialize(…)`
- [ ] `verification::runner::write_results_csv` — `src/verification/runner.rs:141` — `ERROR-SITE-QUESTION-MARK` — source `writer.flush(…)`

#### `opaque`

- [ ] `distributions::WeightedGenerator::new` — `src/distributions.rs:158` — `ERROR-SITE-RETURN-ERR` — source `….to_string(…)`

### ERROR-ORIGIN-OTHER

#### `Command`

- [ ] `verification::runner::run_proof` — `src/verification/runner.rs:87` — `ERROR-SITE-QUESTION-MARK` — source `Command::new(…).args(…).stdout(…).stderr(…).output(…)`

#### `Reader`

- [ ] `verification::runner::read_results_csv` — `src/verification/runner.rs:178` — `ERROR-SITE-QUESTION-MARK` — source `Reader::from_path(…)`

#### `WeightedIndex`

- [ ] `distributions::WeightedGenerator::new` — `src/distributions.rs:164` — `ERROR-SITE-MAP-ERR` — source `WeightedIndex::new(…)`

#### `Writer`

- [ ] `verification::runner::write_results_csv` — `src/verification/runner.rs:133` — `ERROR-SITE-QUESTION-MARK` — source `Writer::from_path(…)`

