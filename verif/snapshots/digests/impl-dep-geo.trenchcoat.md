# Trenchcoat overlay: geo

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 72 |
| Orphan-blocked (missing serde/schema) | 0 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 0 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `geo::Closest` | unknown | 0 (—) | 0 | no |
| `geo::Intersections` | unknown | 0 (—) | 0 | no |
| `geo::PreparedGeometry` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::AffineTransform` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::BallTree` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::BallTreeBuilder` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::Euclidean` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::GeodesicMeasure` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::HaversineMeasure` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::KMeansError` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::KMeansParams` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::LineIntersection` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::MonoPoly` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::MonotoneChain` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::MonotoneChainGeometry` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::MonotoneChainLineString` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::MonotoneChainMultiLineString` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::MonotoneChainMultiPolygon` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::MonotoneChainPolygon` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::MonotonicPolygons` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::OpType` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::Orientation` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::PointWithData` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::Rhumb` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::VoronoiClip` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::VoronoiError` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::VoronoiParams` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::ball_tree::NearestNeighbour` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::buffer::BufferStyle` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::concave_hull::ConcaveHullOptions` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::coordinate_position::CoordPos` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::dimensions::Dimensions` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::extremes::Extreme` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::extremes::Outcome` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::indexed::IntervalTreeMultiPolygon` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::kernels::RobustKernel` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::kernels::SimpleKernel` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::kmeans::KMeansInitError` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::lines_iter::LineStringIter` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::lines_iter::MapLinesIter` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::orient::Direction` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::outlier_detection::PreparedDetector` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::relate::GeometryGraph` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::relate::IntersectionMatrix` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::repair_polygon::RepairPolygonError` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_delaunay::DelaunayTriangulationConfig` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_delaunay::Triangles` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_delaunay::TriangulationError` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_delaunay::TriangulationResult` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_earcut::Iter` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_earcut::RawTriangulation` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_spade::SpadeTriangulationConfig` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_spade::Triangles` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_spade::TriangulationError` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::triangulate_spade::TriangulationResult` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::CoordIndex` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::GeometryIndex` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidGeometry` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidGeometryCollection` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidLine` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidLineString` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidMultiLineString` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidMultiPoint` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidMultiPolygon` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidPoint` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidPolygon` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidRect` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::InvalidTriangle` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::validation::RingRole` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::vincenty_distance::FailedToConvergeError` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::winding_order::Points` | unknown | 0 (—) | 0 | no |
| `geo::algorithm::winding_order::WindingOrder` | unknown | 0 (—) | 0 | no |
