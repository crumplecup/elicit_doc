# Panic sources scanner

Planning document for a **syn-based quality loop** that inventories
`panic!`, `unreachable!`, `.expect(…)`, `.unwrap(…)`, and `compile_error!` sites
in `src/` and `tests/` (excluding `tests/fixtures/`), then tracks them in
checklists under `verif/quality/`.

Resolution strategies (replace with proper error handling, remove dead paths,
etc.) are **out of scope** for Phase 1 — this pass produces the baseline
diagnostic only.

Complements [tracing](tracing-instrument-scanner.md) and
[derive patterns](derive-patterns-scanner.md) scanners: same machinery
(`src/quality/`, `elicit_doc quality …`, committed reports + cache).

---

## Problem

Panicking APIs hide control-flow bugs and make library boundaries brittle.
There is no workspace inventory of where we rely on them today.

---

## Enforcement loop

```text
scan (syn)  →  panics.checklist.md + panics.csv  →  fix in batches  →  re-scan
                     ↑                                              |
                     └──────────── committed to verif/quality/ ──────┘
```

CLI:

```text
elicit_doc quality panics [--crate-name CRATE]
just quality-panics
```

Artifacts:

| Checked in | Cache (gitignored) |
| --- | --- |
| `panics.checklist.md`, `panics.csv`, | `{crate}.panics.scan.json` |
| `panics-summary.md` | |

---

## Detection rules

Each row gets a **kind**, **context** (module + fn/method), **file:line**,
and **snippet**.

| Kind ID | Source |
| --- | --- |
| `PANIC-SOURCE-PANIC` | `panic!(…)` macro |
| `PANIC-SOURCE-UNREACHABLE` | `unreachable!(…)` macro |
| `PANIC-SOURCE-EXPECT` | `.expect(…)` method call |
| `PANIC-SOURCE-UNWRAP` | `.unwrap(…)` method call |
| `PANIC-SOURCE-COMPILE-ERROR` | `compile_error!(…)` macro |

**Not in scope:** `assert!`, `todo!`, `unimplemented!`, and non-panicking
variants such as `.unwrap_or(…)` / `.unwrap_or_default()`.

**Exclusions:** none by directory. Document intentional sites in
`verif/quality/patches/panics/{crate}.json` (see README). The scanner still detects
patched sites; they appear under **Documented exceptions** in the checklist, not in
open totals.

---

## Working mode

- Checklist is a **baseline inventory** — not an all-or-nothing sprint.
- Fix strategies will be decided per kind in a follow-up doc.
- Re-scan after each batch of fixes to track trend.

---

## Implementation phases

### Phase 1 — Scanner + baseline (this document)

- [x] `src/quality/panics/` syn scan
- [x] CLI + `just quality-panics`
- [x] Fixture tests
- [x] `verif/quality/panics.*` baseline for `elicit_doc`

### Phase 2 — Resolution playbook (future)

- [x] Tests return `miette::Result<()>`; library paths use `ElicitDocResult` + `?`
- [ ] `compile_error!` vs runtime invariant policy

### Phase 3 — elicitation workspace

- [ ] Scan member crates; prioritize fixes

---

## Relationship to other quality loops

- Fewer panics often means **proper error types** — aligns with
  `derive_more` error policy.
- Replacing `.expect` on builder `.build()` with `?` reduces panic sites and
  may interact with derive conversion checklists.
