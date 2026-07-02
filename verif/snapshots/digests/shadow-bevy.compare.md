# Shadow mirror compare: bevy ↔ elicit_bevy

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_bevy-bevy`
- Shadow cache key: `member-elicit_bevy`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 130 | 659 | +529 |
| Enum | 29 | 65 | +36 |
| TypeAlias | 0 | 4 | +4 |
| Trait | 11 | 16 | +5 |
| Function | 0 | 12 | +12 |
| Macro | 2 | 2 | 0 |
| Constant | 0 | 0 | 0 |
| Other | 0 | 0 | 0 |
| **Types total** | 159 | 728 | +569 |
| **Assessable total** | 172 | 758 | +586 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 0 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 10 |
| Upstream not mirrored | 162 |
| Shadow-only (total) | 748 |
| Shadow-only (infrastructure) | 357 |
| Shadow-only (possibly stale) | 391 |
| Same bare name, disjoint kinds | 3 |

_Pre-assess mirror coverage potential: 5.8% (10/172 assessable upstream items have a shadow name match)._
