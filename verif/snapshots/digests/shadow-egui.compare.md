# Shadow mirror compare: egui ↔ elicit_egui

_Paradigm: shadow mirror — wrappers intentionally reuse upstream bare names._

- Target cache key: `shadow-dep-elicit_egui-egui`
- Shadow cache key: `member-elicit_egui`

## Surface by kind

| Kind | Upstream | Shadow | Δ shadow−upstream |
|------|--------:|-------:|------------------:|
| Struct | 169 | 146 | -23 |
| Enum | 50 | 17 | -33 |
| TypeAlias | 15 | 0 | -15 |
| Trait | 15 | 0 | -15 |
| Function | 45 | 84 | +39 |
| Macro | 4 | 0 | -4 |
| Constant | 12 | 0 | -12 |
| Other | 0 | 0 | 0 |
| **Types total** | 234 | 163 | -71 |
| **Assessable total** | 310 | 247 | -63 |

## Function breakdown (upstream)

| Role | Count |
|------|------:|
| Free functions | 45 |
| Inherent methods | 0 |
| Trait methods | 0 |

## Mirror readiness (name + kind heuristic)

| Metric | Count |
|--------|------:|
| Matched mirror slots | 5 |
| Upstream not mirrored | 305 |
| Shadow-only (total) | 242 |
| Shadow-only (infrastructure) | 131 |
| Shadow-only (possibly stale) | 111 |
| Same bare name, disjoint kinds | 0 |

_Pre-assess mirror coverage potential: 1.6% (5/310 assessable upstream items have a shadow name match)._
