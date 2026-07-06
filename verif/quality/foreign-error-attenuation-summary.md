# Foreign error handling attenuation summary

_Generated: 2026-07-06_

---

Typed foreign sites: **588** — preserved **433**, chain breaks **75**, pending infra **2**, neutral **78**.

**Preservation rate** (preserved / (preserved + chain breaks)): **85.2%**. **Migration backlog** (chain breaks + pending infra): **77**.

## Resolution strategies

- `ERROR-RESOLUTION-ADD-INFRA-THEN-QUESTION-MARK`: 2
- `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`: 433
- `ERROR-RESOLUTION-MANUAL-REVIEW`: 78
- `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`: 75

## By foreign error type

| Foreign error type | Preserved | Chain breaks | Pending infra | Total | Preservation rate | Primary resolution |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `serde_json::Error` | 21 | 41 | 0 | 111 | 34% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `syn::Error` | 16 | 22 | 0 | 45 | 42% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `std::io::Error` | 149 | 10 | 1 | 180 | 94% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `csv::Error` | 64 | 2 | 1 | 69 | 97% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `std::fmt::Error` | 174 | 0 | 0 | 174 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `cargo_metadata::Error` | 9 | 0 | 0 | 9 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
