# Shadow mirror compare: chrono ↔ elicit_chrono

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_chrono-chrono`
- Shadow cache key: `member-elicit_chrono`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 27 | 78 | +51 |
| Enum | 12 | 2 | -10 |
| TypeAlias | 3 | 2 | -1 |
| Trait | 8 | 0 | -8 |
| Function | 4 | 2 | -2 |
| Macro | 0 | 0 | 0 |
| Constant | 8 | 0 | -8 |
| Other | 0 | 0 | 0 |
| **Types total** | 42 | 82 | +40 |
| **Assessable total** | 62 | 84 | +22 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 4 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 40 |
| Upstream not mirrored | 22 |
| Shadow-only (total) | 44 |
| Shadow-only (infrastructure) | 24 |
| Shadow-only (possibly stale) | 20 |
| Same bare name, disjoint kinds | 12 |

_Pre-assess mirror coverage potential: 64.5% (40/62 assessable upstream items have a shadow name match)._
