# Error sites inventory (intermediate artifact)

Planning document for a **two-phase foreign-error quality loop**. Phase 1
inventories every control-flow site that can produce or handle a `Result`
error. Phase 2 partitions that set into **internal** vs **other** (std,
third-party, unresolved edge cases).

Resolution strategies are **out of scope** for both phases initially.

Complements [error reporting boundary](error-reporting-boundary.md),
[antipatterns scanner](antipatterns-scanner.md), and other `src/quality/` loops.

---

## Problem

Foreign error types are often erased at the call site (`map_err(|e|
e.to_string())`), so we cannot jump straight to a foreign-type checklist.
We need a broader intermediate inventory first, then classify rows in a
second pass.

---

## Two-phase model

```text
Phase 1 (this document)
  syn scan  →  error-sites.csv + checklist  →  committed intermediate artifact

Phase 2 (future)
  partition + optional signature lookup  →  foreign-errors.csv / internal-errors.csv
                     ↑
                     └── reads Phase 1 rows; adds origin_class column
```

### Phase 1 — all error sites

Each row is one **site**, not one error type:

| Column | Meaning |
| --- | --- |
| `site_kind` | How the error enters control flow |
| `context` | Module + fn/method |
| `file`, `line` | Location |
| `source_snippet` | Expression whose `Result` is involved (callee / receiver) |
| `site_snippet` | Full site (`?`, `.map_err(…)`, `return Err(…)`, etc.) |

**Site kinds:**

| ID | Pattern |
| --- | --- |
| `ERROR-SITE-QUESTION-MARK` | `expr?` |
| `ERROR-SITE-MAP-ERR` | `expr.map_err(…)` |
| `ERROR-SITE-RETURN-ERR` | `return Err(…)` |
| `ERROR-SITE-IF-LET-ERR` | `if let Err(…) = expr` |
| `ERROR-SITE-MATCH-ERR` | `match expr { Err(…) => … }` |
| `ERROR-SITE-OK-OR` | `option.ok_or(…)` / `ok_or_else(…)` |

**Scope:** crate `src/` trees; exclude `#[cfg(test)]` modules.

**Not in Phase 1:** panics (separate loop), partition columns, rustdoc lookup.

### Phase 2 — partition (future)

Add `origin_class` to each Phase 1 row:

| Class | Typical signals |
| --- | --- |
| **internal** | `source_snippet` is crate API (`read_json`, `scan_crate_*`); `?` on `ElicitDocResult`; `return Err(ElicitDocError::…)`; `ok_or(ElicitDocError::…)` |
| **other** | `source_snippet` is std / dep call before conversion; unresolved callee |
| **edge** | Macros, trait dispatch, ambiguous inference — needs manual review |

The **other** pool is the candidate set for foreign-error typing (Phase 2b:
optional rustdoc signature join).

---

## CLI and artifacts

```text
elicit_doc quality error-sites [--crate-name CRATE]
just quality-error-sites
```

| Checked in | Cache (gitignored) |
| --- | --- |
| `error-sites.csv` | `{crate}.error-sites.scan.json` |
| `error-sites.checklist.md` | `{crate}.error-sites.partition.json` |
| `error-sites-summary.md` | |
| `error-sites-partitioned.csv` | |
| `foreign-errors.checklist.md` | |
| `foreign-error-types.csv` | |
| `foreign-error-types.checklist.md` | |
| `foreign-error-types-summary.md` | |
| `error-chain-preserved-summary.md` | |
| `foreign-error-attenuation.csv` | |
| `foreign-error-attenuation.checklist.md` | |
| `foreign-error-attenuation-summary.md` | |
| `error-sites-partition-summary.md` | |

---

## Implementation status

### Phase 1 — intermediate inventory

- [x] `src/quality/error_sites/` syn scan
- [x] CLI + `just quality-error-sites`
- [x] Fixtures + integration tests
- [x] Dogfood baseline for `elicit_doc`

### Phase 2 — partition

- [x] Add `origin_class` column via heuristics
- [x] Emit `foreign-errors.checklist.md` derived from **other** + **edge** rows
- [x] Emit `error-sites-partitioned.csv` and `error-sites-partition-summary.md`

### Phase 2b — foreign error typing

- [x] Pattern-based inference for std / third-party error types
- [x] `foreign-error-types.csv` with `chain_break` column (`.map_err` sites)
- [x] `foreign-error-types.checklist.md` — chain breaks grouped by type
- [x] `foreign-error-types-summary.md`

Curated rules (low hanging fruit):

| Rule ID | Inferred type | Trigger |
| --- | --- | --- |
| `FOREIGN-ERROR-TYPE-STD-IO-STATUS-001` | `std::io::Error` | `.status(…)` |
| `FOREIGN-ERROR-TYPE-STD-IO-FS-001` | `std::io::Error` | `std::fs::…` |
| `FOREIGN-ERROR-TYPE-STD-IO-UNQUAL-FS-001` | `std::io::Error` | `fs::…` (imported) |
| `FOREIGN-ERROR-TYPE-SERDE-JSON-001` | `serde_json::Error` | `serde_json::from_str` / `to_string` |
| `FOREIGN-ERROR-TYPE-CARGO-METADATA-001` | `cargo_metadata::Error` | `cargo_metadata::…` |
| `FOREIGN-ERROR-TYPE-CSV-WRITER-001` | `csv::Error` | `csv::Writer` / `csv::…` |
| `FOREIGN-ERROR-TYPE-CSV-METHOD-001` | `csv::Error` | `.write_record` / `.flush` |
| `FOREIGN-ERROR-TYPE-SYN-PARSE-001` | `syn::Error` | `syn::parse_file` / `parse2` |

### Phase 3 — attenuation (good vs bad + resolution metrics)

- [x] Join `foreign-error-types` with `error-chain-preserved` propagation sites
- [x] `foreign-error-attenuation.csv` — bad/good/resolution per typed foreign site
- [x] `foreign-error-attenuation.checklist.md` — migration checklist with baked-in resolution
- [x] `foreign-error-attenuation-summary.md` — preservation rate, migration backlog, per-type rollups
- [ ] Optional rustdoc signature join for remaining edge rows

See [foreign error attenuation](foreign-error-attenuation.md).

### Phase 3 (former) — chain preservation probe

Moved to dedicated doc: [error chain preservation probe](error-chain-preservation-probe.md).

- [x] Positive pattern probe (`error-chain-preserved.*`)
- [x] Attenuator join (this phase)

### Future

- [ ] Cross-check preserved sites against registered `From` bridges in `error.rs`
- [ ] Detect `#[from]` on enum variants via attribute scan

---

## Related

- [Antipatterns scanner](antipatterns-scanner.md) — `Box<dyn Error>` probe
- [Error reporting boundary](error-reporting-boundary.md) — typed errors in lib; miette at edges
