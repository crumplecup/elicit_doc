# Quality workspace summary

_Generated: 2026-07-09_

**Total open items:** 19901

Bird's-eye view after running quality heuristics on the workspace. Per-heuristic rollups live in `*-summary.md` files; resolution priority and area notes are in [`quality-report.md`](quality-report.md).

## Heuristics

| Priority | Heuristic | Open items | Checklist | Rollup | Notes |
| ---: | --- | ---: | --- | --- | --- |
| 1 | Error handling | 1319 | [`foreign-error-attenuation.checklist.md`](foreign-error-attenuation.checklist.md) | [`foreign-error-attenuation-summary.md`](foreign-error-attenuation-summary.md) | migration backlog **78** (chain breaks **76** + pending infra **2**), internal compliance **6**, antipatterns **1235**, manual review **89** |
| 2 | Panicking APIs | 596 | [`panics.checklist.md`](panics.checklist.md) | [`panics-summary.md`](panics-summary.md) | panic **94**, unreachable **28**, expect **474**, compile_error **0** |
| 3 | Derive patterns | 2932 | [`derives.checklist.md`](derives.checklist.md) | [`derives-summary.md`](derives-summary.md) | builder **16**, getter **74**, setter **5**, new **199**, pub_field **2638** |
| 4 | Allow attributes | 35 | [`allows.checklist.md`](allows.checklist.md) | [`allows-summary.md`](allows-summary.md) | allow attributes **35** |
| 5 | Tracing instrumentation | 14918 | [`tracing-instrument.checklist.md`](tracing-instrument.checklist.md) | [`tracing-summary.md`](tracing-summary.md) | **5469** / **20387** public functions instrumented (26.8% coverage) |
| 6 | Modularity | 101 | [`modularity.checklist.md`](modularity.checklist.md) | [`modularity-summary.md`](modularity-summary.md) | large files **82**, large functions **19** (checklist cutoffs; **296** inventory rows tracked in CSV) |

