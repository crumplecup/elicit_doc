# Shadow mirror compare: time ↔ elicit_time

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_time-time`
- Shadow cache key: `member-elicit_time`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 33 | 23 | -10 |
| Enum | 24 | 0 | -24 |
| TypeAlias | 3 | 1 | -2 |
| Trait | 8 | 0 | -8 |
| Function | 42 | 6 | -36 |
| Macro | 7 | 0 | -7 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 60 | 24 | -36 |
| **Assessable total** | 117 | 30 | -87 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 42 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 2 |
| Upstream not mirrored | 115 |
| Shadow-only (total) | 28 |
| Shadow-only (infrastructure) | 8 |
| Shadow-only (possibly stale) | 20 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 1.7% (2/117 assessable upstream items have a shadow name match)._
