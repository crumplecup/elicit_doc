# Shadow mirror compare: tokio ↔ elicit_tokio

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_tokio-tokio`
- Shadow cache key: `member-elicit_tokio`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 134 | 184 | +50 |
| Enum | 10 | 2 | -8 |
| TypeAlias | 3 | 1 | -2 |
| Trait | 10 | 4 | -6 |
| Function | 61 | 0 | -61 |
| Macro | 7 | 0 | -7 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 147 | 187 | +40 |
| **Assessable total** | 225 | 191 | -34 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 61 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 6 |
| Upstream not mirrored | 219 |
| Shadow-only (total) | 185 |
| Shadow-only (infrastructure) | 141 |
| Shadow-only (possibly stale) | 44 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 2.7% (6/225 assessable upstream items have a shadow name match)._
