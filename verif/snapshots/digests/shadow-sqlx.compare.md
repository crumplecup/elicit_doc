# Shadow mirror compare: sqlx ↔ elicit_sqlx

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_sqlx-sqlx`
- Shadow cache key: `member-elicit_sqlx`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 24 | 88 | +64 |
| Enum | 4 | 3 | -1 |
| TypeAlias | 8 | 3 | -5 |
| Trait | 23 | 5 | -18 |
| Function | 9 | 25 | +16 |
| Macro | 13 | 0 | -13 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 36 | 94 | +58 |
| **Assessable total** | 81 | 124 | +43 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 9 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 5 |
| Upstream not mirrored | 76 |
| Shadow-only (total) | 119 |
| Shadow-only (infrastructure) | 35 |
| Shadow-only (possibly stale) | 84 |
| Same bare name, disjoint kinds | 1 |

_Pre-assess mirror coverage potential: 6.2% (5/81 assessable upstream items have a shadow name match)._
