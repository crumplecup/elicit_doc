# Foreign error types checklist (chain breaks)

_Generated: 2026-07-07_

**Chain breaks:** 0

Sites where a std / third-party `Result` error is converted via `.map_err(…)` — the point where error-chain preservation is lost. Grouped by inferred foreign type. Full inferred inventory (including non-chain-break sites) is in `foreign-error-types.csv`. Resolution strategies live in `foreign-error-attenuation.*`.

