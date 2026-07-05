# Foreign error handling attenuation

Planning document for the **attenuator layer** that joins positive and negative
error-handling probes into one foreign-error occurrence list with baked-in
resolution metrics.

---

## Concept

```text
Phase 2b foreign-error-types     Phase 3 positive probe (error-chain-preserved)
         │                                      │
         └──────────────┬───────────────────────┘
                        ▼
              foreign-error-attenuation.*
         (good code + bad code + resolution per site)
                        │
                        ▼
              metrics: preservation rate, migration backlog
```

Each **typed foreign error site** gets:

| Field | Meaning |
| --- | --- |
| `handling_class` | `CHAIN-PRESERVED` / `CHAIN-BREAK` / `PENDING-INFRA` / `NEUTRAL` |
| `bad_pattern` | Observed antipattern at the site (chain-break `map_err`, etc.) |
| `good_pattern` | Target code (from positive probe or generated template) |
| `resolution_id` | Strategy ID for rollup metrics |
| `resolution` | Human-readable migration steps |

---

## Handling classes

| Class | Negative / positive source | Resolution |
| --- | --- | --- |
| **Chain preserved** | Positive probe match at same `file:line` | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` |
| **Chain break** | `foreign-error-types` row with `chain_break=true` | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` — wrapper + `From` + preserving `map_err` |
| **Pending infrastructure** | Foreign `?` without preserved match | `ERROR-RESOLUTION-ADD-INFRA-THEN-QUESTION-MARK` |
| **Neutral** | Other typed foreign exposure | `ERROR-RESOLUTION-MANUAL-REVIEW` |

Site join key: `file` + `line` between foreign typing and positive propagation probes.

---

## Metrics (summary artifact)

| Metric | Formula |
| --- | --- |
| **Preservation rate** | `chain_preserved / (chain_preserved + chain_breaks)` |
| **Migration backlog** | `chain_breaks + pending_infrastructure` |
| **By foreign type** | Per-type preserved / breaks / pending + primary resolution |

---

## Artifacts

Produced by `just quality-error-sites`:

| File | Content |
| --- | --- |
| `foreign-error-attenuation.csv` | Full join inventory |
| `foreign-error-attenuation.checklist.md` | Good/bad/resolution checklist |
| `foreign-error-attenuation-summary.md` | Workspace metrics |

---

## `elicit_doc` baseline expectation

After wrapper/`From` migration (2026-07): **100% preservation rate**, **0**
migration backlog on typed foreign boundaries. Four neutral sites remain
(`.ok()?` / manual review).

---

## Related

- [Error sites inventory](error-sites-inventory.md)
- [Error chain preservation probe](error-chain-preservation-probe.md)

---

## Implementation status

- [x] `src/quality/error_attenuator/` assess + report
- [x] Wired into `quality error-sites` pipeline
- [x] Fixtures + integration tests
- [x] Dogfood baseline
