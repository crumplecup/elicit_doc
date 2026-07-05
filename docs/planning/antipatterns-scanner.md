# Antipatterns scanner

Planning document for **probe-based antipattern quality loops**: syn scans of
crate `src/` trees, committed checklists under `verif/quality/`, and incremental
conversion batches. Probes feed future heuristic strategies; Phase 1 is
**inventory only**.

Resolution strategies are **out of scope** for Phase 1 — this pass produces the
baseline diagnostic only.

Complements [tracing](tracing-instrument-scanner.md), [derive
patterns](derive-patterns-scanner.md), and [panic
sources](panic-sources-scanner.md) scanners.

---

## Problem

Typed error handling (`derive_more`, crate-local error enums) is project policy,
but `Box<dyn Error>` erases type information and blocks structured conversion.
There is no workspace inventory of where boxed trait-object errors appear.

---

## Enforcement loop

```text
scan (syn)  →  antipatterns.checklist.md + antipatterns.csv  →  fix in batches  →  re-scan
                     ↑                                                              |
                     └──────────── committed to verif/quality/ ────────────────────┘
```

CLI:

```text
elicit_doc quality antipatterns [--crate-name CRATE]
just quality-antipatterns
```

Artifacts:

| Checked in | Cache (gitignored) |
| --- | --- |
| `antipatterns.checklist.md`, `antipatterns.csv`, | `{crate}.antipatterns.scan.json` |
| `antipatterns-summary.md` | |

---

## Probes (Phase 1)

Each row gets a **rule_id**, **context** (module + fn/method), **file:line**,
and **snippet** (the matched type).

| Rule ID | Probe |
| --- | --- |
| `ANTIPATTERN-BOX-DYN-ERROR-001` | `Box<dyn … Error …>` type (including `Send + Sync` bounds) |

**Matches:** return types, parameters, struct fields, type aliases, nested inside
`Result<_, Box<dyn Error>>`, etc. — any `Type` node in the AST.

**Does not match:**

- `&dyn std::error::Error` (reference to trait object, not boxed)
- `Box<dyn std::fmt::Display>` and other non-`Error` trait objects
- `#[cfg(test)]` modules (same as other quality scans)

Future probes (not Phase 1): `unwrap`, stringly-typed errors, manual `impl Error`,
etc.

---

## Working mode

- Checklist is a **baseline inventory** — not an all-or-nothing sprint.
- Resolution strategies will be decided per probe in follow-up docs.
- Re-scan after each batch of fixes to track trend.

---

## Implementation phases

### Phase 1 — Scanner + baseline (this document)

- [x] `src/quality/antipatterns/` syn scan
- [x] CLI + `just quality-antipatterns`
- [x] Fixtures + integration tests
- [x] Dogfood baseline for `elicit_doc` (expected: zero findings in `src/`)

### Phase 2 — Resolution (future)

- Per-probe conversion guidance (e.g. `ElicitDocError` / `derive_more` patterns)
- Optional allowlist for intentional boundary exceptions

---

## Related

- [Error reporting boundary](error-reporting-boundary.md) — miette at CLI/test edges;
  library keeps typed errors.
