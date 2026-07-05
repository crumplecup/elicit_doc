# Error chain preservation probe

Planning document for a **positive-pattern quality probe**: foreign std /
third-party errors wrapped in a `source`-bearing type, carried by an umbrella
`ErrorKind` payload, and propagated with `?` (directly or after
chain-preserving `map_err`).

This is the intended counterpart to `foreign-error-types.checklist.md`
(chain **breaks** via stringifying `map_err`).

---

## Target pattern

```text
ForeignError
    ↓ From / map_err (preserve source field)
WrapperSource { source: ForeignError }
    ↓ umbrella ErrorKind variant payload
UmbrellaKind::Domain(WrapperSource)
    ↓ ? propagation
ElicitDocResult<T>
```

Requirements:

1. **Wrapper** struct with `source: ForeignError` (not `String`).
2. **Umbrella** `ErrorKind` variant whose payload is the wrapper (not `String`).
3. **`From<ForeignError>`** bridge (manual or derived).
4. **Propagation** via `?` on a foreign `Result` — either:
   - direct `foreign_call()?` when `From` chain exists, or
   - `foreign_call().map_err(preserve)?` where `preserve` is `Into::into`,
     `Wrapper::from`, or a closure building `{ source: e }` without
     `.to_string()`.

---

## Probe rules

| Rule ID | Detects |
| --- | --- |
| `ERROR-CHAIN-WRAPPER-SOURCE-001` | struct field `source: T` where `T` is not `String` |
| `ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001` | `*ErrorKind` / `*Kind` enum variant with non-`String` payload |
| `ERROR-CHAIN-FROM-BRIDGE-001` | `impl From<Foreign> for Wrapper` |
| `ERROR-CHAIN-PRESERVED-QUESTION-MARK-001` | inferred foreign call + `?`, no stringifying `map_err` in chain |
| `ERROR-CHAIN-PRESERVED-MAP-ERR-001` | preserving `map_err(…)?` on inferred foreign receiver |

Site probes reuse foreign-type inference from `error_sites/foreign_types.rs`.

---

## Artifacts

Produced by `just quality-error-sites` (same run as error-site inventory):

| File | Content |
| --- | --- |
| `error-chain-preserved.csv` | All positive matches |
| `error-chain-preserved.checklist.md` | Reference patterns (`[x]` = exemplar) |
| `error-chain-preserved-summary.md` | Propagation vs infrastructure counts |

Cache: `{crate}.error-chain.scan.json`

---

## `elicit_doc` baseline expectation

After wrapper/`From` migration (2026-07): **100% preservation rate** on typed
foreign boundaries (~218 preserved propagation sites). Infrastructure probes
detect `IoSource`, `CsvSource`, `JsonSource`, etc. in `src/error/`.

---

## Related

- [Error sites inventory](error-sites-inventory.md) — site inventory + partition + foreign typing
- [Error reporting boundary](error-reporting-boundary.md) — miette at CLI/test edges
- `CLAUDE.md` — `bridge_error!` / `error_from!` target pattern in workspace crates

---

## Implementation status

- [x] `src/quality/error_chain/` syn scan
- [x] Wired into `quality error-sites` pipeline
- [x] Fixtures + integration tests
- [x] Dogfood baseline (`elicit_doc`: 0 preserved propagation)

## Future

- [ ] Detect `#[from]` on enum variants via attribute scan
- [ ] Cross-check preserved sites against registered `From` bridges
- [ ] Migration checklist: flip foreign-error chain breaks → preserved pattern
