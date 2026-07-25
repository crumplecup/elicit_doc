# Code quality report

_Generated: 2026-07-09_

**Total open items:** 19901

Resolve issues in the order below. Each area has a checklist (action items) and a summary (workspace rollup). Error-handling detail also lives in `internal-error-chain.checklist.md`, `foreign-error-types.checklist.md`, and `antipatterns.checklist.md`.

## Resolution order

| Priority | Area | Open items | Checklist | Summary |
| ---: | --- | ---: | --- | --- |
| 1 | Error handling | 1319 | [`foreign-error-attenuation.checklist.md`](foreign-error-attenuation.checklist.md) | [`foreign-error-attenuation-summary.md`](foreign-error-attenuation-summary.md) |
| 2 | Panicking APIs | 596 | [`panics.checklist.md`](panics.checklist.md) | [`panics-summary.md`](panics-summary.md) |
| 3 | Derive patterns | 2932 | [`derives.checklist.md`](derives.checklist.md) | [`derives-summary.md`](derives-summary.md) |
| 4 | Allow attributes | 35 | [`allows.checklist.md`](allows.checklist.md) | [`allows-summary.md`](allows-summary.md) |
| 5 | Tracing instrumentation | 14918 | [`tracing-instrument.checklist.md`](tracing-instrument.checklist.md) | [`tracing-summary.md`](tracing-summary.md) |
| 6 | Modularity | 101 | [`modularity.checklist.md`](modularity.checklist.md) | [`modularity-summary.md`](modularity-summary.md) |

## 1. Error handling

**Open items:** 1319

_migration backlog **78** (chain breaks **76** + pending infra **2**), internal compliance **6**, antipatterns **1235**, manual review **89**_

- Checklist: [`foreign-error-attenuation.checklist.md`](foreign-error-attenuation.checklist.md)
- Summary: [`foreign-error-attenuation-summary.md`](foreign-error-attenuation-summary.md)

## 2. Panicking APIs

**Open items:** 596

_panic **94**, unreachable **28**, expect **474**, compile_error **0**_

- Checklist: [`panics.checklist.md`](panics.checklist.md)
- Summary: [`panics-summary.md`](panics-summary.md)

## 3. Derive patterns

**Open items:** 2932

_builder **16**, getter **74**, setter **5**, new **199**, pub_field **2638**_

- Checklist: [`derives.checklist.md`](derives.checklist.md)
- Summary: [`derives-summary.md`](derives-summary.md)

## 4. Allow attributes

**Open items:** 35

_allow attributes **35**_

- Checklist: [`allows.checklist.md`](allows.checklist.md)
- Summary: [`allows-summary.md`](allows-summary.md)

## 5. Tracing instrumentation

**Open items:** 14918

_**5469** / **20387** public functions instrumented (26.8% coverage)_

- Checklist: [`tracing-instrument.checklist.md`](tracing-instrument.checklist.md)
- Summary: [`tracing-summary.md`](tracing-summary.md)

## 6. Modularity

**Open items:** 101

_large files **82**, large functions **19** (checklist cutoffs; **296** inventory rows tracked in CSV)_

- Checklist: [`modularity.checklist.md`](modularity.checklist.md)
- Summary: [`modularity-summary.md`](modularity-summary.md)

