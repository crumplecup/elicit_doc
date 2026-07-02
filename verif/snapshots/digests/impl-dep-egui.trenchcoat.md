# Trenchcoat overlay: egui

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 181 |
| Orphan-blocked (missing serde/schema) | 64 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 1 |
| With complete trenchcoat | 1 |
| Orphan-blocked & unwrapped | 63 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `egui::CursorIcon` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Id` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::IdSalt` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::InputOptions` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::InputState` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Key` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::LayerId` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::OpenUrl` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Options` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Order` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::OutputCommand` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::PlatformOutput` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::PointerState` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Spacing` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Style` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::SurrenderFocusOn` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::TextStyle` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Theme` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::ThemePreference` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::UserAttentionType` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::UserData` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Visuals` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::WidgetInfo` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::containers::AreaState` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::containers::Frame` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::containers::WindowDrag` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::containers::panel::PanelState` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::containers::scroll_area::DragScroll` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::containers::scroll_area::ScrollBarVisibility` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::containers::scroll_area::ScrollSource` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::containers::scroll_area::State` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::DebugOptions` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::HandleShape` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::ImeComposition` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::Interaction` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::NumericColorSpace` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::ScrollAnimation` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::ScrollFadeStyle` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::ScrollStyle` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::Selection` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::TextCursorStyle` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::WidgetVisuals` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::style::Widgets` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::text::CCursorRange` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::text_selection::TextCursorState` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::util::undoer::Settings` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::util::undoer::Undoer` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::CursorGrab` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::IMEPurpose` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::IconData` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::ResizeDirection` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::SystemTheme` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::ViewportClass` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::ViewportCommand` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::ViewportId` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::ViewportIdPair` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::WindowLevel` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::viewport::X11WindowType` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::widgets::ImageFit` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::widgets::ImageOptions` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::widgets::SliderClamping` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::widgets::SliderOrientation` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::widgets::text_edit::TextEditState` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `egui::Context` | unknown | 0 (—) | 0 | no |
| `egui::CustomCursorImage` | unknown | 0 (—) | 0 | no |
| `egui::DragAndDrop` | unknown | 0 (—) | 0 | no |
| `egui::FocusDirection` | unknown | 0 (—) | 0 | no |
| `egui::FontSelection` | unknown | 0 (—) | 0 | no |
| `egui::FullOutput` | unknown | 0 (—) | 0 | no |
| `egui::Grid` | unknown | 0 (—) | 0 | no |
| `egui::IdMap` | unknown | 0 (—) | 0 | no |
| `egui::IdSet` | unknown | 0 (—) | 0 | no |
| `egui::IdSource` | unknown | 0 (—) | 0 | no |
| `egui::InnerResponse` | unknown | 0 (—) | 0 | no |
| `egui::InteractOptions` | unknown | 0 (—) | 0 | no |
| `egui::Memory` | unknown | 0 (—) | 0 | no |
| `egui::MenuBar` | unknown | 0 (—) | 0 | no |
| `egui::MultiTouchInfo` | unknown | 0 (—) | 0 | no |
| `egui::Painter` | unknown | 0 (—) | 0 | no |
| `egui::RepaintCause` | unknown | 0 (—) | 0 | no |
| `egui::RequestRepaintInfo` | unknown | 0 (—) | 0 | no |
| `egui::Response` | unknown | 0 (—) | 0 | no |
| `egui::RichText` | unknown | 0 (—) | 0 | no |
| `egui::Sense` | unknown | 0 (—) | 0 | no |
| `egui::SizeHint` | unknown | 0 (—) | 0 | no |
| `egui::Ui` | unknown | 0 (—) | 0 | no |
| `egui::UiBuilder` | unknown | 0 (—) | 0 | no |
| `egui::WidgetRect` | unknown | 0 (—) | 0 | no |
| `egui::WidgetRects` | unknown | 0 (—) | 0 | no |
| `egui::WidgetText` | unknown | 0 (—) | 0 | no |
| `egui::cache::CacheStorage` | unknown | 0 (—) | 0 | no |
| `egui::cache::FrameCache` | unknown | 0 (—) | 0 | no |
| `egui::cache::FramePublisher` | unknown | 0 (—) | 0 | no |
| `egui::containers::Area` | unknown | 0 (—) | 0 | no |
| `egui::containers::ClosableTag` | unknown | 0 (—) | 0 | no |
| `egui::containers::CollapsingHeader` | unknown | 0 (—) | 0 | no |
| `egui::containers::CollapsingResponse` | unknown | 0 (—) | 0 | no |
| `egui::containers::DragPanButtons` | unknown | 0 (—) | 0 | no |
| `egui::containers::Modal` | unknown | 0 (—) | 0 | no |
| `egui::containers::ModalResponse` | unknown | 0 (—) | 0 | no |
| `egui::containers::Resize` | unknown | 0 (—) | 0 | no |
| `egui::containers::Scene` | unknown | 0 (—) | 0 | no |
| `egui::containers::ScrollArea` | unknown | 0 (—) | 0 | no |
| `egui::containers::Sides` | unknown | 0 (—) | 0 | no |
| `egui::containers::Window` | unknown | 0 (—) | 0 | no |
| `egui::containers::collapsing_header::CollapsingState` | unknown | 0 (—) | 0 | no |
| `egui::containers::collapsing_header::HeaderResponse` | unknown | 0 (—) | 0 | no |
| `egui::containers::collapsing_header::IconPainter` | unknown | 0 (—) | 0 | no |
| `egui::containers::frame::Prepared` | unknown | 0 (—) | 0 | no |
| `egui::containers::menu::MenuButton` | unknown | 0 (—) | 0 | no |
| `egui::containers::menu::MenuConfig` | unknown | 0 (—) | 0 | no |
| `egui::containers::menu::MenuState` | unknown | 0 (—) | 0 | no |
| `egui::containers::menu::SubMenu` | unknown | 0 (—) | 0 | no |
| `egui::containers::menu::SubMenuButton` | unknown | 0 (—) | 0 | no |
| `egui::containers::panel::CentralPanel` | unknown | 0 (—) | 0 | no |
| `egui::containers::panel::Panel` | unknown | 0 (—) | 0 | no |
| `egui::containers::scroll_area::ScrollAreaOutput` | unknown | 0 (—) | 0 | no |
| `egui::debug_text::DebugTextPlugin` | unknown | 0 (—) | 0 | no |
| `egui::layers::GraphicLayers` | unknown | 0 (—) | 0 | no |
| `egui::layers::PaintList` | unknown | 0 (—) | 0 | no |
| `egui::layers::ShapeIdx` | unknown | 0 (—) | 0 | no |
| `egui::load::Bytes` | unknown | 0 (—) | 0 | no |
| `egui::load::BytesLoadResult` | unknown | 0 (—) | 0 | no |
| `egui::load::BytesPoll` | unknown | 0 (—) | 0 | no |
| `egui::load::DefaultBytesLoader` | unknown | 0 (—) | 0 | no |
| `egui::load::DefaultTextureLoader` | unknown | 0 (—) | 0 | no |
| `egui::load::ImageLoadResult` | unknown | 0 (—) | 0 | no |
| `egui::load::ImagePoll` | unknown | 0 (—) | 0 | no |
| `egui::load::LoadError` | unknown | 0 (—) | 0 | no |
| `egui::load::Loaders` | unknown | 0 (—) | 0 | no |
| `egui::load::Result` | unknown | 0 (—) | 0 | no |
| `egui::load::SizedTexture` | unknown | 0 (—) | 0 | no |
| `egui::load::TextureLoadResult` | unknown | 0 (—) | 0 | no |
| `egui::load::TexturePoll` | unknown | 0 (—) | 0 | no |
| `egui::os::OperatingSystem` | unknown | 0 (—) | 0 | no |
| `egui::plugin::ContextCallback` | unknown | 0 (—) | 0 | no |
| `egui::plugin::TypedPluginGuard` | unknown | 0 (—) | 0 | no |
| `egui::plugin::TypedPluginHandle` | unknown | 0 (—) | 0 | no |
| `egui::style::NumberFormatter` | unknown | 0 (—) | 0 | no |
| `egui::style::StyleModifier` | unknown | 0 (—) | 0 | no |
| `egui::text_selection::LabelSelectionState` | unknown | 0 (—) | 0 | no |
| `egui::text_selection::visuals::RowVertexIndices` | unknown | 0 (—) | 0 | no |
| `egui::util::IdTypeMap` | unknown | 0 (—) | 0 | no |
| `egui::util::id_type_map::RawKey` | unknown | 0 (—) | 0 | no |
| `egui::util::id_type_map::TypeId` | unknown | 0 (—) | 0 | no |
| `egui::viewport::DeferredViewportUiCallback` | unknown | 0 (—) | 0 | no |
| `egui::viewport::ImmediateViewport` | unknown | 0 (—) | 0 | no |
| `egui::viewport::ImmediateViewportRendererCallback` | unknown | 0 (—) | 0 | no |
| `egui::viewport::OrderedViewportIdMap` | unknown | 0 (—) | 0 | no |
| `egui::viewport::ViewportBuilder` | unknown | 0 (—) | 0 | no |
| `egui::viewport::ViewportIdMap` | unknown | 0 (—) | 0 | no |
| `egui::viewport::ViewportIdSet` | unknown | 0 (—) | 0 | no |
| `egui::viewport::ViewportOutput` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::ButtonStyle` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::CheckboxStyle` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::ClassName` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::Classes` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::LabelStyle` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::SeparatorStyle` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::TextVisuals` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::WidgetState` | unknown | 0 (—) | 0 | no |
| `egui::widget_style::WidgetStyle` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Button` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Checkbox` | unknown | 0 (—) | 0 | no |
| `egui::widgets::DragValue` | unknown | 0 (—) | 0 | no |
| `egui::widgets::FrameDurations` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Hyperlink` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Image` | unknown | 0 (—) | 0 | no |
| `egui::widgets::ImageSize` | unknown | 0 (—) | 0 | no |
| `egui::widgets::ImageSource` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Label` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Link` | unknown | 0 (—) | 0 | no |
| `egui::widgets::ProgressBar` | unknown | 0 (—) | 0 | no |
| `egui::widgets::RadioButton` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Separator` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Slider` | unknown | 0 (—) | 0 | no |
| `egui::widgets::Spinner` | unknown | 0 (—) | 0 | no |
| `egui::widgets::TextEdit` | unknown | 0 (—) | 0 | no |
| `egui::widgets::color_picker::Alpha` | unknown | 0 (—) | 0 | no |
| `egui::widgets::text_edit::TextEditOutput` | unknown | 0 (—) | 0 | no |
| `egui::WidgetType` | trenchcoat (complete) | 1 (elicitation::primitives::egui_types::trenchcoats::WidgetTypeSelect) | 1 | yes |
