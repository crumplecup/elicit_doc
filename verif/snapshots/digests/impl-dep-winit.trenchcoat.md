# Trenchcoat overlay: winit

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 66 |
| Orphan-blocked (missing serde/schema) | 18 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 5 |
| With complete trenchcoat | 5 |
| Orphan-blocked & unwrapped | 13 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `winit::event::Ime` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::event::MouseScrollDelta` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::event::RawKeyEvent` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::keyboard::Key` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::keyboard::KeyLocation` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::keyboard::ModifiersState` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::keyboard::NamedKey` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::keyboard::NativeKey` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::keyboard::NativeKeyCode` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::keyboard::PhysicalKey` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::platform::wayland::Theme` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::platform::x11::WindowType` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::window::CursorGrabMode` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `winit::error::EventLoopError` | unknown | 0 (—) | 0 | no |
| `winit::error::ExternalError` | unknown | 0 (—) | 0 | no |
| `winit::error::NotSupportedError` | unknown | 0 (—) | 0 | no |
| `winit::error::OsError` | unknown | 0 (—) | 0 | no |
| `winit::event::AxisId` | unknown | 0 (—) | 0 | no |
| `winit::event::ButtonId` | unknown | 0 (—) | 0 | no |
| `winit::event::DeviceEvent` | unknown | 0 (—) | 0 | no |
| `winit::event::DeviceId` | unknown | 0 (—) | 0 | no |
| `winit::event::Event` | unknown | 0 (—) | 0 | no |
| `winit::event::Force` | unknown | 0 (—) | 0 | no |
| `winit::event::InnerSizeWriter` | unknown | 0 (—) | 0 | no |
| `winit::event::KeyEvent` | unknown | 0 (—) | 0 | no |
| `winit::event::Modifiers` | unknown | 0 (—) | 0 | no |
| `winit::event::StartCause` | unknown | 0 (—) | 0 | no |
| `winit::event::Touch` | unknown | 0 (—) | 0 | no |
| `winit::event::WindowEvent` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::ActiveEventLoop` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::AsyncRequestSerial` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::ControlFlow` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::DeviceEvents` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::EventLoop` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::EventLoopBuilder` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::EventLoopClosed` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::EventLoopProxy` | unknown | 0 (—) | 0 | no |
| `winit::event_loop::OwnedDisplayHandle` | unknown | 0 (—) | 0 | no |
| `winit::keyboard::ModifiersKeyState` | unknown | 0 (—) | 0 | no |
| `winit::monitor::MonitorHandle` | unknown | 0 (—) | 0 | no |
| `winit::monitor::VideoMode` | unknown | 0 (—) | 0 | no |
| `winit::monitor::VideoModeHandle` | unknown | 0 (—) | 0 | no |
| `winit::platform::pump_events::PumpStatus` | unknown | 0 (—) | 0 | no |
| `winit::platform::x11::XVisualID` | unknown | 0 (—) | 0 | no |
| `winit::platform::x11::XWindow` | unknown | 0 (—) | 0 | no |
| `winit::platform::x11::XlibErrorHook` | unknown | 0 (—) | 0 | no |
| `winit::window::ActivationToken` | unknown | 0 (—) | 0 | no |
| `winit::window::BadIcon` | unknown | 0 (—) | 0 | no |
| `winit::window::BadImage` | unknown | 0 (—) | 0 | no |
| `winit::window::Cursor` | unknown | 0 (—) | 0 | no |
| `winit::window::CustomCursor` | unknown | 0 (—) | 0 | no |
| `winit::window::CustomCursorSource` | unknown | 0 (—) | 0 | no |
| `winit::window::Fullscreen` | unknown | 0 (—) | 0 | no |
| `winit::window::Icon` | unknown | 0 (—) | 0 | no |
| `winit::window::ImePurpose` | unknown | 0 (—) | 0 | no |
| `winit::window::ResizeDirection` | unknown | 0 (—) | 0 | no |
| `winit::window::UserAttentionType` | unknown | 0 (—) | 0 | no |
| `winit::window::Window` | unknown | 0 (—) | 0 | no |
| `winit::window::WindowAttributes` | unknown | 0 (—) | 0 | no |
| `winit::window::WindowButtons` | unknown | 0 (—) | 0 | no |
| `winit::window::WindowId` | unknown | 0 (—) | 0 | no |
| `winit::event::ElementState` | trenchcoat (complete) | 1 (elicitation::primitives::winit_types::trenchcoats::WinitElementStateSelect) | 1 | yes |
| `winit::event::MouseButton` | trenchcoat (complete) | 1 (elicitation::primitives::winit_types::trenchcoats::WinitMouseButtonSelect) | 1 | yes |
| `winit::event::TouchPhase` | trenchcoat (complete) | 1 (elicitation::primitives::winit_types::trenchcoats::WinitTouchPhaseSelect) | 1 | yes |
| `winit::keyboard::KeyCode` | trenchcoat (complete) | 1 (elicitation::primitives::winit_types::trenchcoats::WinitKeyCodeSelect) | 1 | yes |
| `winit::window::WindowLevel` | trenchcoat (complete) | 1 (elicitation::primitives::winit_types::trenchcoats::WinitWindowLevelSelect) | 1 | yes |
