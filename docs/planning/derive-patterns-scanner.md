# Derive patterns scanner (builders / getters / setters / pub fields)

Planning document for a **syn-based quality loop** that finds hand-written
builders, getters, setters, public struct fields, and related patterns that
should use **`derive_builder`**, **`derive_getters`**, **`derive_setters`**, or
**`derive_new`**, then tracks conversion in checklists under `verif/quality/`.

Complements the [tracing instrument scanner](tracing-instrument-scanner.md): same
machinery (`src/quality/`, `elicit_doc quality …`, committed reports + cache).

---

## Problem

Project policy (see root `CLAUDE.md`):

- **Never** hand-roll fluent builders when `derive_builder` fits.
- **Never** hand-write field getters when `derive_getters` fits.
- **Never** hand-write field setters when `derive_setters` fits (`with_` prefix).
- **`derive_new`** for simple constructors with few arguments.
- **Avoid** public struct fields — prefer private fields plus getters, setters,
  builders, or `new`.

Manual patterns duplicate boilerplate, drift from policy, and expand the
**tracing instrument surface** (see [Synergy with tracing](#synergy-with-tracing)).

---

## Working mode

- **More heuristics will land incrementally** — checklists are baseline
  diagnostics, not an all-or-nothing sprint.
- **Do not expect to close every checklist at once.** Convert in priority order;
  re-scan after each batch.
- Derive conversion and tracing instrumentation can proceed in parallel on
  different modules.

---

## Enforcement loop

```text
scan (syn)  →  checklist.md + derives.csv  →  convert crate-by-crate  →  re-scan
                     ↑                                              |
                     └──────────── committed to verif/quality/ ──────┘
```

Same artifact split as tracing:

| Checked in | Cache (gitignored) |
| --- | --- |
| `derives.checklist.md`, `derives.csv`, `summary.md` section | scan JSON, fingerprints |

CLI (proposed):

```text
elicit_doc quality derives [--crate-name CRATE]
```

---

## Detection rules (review-oriented)

Each row gets a **rule ID**, **recommended fix**, and **evidence** (file:line, snippet).

### `DERIVE-BUILDER-001` — manual builder type

**Flag when:**

- Struct name ends with `Builder`, or
- Type has `fn build(self) -> T` (by-value consuming), or
- Fluent chain: ≥2 methods with signature `fn field(mut self, …) -> Self` on
  the same impl (excluding `derive_builder`-generated patterns).

**Recommend:** `#[derive(derive_builder::Builder)]` on the built struct (or
dedicated builder target per policy).

**Exclude:**

- `derive_builder` / `::Builder` already on struct attrs
- Test-only modules (`#[cfg(test)]`, `tests/`)

### `DERIVE-GETTER-001` — trivial field getter

**Flag when:**

- Inherent method `fn name(&self) -> …` (or `&mut self` for mutable access)
- Body is **only** field access: `self.field`, `&self.field`,
  `self.field.clone()`
- Struct field is **private** (public fields don't need getters per policy)

**Recommend:** `derive_getters::Getters` on struct; delete manual method.

**Exclude:**

- Computed accessors (`path.join`, `format!`, loops, `match` with logic)
- Path/layout helpers (`CacheLayout::manifest()`)
- Trait impl items
- Methods named other than field (ident must match field name)

### `DERIVE-SETTER-001` — manual setter

**Flag when:**

- `fn with_field(&mut self, …)` or `fn set_field(&mut self, …)`, or
- `fn field(mut self, val) -> Self` on non-builder config types

**Recommend:** `derive_setters::Setters` with `#[setters(prefix = "with_")]`.

### `DERIVE-NEW-001` — simple constructor candidate

**Flag when:**

- `impl Type { pub fn new(…) -> Self { Self { … } } }` with ≤N params (default 4)
- Body is struct literal filling all fields, no validation branches

**Recommend:** `derive_new::new` or keep if validation required (checklist note).

### `DERIVE-PUB-FIELD-001` — public struct fields

**Flag when:**

- Named or tuple struct has any field with visibility other than private
  (`pub`, `pub(crate)`, `pub(super)`, etc.)

**Recommend:** Make fields private; expose via `derive_getters`, `derive_setters`,
`derive_new`, or `derive_builder` instead of struct literals.

**Exclude (future refinement):**

- Test-only modules (`#[cfg(test)]`, `tests/`)
- Intentional plain-data transfer types (review in checklist)

---

## False-positive controls

| Risk | Mitigation |
| --- | --- |
| Layout “getters” that build paths | Require body ≡ single field read |
| Business methods on data structs | Same; `TraitPrereqs::can_be_direct` excluded |
| Builder-like test fixtures | Same exclusions as tracing scan |
| Proc-macro generated code | Source scan only; no expansion |

Human review remains part of the loop — the checklist is not a blind CI gate
until backlog is small.

---

## elicit_doc dogfood inventory (2026-07-05)

| Item | Rule | Action |
| --- | --- | --- |
| `FunctionRecordBuilder` | BUILDER-001 | **Done** → `derive_builder` on `FunctionRecord` |
| `LogGuard::path`, `CacheLayout::root` | GETTER-001 | Review — trivial field getters |
| `TraitPrereqs::*` | — | Exclude (business logic, not field access) |
| `testing/fixtures::MiniPipeline::*` | GETTER-001? | Review — may be trivial field getters |

---

## Implementation phases

### Phase 0 — Planning (this document)

- [x] Policy aligned with user guidance
- [x] Rule IDs drafted
- [ ] Review and approve

### Phase 1 — First conversion (proof of loop)

- [x] Add `derive_builder`, `derive_getters`, `derive_setters`, `derive_new` deps
- [x] Convert `FunctionRecord` to `derive_builder`
- [x] Update `scan.rs` call sites; run `just test`

### Phase 2 — Scanner + checklist

- [x] `src/quality/derives/` with AST body heuristics
- [x] `write_derives_checklist`, CSV, summary
- [x] Fixture tests in `tests/fixtures/quality/derives/`

### Phase 3 — CLI + baseline

- [x] `elicit_doc quality derives`
- [x] Commit `verif/quality/derives.*` baseline for `elicit_doc`

### Phase 4 — elicitation workspace

- [ ] Scan member crates; convert checklist items in priority order

---

## Dependencies (to add)

```toml
derive_builder = "0.20"
derive-getters = "0.5"
derive_setters = "0.1"
derive-new = "0.7"
```

(Version pins follow project semver policy at implementation time.)

---

## Relationship to tracing scanner

See also [Synergy with tracing](#synergy-with-tracing) below.

Tracing Layer B (logging quality inside instrumented functions) remains
independent.

---

## Synergy with tracing

Leaning on derive crates has a **synergistic effect** on the tracing loop:

| Manual pattern | Hand-written fns to instrument | After derive |
| --- | --- | --- |
| Fluent builder (`field`, `build`, …) | Many per type | Proc-macro output — third-party surface |
| Trivial getters / setters | One per field | Generated by `derive_getters` / `derive_setters` |
| Simple `new()` | One constructor | `derive_new::new` |
| Public fields + struct literals | Call sites + accessors | Encapsulation via derives |

**Policy intent:** instrument **our** logic. Proc-macro-generated methods are
not project-authored; they should not inflate the tracing gap count or consume
review time.

**Practical effect today:** converting `FunctionRecord` to `derive_builder`
removed ~10 manual builder methods from the tracing inventory immediately.

**Future (optional):** exclude proc-macro-generated `*Builder::*`, getter, and
setter methods from the tracing scanner (requires expansion-aware detection or
allowlists — not required to start deriving benefits).

Each derive checklist conversion **shrinks** the set of functions that need
`#[instrument]`; the two quality loops reinforce each other even when checklists
are only partially closed.
