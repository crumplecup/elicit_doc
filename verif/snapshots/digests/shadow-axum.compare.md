# Shadow mirror compare: axum ↔ elicit_axum

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_axum-axum`
- Shadow cache key: `member-elicit_axum`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 105 | 52 | -53 |
| Enum | 12 | 1 | -11 |
| TypeAlias | 5 | 0 | -5 |
| Trait | 21 | 0 | -21 |
| Function | 32 | 25 | -7 |
| Macro | 2 | 0 | -2 |
| Constant | 13 | 0 | -13 |
| Other | 0 | 0 | 0 |
| **Types total** | 122 | 53 | -69 |
| **Assessable total** | 190 | 78 | -112 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 32 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 0 |
| Upstream not mirrored | 190 |
| Shadow-only (total) | 78 |
| Shadow-only (infrastructure) | 35 |
| Shadow-only (possibly stale) | 43 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 0.0% (0/190 assessable upstream items have a shadow name match)._
