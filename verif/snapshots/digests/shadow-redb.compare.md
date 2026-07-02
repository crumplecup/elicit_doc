# Shadow mirror compare: redb ↔ elicit_redb

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_redb-redb`
- Shadow cache key: `member-elicit_redb`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 30 | 21 | -9 |
| Enum | 10 | 8 | -2 |
| TypeAlias | 1 | 0 | -1 |
| Trait | 10 | 0 | -10 |
| Function | 0 | 0 | 0 |
| Macro | 0 | 0 | 0 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 41 | 29 | -12 |
| **Assessable total** | 51 | 29 | -22 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 0 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 15 |
| Upstream not mirrored | 36 |
| Shadow-only (total) | 14 |
| Shadow-only (infrastructure) | 2 |
| Shadow-only (possibly stale) | 12 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 29.4% (15/51 assessable upstream items have a shadow name match)._
