# Shadow mirror compare: serde ↔ elicit_serde

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_serde-serde`
- Shadow cache key: `member-elicit_serde`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 0 | 2 | +2 |
| Enum | 0 | 0 | 0 |
| TypeAlias | 0 | 0 | 0 |
| Trait | 4 | 6 | +2 |
| Function | 0 | 2 | +2 |
| Macro | 1 | 0 | -1 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 0 | 2 | +2 |
| **Assessable total** | 5 | 10 | +5 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 0 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 1 |
| Upstream not mirrored | 4 |
| Shadow-only (total) | 9 |
| Shadow-only (infrastructure) | 4 |
| Shadow-only (possibly stale) | 5 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 20.0% (1/5 assessable upstream items have a shadow name match)._
