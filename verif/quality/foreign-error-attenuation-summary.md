# Foreign error handling attenuation summary

_Generated: 2026-07-05_

---

Typed foreign sites: **222** — preserved **218**, chain breaks **0**, pending infra **0**, neutral **4**.

**Preservation rate** (preserved / (preserved + chain breaks)): **100.0%**. **Migration backlog** (chain breaks + pending infra): **0**.

## Resolution strategies

- `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`: 218
- `ERROR-RESOLUTION-MANUAL-REVIEW`: 4

## By foreign error type

| Foreign error type | Preserved | Chain breaks | Pending infra | Total | Preservation rate | Primary resolution |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `std::io::Error` | 127 | 0 | 0 | 131 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `csv::Error` | 56 | 0 | 0 | 56 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `serde_json::Error` | 20 | 0 | 0 | 20 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `cargo_metadata::Error` | 9 | 0 | 0 | 9 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `syn::Error` | 6 | 0 | 0 | 6 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
