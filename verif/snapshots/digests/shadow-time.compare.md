# Shadow mirror compare: time ↔ elicit_time

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_time-time`
- Shadow cache key: `member-elicit_time`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 61 | 23 | -38 |
| Enum | 24 | 0 | -24 |
| TypeAlias | 3 | 1 | -2 |
| Trait | 8 | 0 | -8 |
| Function | 42 | 6 | -36 |
| Macro | 8 | 0 | -8 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 88 | 24 | -64 |
| **Assessable total** | 146 | 30 | -116 |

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
| Upstream not mirrored | 144 |
| Shadow-only (total) | 28 |
| Shadow-only (infrastructure) | 8 |
| Shadow-only (possibly stale) | 20 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 1.4% (2/146 assessable upstream items have a shadow name match)._
