# Trenchcoat overlay: toml

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 30 |
| Orphan-blocked (missing serde/schema) | 1 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 1 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `toml::Value` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `toml::Deserializer` | unknown | 0 (—) | 0 | no |
| `toml::Serializer` | unknown | 0 (—) | 0 | no |
| `toml::Table` | unknown | 0 (—) | 0 | no |
| `toml::de::DeArray` | unknown | 0 (—) | 0 | no |
| `toml::de::DeFloat` | unknown | 0 (—) | 0 | no |
| `toml::de::DeInteger` | unknown | 0 (—) | 0 | no |
| `toml::de::DeString` | unknown | 0 (—) | 0 | no |
| `toml::de::DeTable` | unknown | 0 (—) | 0 | no |
| `toml::de::DeValue` | unknown | 0 (—) | 0 | no |
| `toml::de::Error` | unknown | 0 (—) | 0 | no |
| `toml::de::ValueDeserializer` | unknown | 0 (—) | 0 | no |
| `toml::map::Entry` | unknown | 0 (—) | 0 | no |
| `toml::map::IntoIter` | unknown | 0 (—) | 0 | no |
| `toml::map::Iter` | unknown | 0 (—) | 0 | no |
| `toml::map::IterMut` | unknown | 0 (—) | 0 | no |
| `toml::map::Keys` | unknown | 0 (—) | 0 | no |
| `toml::map::Map` | unknown | 0 (—) | 0 | no |
| `toml::map::OccupiedEntry` | unknown | 0 (—) | 0 | no |
| `toml::map::VacantEntry` | unknown | 0 (—) | 0 | no |
| `toml::map::Values` | unknown | 0 (—) | 0 | no |
| `toml::ser::Buffer` | unknown | 0 (—) | 0 | no |
| `toml::ser::Error` | unknown | 0 (—) | 0 | no |
| `toml::ser::ValueSerializer` | unknown | 0 (—) | 0 | no |
| `toml::value::Array` | unknown | 0 (—) | 0 | no |
| `toml::value::Date` | unknown | 0 (—) | 0 | no |
| `toml::value::Datetime` | unknown | 0 (—) | 0 | no |
| `toml::value::DatetimeParseError` | unknown | 0 (—) | 0 | no |
| `toml::value::Offset` | unknown | 0 (—) | 0 | no |
| `toml::value::Time` | unknown | 0 (—) | 0 | no |
