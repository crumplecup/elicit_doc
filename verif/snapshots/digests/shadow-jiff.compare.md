# Shadow mirror compare: jiff ↔ elicit_jiff

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_jiff-jiff`
- Shadow cache key: `member-elicit_jiff`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 75 | 26 | -49 |
| Enum | 15 | 0 | -15 |
| TypeAlias | 0 | 2 | +2 |
| Trait | 5 | 0 | -5 |
| Function | 41 | 6 | -35 |
| Macro | 0 | 0 | 0 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 90 | 28 | -62 |
| **Assessable total** | 136 | 34 | -102 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 41 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 2 |
| Upstream not mirrored | 134 |
| Shadow-only (total) | 32 |
| Shadow-only (infrastructure) | 8 |
| Shadow-only (possibly stale) | 24 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 1.5% (2/136 assessable upstream items have a shadow name match)._
