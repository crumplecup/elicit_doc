# Shadow mirror compare: chrono ↔ elicit_chrono

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_chrono-chrono`
- Shadow cache key: `member-elicit_chrono`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 27 | 42 | +15 |
| Enum | 12 | 0 | -12 |
| TypeAlias | 3 | 2 | -1 |
| Trait | 8 | 0 | -8 |
| Function | 4 | 0 | -4 |
| Macro | 0 | 0 | 0 |
| Constant | 8 | 0 | -8 |
| Other | 0 | 0 | 0 |
| **Types total** | 42 | 44 | +2 |
| **Assessable total** | 62 | 44 | -18 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 4 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 6 |
| Upstream not mirrored | 56 |
| Shadow-only (total) | 38 |
| Shadow-only (infrastructure) | 19 |
| Shadow-only (possibly stale) | 19 |
| Same bare name, disjoint kinds | 1 |

_Pre-assess mirror coverage potential: 9.7% (6/62 assessable upstream items have a shadow name match)._
