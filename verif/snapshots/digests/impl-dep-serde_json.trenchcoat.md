# Trenchcoat overlay: serde_json

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 26 |
| Orphan-blocked (missing serde/schema) | 4 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 4 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `serde_json::Error` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `serde_json::Map` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `serde_json::Number` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `serde_json::Value` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `serde_json::Deserializer` | unknown | 0 (—) | 0 | no |
| `serde_json::Result` | unknown | 0 (—) | 0 | no |
| `serde_json::Serializer` | unknown | 0 (—) | 0 | no |
| `serde_json::StreamDeserializer` | unknown | 0 (—) | 0 | no |
| `serde_json::de::IoRead` | unknown | 0 (—) | 0 | no |
| `serde_json::de::SliceRead` | unknown | 0 (—) | 0 | no |
| `serde_json::de::StrRead` | unknown | 0 (—) | 0 | no |
| `serde_json::error::Category` | unknown | 0 (—) | 0 | no |
| `serde_json::map::Entry` | unknown | 0 (—) | 0 | no |
| `serde_json::map::IntoIter` | unknown | 0 (—) | 0 | no |
| `serde_json::map::IntoValues` | unknown | 0 (—) | 0 | no |
| `serde_json::map::Iter` | unknown | 0 (—) | 0 | no |
| `serde_json::map::IterMut` | unknown | 0 (—) | 0 | no |
| `serde_json::map::Keys` | unknown | 0 (—) | 0 | no |
| `serde_json::map::OccupiedEntry` | unknown | 0 (—) | 0 | no |
| `serde_json::map::VacantEntry` | unknown | 0 (—) | 0 | no |
| `serde_json::map::Values` | unknown | 0 (—) | 0 | no |
| `serde_json::map::ValuesMut` | unknown | 0 (—) | 0 | no |
| `serde_json::ser::CharEscape` | unknown | 0 (—) | 0 | no |
| `serde_json::ser::CompactFormatter` | unknown | 0 (—) | 0 | no |
| `serde_json::ser::PrettyFormatter` | unknown | 0 (—) | 0 | no |
| `serde_json::value::Serializer` | unknown | 0 (—) | 0 | no |
