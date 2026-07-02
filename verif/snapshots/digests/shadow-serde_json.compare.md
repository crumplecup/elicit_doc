# Shadow mirror compare: serde_json ↔ elicit_serde_json

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_serde_json-serde_json`
- Shadow cache key: `member-elicit_serde_json`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 21 | 23 | +2 |
| Enum | 4 | 3 | -1 |
| TypeAlias | 1 | 3 | +2 |
| Trait | 6 | 0 | -6 |
| Function | 11 | 0 | -11 |
| Macro | 1 | 0 | -1 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 26 | 29 | +3 |
| **Assessable total** | 44 | 29 | -15 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 11 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 1 |
| Upstream not mirrored | 43 |
| Shadow-only (total) | 28 |
| Shadow-only (infrastructure) | 6 |
| Shadow-only (possibly stale) | 22 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 2.3% (1/44 assessable upstream items have a shadow name match)._
