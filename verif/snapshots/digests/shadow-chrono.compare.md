# Shadow mirror compare: chrono ↔ elicit_chrono

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_chrono-chrono`
- Shadow cache key: `member-elicit_chrono`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 27 | 24 | -3 |
| Enum | 12 | 0 | -12 |
| TypeAlias | 3 | 2 | -1 |
| Trait | 8 | 0 | -8 |
| Function | 4 | 6 | +2 |
| Macro | 0 | 0 | 0 |
| Constant | 8 | 0 | -8 |
| Other | 0 | 0 | 0 |
| **Types total** | 42 | 26 | -16 |
| **Assessable total** | 62 | 32 | -30 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 4 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 3 |
| Upstream not mirrored | 59 |
| Shadow-only (total) | 29 |
| Shadow-only (infrastructure) | 8 |
| Shadow-only (possibly stale) | 21 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 4.8% (3/62 assessable upstream items have a shadow name match)._
