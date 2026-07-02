# Trenchcoat overlay: rstar

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 17 |
| Orphan-blocked (missing serde/schema) | 9 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 9 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `rstar::AABB` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::ParentNode` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::RTree` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::RTreeNode` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::primitives::CachedEnvelope` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::primitives::GeomWithData` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::primitives::Line` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::primitives::PointWithData` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::primitives::Rectangle` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `rstar::DefaultParams` | unknown | 0 (—) | 0 | no |
| `rstar::RStarInsertionStrategy` | unknown | 0 (—) | 0 | no |
| `rstar::algorithm::iterators::DrainIterator` | unknown | 0 (—) | 0 | no |
| `rstar::algorithm::iterators::IntersectionIterator` | unknown | 0 (—) | 0 | no |
| `rstar::algorithm::iterators::IntoIter` | unknown | 0 (—) | 0 | no |
| `rstar::algorithm::iterators::NearestNeighborDistance2Iterator` | unknown | 0 (—) | 0 | no |
| `rstar::algorithm::iterators::NearestNeighborIterator` | unknown | 0 (—) | 0 | no |
| `rstar::primitives::ObjectRef` | unknown | 0 (—) | 0 | no |
