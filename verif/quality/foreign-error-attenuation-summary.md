# Foreign error handling attenuation summary

_Generated: 2026-07-07_

---

Typed foreign sites: **478** — preserved **465**, chain breaks **0**, pending infra **0**, neutral **13**.

**Preservation rate** (preserved / (preserved + chain breaks)): **100.0%**. **Migration backlog** (chain breaks + pending infra): **0**.

## Resolution strategies

- `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR`: 465
- `ERROR-RESOLUTION-MANUAL-REVIEW`: 13

## By foreign error type

| Foreign error type | Preserved | Chain breaks | Pending infra | Total | Preservation rate | Primary resolution |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `std::fmt::Error` | 219 | 0 | 0 | 219 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `std::io::Error` | 147 | 0 | 0 | 153 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `csv::Error` | 68 | 0 | 0 | 68 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `serde_json::Error` | 12 | 0 | 0 | 19 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `syn::Error` | 10 | 0 | 0 | 10 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| `cargo_metadata::Error` | 9 | 0 | 0 | 9 | 100% | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
