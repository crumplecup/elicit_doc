# Trenchcoat overlay: geo-types

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 16 |
| Orphan-blocked (missing serde/schema) | 0 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 1 |
| With complete trenchcoat | 1 |
| Orphan-blocked & unwrapped | 0 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `geo_types::Error` | unknown | 0 (—) | 0 | no |
| `geo_types::InvalidRectCoordinatesError` | unknown | 0 (—) | 0 | no |
| `geo_types::PointsIter` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::Coord` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::Coordinate` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::GeometryCollection` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::Line` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::LineString` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::MultiLineString` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::MultiPoint` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::MultiPolygon` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::Point` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::Polygon` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::Rect` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::Triangle` | unknown | 0 (—) | 0 | no |
| `geo_types::geometry::Geometry` | trenchcoat (complete) | 1 (elicitation::primitives::geo_types::geometry::GeoGeometry) | 1 | no |
