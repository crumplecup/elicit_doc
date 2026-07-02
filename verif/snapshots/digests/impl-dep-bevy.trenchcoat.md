# Trenchcoat overlay: bevy

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 16 |
| Orphan-blocked (missing serde/schema) | 1 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 1 |
| With complete trenchcoat | 1 |
| Orphan-blocked & unwrapped | 0 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `bevy_diagnostic::DiagnosticsPlugin` | unknown | 0 (—) | 0 | no |
| `bevy_input::InputPlugin` | unknown | 0 (—) | 0 | no |
| `bevy_input::InputSystems` | unknown | 0 (—) | 0 | no |
| `bevy_ptr::Aligned` | unknown | 0 (—) | 0 | no |
| `bevy_ptr::ConstNonNull` | unknown | 0 (—) | 0 | no |
| `bevy_ptr::MovingPtr` | unknown | 0 (—) | 0 | no |
| `bevy_ptr::OwningPtr` | unknown | 0 (—) | 0 | no |
| `bevy_ptr::Ptr` | unknown | 0 (—) | 0 | no |
| `bevy_ptr::PtrMut` | unknown | 0 (—) | 0 | no |
| `bevy_ptr::ThinSlicePtr` | unknown | 0 (—) | 0 | no |
| `bevy_ptr::Unaligned` | unknown | 0 (—) | 0 | no |
| `bevy_time::TimePlugin` | unknown | 0 (—) | 0 | no |
| `bevy_time::TimeSystems` | unknown | 0 (—) | 0 | no |
| `bevy_time::TimeUpdateStrategy` | unknown | 0 (—) | 0 | no |
| `bevy_utils::OnDrop` | unknown | 0 (—) | 0 | no |
| `bevy_input::ButtonState` | trenchcoat (complete) | 1 (elicitation::primitives::bevy_types::input::BevyButtonState) | 1 | yes |
