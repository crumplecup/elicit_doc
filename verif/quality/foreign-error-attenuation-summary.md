# Foreign error handling attenuation summary

_Generated: 2026-07-06_

---

Typed foreign sites: **635** — preserved **477**, chain breaks **76**, pending infra **2**, neutral **80**.

**Preservation rate** (preserved / (preserved + chain breaks)): **86.3%**. **Migration backlog** (chain breaks + pending infra): **78**.

## Resolution strategies

- `ERROR-RESOLUTION-ADD-INFRA-THEN-QUESTION-MARK`: 2
- `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`: 477
- `ERROR-RESOLUTION-MANUAL-REVIEW`: 80
- `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`: 76

## By foreign error type

| Foreign error type | Preserved | Chain breaks | Pending infra | Total | Preservation rate | Primary resolution |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `serde_json::Error` | 23 | 42 | 0 | 116 | 35% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `syn::Error` | 19 | 22 | 0 | 48 | 46% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `std::io::Error` | 159 | 10 | 1 | 190 | 94% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `csv::Error` | 72 | 2 | 1 | 77 | 97% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `std::fmt::Error` | 195 | 0 | 0 | 195 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `cargo_metadata::Error` | 9 | 0 | 0 | 9 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
