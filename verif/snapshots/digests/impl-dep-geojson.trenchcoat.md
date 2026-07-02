# Trenchcoat overlay: geojson

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 18 |
| Orphan-blocked (missing serde/schema) | 7 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 7 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `geojson::Feature` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `geojson::FeatureCollection` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `geojson::GeoJson` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `geojson::Geometry` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `geojson::GeometryValue` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `geojson::Position` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `geojson::feature::Id` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `geojson::Bbox` | unknown | 0 (—) | 0 | no |
| `geojson::Error` | unknown | 0 (—) | 0 | no |
| `geojson::FeatureReader` | unknown | 0 (—) | 0 | no |
| `geojson::FeatureWriter` | unknown | 0 (—) | 0 | no |
| `geojson::JsonObject` | unknown | 0 (—) | 0 | no |
| `geojson::JsonValue` | unknown | 0 (—) | 0 | no |
| `geojson::LineStringType` | unknown | 0 (—) | 0 | no |
| `geojson::PointType` | unknown | 0 (—) | 0 | no |
| `geojson::PolygonType` | unknown | 0 (—) | 0 | no |
| `geojson::Result` | unknown | 0 (—) | 0 | no |
| `geojson::Value` | unknown | 0 (—) | 0 | no |
