# Foreign error handling attenuation summary

_Generated: 2026-07-09_

---

Typed foreign sites: **732** — preserved **565**, chain breaks **76**, pending infra **2**, neutral **89**.

**Preservation rate** (preserved / (preserved + chain breaks)): **88.1%**. **Migration backlog** (chain breaks + pending infra): **78**.

## Resolution strategies

- `ERROR-RESOLUTION-ADD-INFRA-THEN-QUESTION-MARK`: 2
- `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`: 565
- `ERROR-RESOLUTION-MANUAL-REVIEW`: 89
- `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR`: 76

## By foreign error type

| Foreign error type | Preserved | Chain breaks | Pending infra | Total | Preservation rate | Primary resolution |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `serde_json::Error` | 14 | 42 | 0 | 113 | 25% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `syn::Error` | 21 | 22 | 0 | 50 | 49% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `std::io::Error` | 184 | 10 | 1 | 218 | 95% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `csv::Error` | 80 | 2 | 1 | 85 | 98% | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` |
| `std::fmt::Error` | 257 | 0 | 0 | 257 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `cargo_metadata::Error` | 9 | 0 | 0 | 9 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
