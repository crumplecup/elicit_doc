# Trenchcoat overlay: uuid

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 13 |
| Orphan-blocked (missing serde/schema) | 6 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 1 |
| With complete trenchcoat | 1 |
| Orphan-blocked & unwrapped | 5 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `uuid::NonNilUuid` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `uuid::fmt::Braced` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `uuid::fmt::Hyphenated` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `uuid::fmt::Simple` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `uuid::fmt::Urn` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `uuid::Builder` | unknown | 0 (—) | 0 | no |
| `uuid::Bytes` | unknown | 0 (—) | 0 | no |
| `uuid::Error` | unknown | 0 (—) | 0 | no |
| `uuid::NoContext` | unknown | 0 (—) | 0 | no |
| `uuid::Timestamp` | unknown | 0 (—) | 0 | no |
| `uuid::Variant` | unknown | 0 (—) | 0 | no |
| `uuid::Version` | unknown | 0 (—) | 0 | no |
| `uuid::Uuid` | trenchcoat (complete) | 2 (elicitation::verification::types::uuids::UuidNonNil; elicitation::verification::types::uuids::UuidV4) | 2 | yes |
