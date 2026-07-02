# Trenchcoat overlay: georaster

_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._

## Summary

| Metric | Count |
|--------|------:|
| Foreign types in inventory | 5 |
| Orphan-blocked (missing serde/schema) | 5 |
| Direct-eligible | 0 |
| With trenchcoat wrapper | 0 |
| With complete trenchcoat | 0 |
| Orphan-blocked & unwrapped | 5 |

## Foreign types

| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |
|--------------|----------------|----------|--------:|---------------:|
| `georaster::Coordinate` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `georaster::geotiff::GeoTiffReader` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `georaster::geotiff::ImageInfo` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `georaster::geotiff::Pixels` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
| `georaster::geotiff::RasterValue` | orphan-blocked, unwrapped | 0 (—) | 0 | yes |
