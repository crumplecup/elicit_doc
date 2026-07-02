# Shadow mirror compare: reqwest ↔ elicit_reqwest

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_reqwest-reqwest`
- Shadow cache key: `member-elicit_reqwest`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 33 | 66 | +33 |
| Enum | 0 | 5 | +5 |
| TypeAlias | 3 | 2 | -1 |
| Trait | 11 | 8 | -3 |
| Function | 3 | 6 | +3 |
| Macro | 0 | 0 | 0 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 36 | 73 | +37 |
| **Assessable total** | 50 | 87 | +37 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 3 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 29 |
| Upstream not mirrored | 21 |
| Shadow-only (total) | 61 |
| Shadow-only (infrastructure) | 10 |
| Shadow-only (possibly stale) | 51 |
| Same bare name, disjoint kinds | 1 |

_Pre-assess mirror coverage potential: 58.0% (29/50 assessable upstream items have a shadow name match)._
