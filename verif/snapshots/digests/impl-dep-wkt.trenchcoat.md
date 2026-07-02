# Trenchcoat overlay: wkt

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 13 |
| Orphan-blocked (missing serde/schema) | 1 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 1 |
| With complete trenchcoat | 1 |
| Orphan-blocked & unwrapped | 0 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `wkt::error::Error` | unknown | 0 (—) | 0 | no |
| `wkt::geo_types_from_wkt::Error` | unknown | 0 (—) | 0 | no |
| `wkt::types::Coord` | unknown | 0 (—) | 0 | no |
| `wkt::types::Dimension` | unknown | 0 (—) | 0 | no |
| `wkt::types::GeometryCollection` | unknown | 0 (—) | 0 | no |
| `wkt::types::GeometryType` | unknown | 0 (—) | 0 | no |
| `wkt::types::LineString` | unknown | 0 (—) | 0 | no |
| `wkt::types::MultiLineString` | unknown | 0 (—) | 0 | no |
| `wkt::types::MultiPoint` | unknown | 0 (—) | 0 | no |
| `wkt::types::MultiPolygon` | unknown | 0 (—) | 0 | no |
| `wkt::types::Point` | unknown | 0 (—) | 0 | no |
| `wkt::types::Polygon` | unknown | 0 (—) | 0 | no |
| `wkt::Wkt` | trenchcoat (complete) | 1 (elicitation::primitives::wkt_types::wkt_geom::WktGeom) | 1 | yes |
