# Tracing instrument scanner (Layer A)

Planning document for a **syn-based static analyzer** that inventories every
function and method in crate source trees and reports missing `#[instrument]`
attributes.

This is the first deliverable in a **quality reporting** branch, separate from
the existing **coverage** pipeline (`verif/coverage/`). Layer B (logging depth
inside instrumented functions) is out of scope here; see
[Future work](#future-work-layer-b).

The [derive patterns scanner](derive-patterns-scanner.md) runs in parallel:
converting manual builders/getters/setters to derives **reduces** the number of
user-written functions this scanner must track (proc-macro output is third-party
surface). Checklists for both loops are worked incrementally — not closed in one
pass.

---

## Problem

We want **full observability**: every bug-relevant call path should appear in
traces. That requires `#[instrument]` on **all** user-written functions and
methods — not only `pub` items.

Today there is no automated inventory of gaps. Manual review does not scale
across `elicit_doc` and the elicitation workspace.

---

## Why not rustdoc?

We evaluated rustdoc JSON (including `--document-private-items`) as a detection
source.

| Approach | Function inventory | Detect `#[instrument]` |
| --- | --- | --- |
| Rustdoc JSON (default) | Public only | **No** — no `instrument` in `attrs` |
| Rustdoc + private items | Broader; derived impls | **No** — see References |
| **syn source scan** | All `fn` in `src/**/*.rs` | **Yes** — attribute AST |

Proc-macro attributes are stripped from rustdoc output. **Source parsing is the
only viable tactic for Layer A.**

Rustdoc may still be useful later for canonical path cross-checks; it is not part
of Phase 1.

---

## Policy

### In scope (must have `#[instrument]`)

Every **`Item::Fn`** discovered under a crate's **`src/`** tree:

- Free functions (`fn foo`)
- Inherent impl methods (`impl T { fn bar }`)
- Trait impl methods (`impl Trait for T { fn baz }`)
- `async fn` and sync `fn`
- All visibilities: `pub`, `pub(crate)`, `pub(super)`, private

### Out of scope (excluded from checklist)

| Exclusion | Rationale |
| --- | --- |
| `tests/` directory | Project rule: tests live in `tests/`, not inline |
| `#[cfg(test)]` modules in `src/` | Test-only code |
| Closures | Not named call targets; different observability model |
| Binary `main` | **Default:** exclude `fn main` in bin entry file |
| Generated / external code | Derived trait methods not in our `src/` |

### Attribute matching

Treat a function as **instrumented** when it carries an attribute whose path is:

- `instrument`
- `tracing::instrument`

Phase 1 does **not** resolve `use tracing::instrument as trace_fn` aliases
(document as known limitation; add in Phase 2 if needed).

Attributes on the function item only — not inherited from an enclosing `impl`
block (Rust does not apply `#[instrument]` that way).

---

## Success criteria

1. **`elicit_doc quality tracing`** (or equivalent) writes artifacts under
   `verif/quality/` without running rustdoc.
2. Checklist lists **every** in-scope function missing `#[instrument]`, with
   `crate`, `qualified_name`, `visibility`, `file:line`, `kind`.
3. CSV mirrors checklist for sorting/filtering in spreadsheets or CI.
4. Summary gives per-crate and workspace totals: total functions, instrumented
   count, gap count, coverage percentage.
5. Regression tests in `tests/` lock scanner behavior on fixture snippets (no
   inline `#[cfg(test)]` in library source).
6. Dogfood: run on `elicit_doc` itself; baseline gap count documented in
   summary (expected large initial backlog).

---

## Non-goals (Phase 1)

- Layer B heuristics (`error!` on `Err` paths, `skip(...)`, span `fields(...)`)
- Rewriting `CLAUDE.md` tracing section (separate doc PR)
- Auto-fix / codemods
- Scanning dependency crates or `target/` generated sources
- Integration with coverage `ReportKind::Impls | Shadows` stages (separate
  command first; merge later if desired)

---

## Architecture

```text
src/quality/
├── mod.rs              # mod + pub use only
├── scan.rs             # walk src/, parse with syn, emit FunctionRecord list
├── inventory.rs        # FunctionRecord, InstrumentStatus, ScanReport types
├── assess.rs           # filter to gaps, aggregate per-crate stats
└── report.rs           # write checklist.md, CSV, summary section

tests/
├── quality_scan_test.rs
└── quality_fixtures/   # minimal .rs snippets (or include_str! in tests)
```

### Data model (draft)

```rust
/// One discovered function or method in source.
pub struct FunctionRecord {
    pub crate_name: String,
    pub qualified_name: String,   // e.g. "collect::inventory::extract_items"
    pub kind: FunctionKind,       // Free | InherentMethod | TraitImplMethod
    pub visibility: VisibilityLabel,
    pub file: PathBuf,
    pub line: u32,
    pub instrumented: bool,
    pub instrument_args: Option<String>, // raw attr tokens for future Layer B
}

pub struct ScanReport {
    pub crate_name: String,
    pub records: Vec<FunctionRecord>,
}

pub struct GapReport {
    pub gaps: Vec<FunctionRecord>,       // instrumented == false
    pub total: usize,
    pub instrumented: usize,
}
```

### Scan algorithm

1. Resolve crate roots via `cargo_metadata` (reuse
   `list_elicit_workspace_members` pattern or new `list_scan_targets`).
2. For each target crate, glob `src/**/*.rs`.
3. Parse file with `syn::parse_file`; walk items recursively:
   - `Item::Fn` → record
   - `Item::Mod` → recurse unless `#[cfg(test)]`
   - `Item::Impl` → walk impl items; track `Self` type + optional trait for naming
4. For each `Fn`, inspect `attrs` for instrument paths.
5. Build `qualified_name` from module path + impl context + ident.

**Module path tracking:** maintain a stack of module names while descending
(`mod collect { mod inventory { ... } }` → `collect::inventory`).

**Impl context:** `impl Foo` → methods named `Foo::method`; `impl Bar for Foo`
→ `Bar::method` or `<Foo as Bar>::method` (pick one format and stay consistent).

---

## Artifacts

Mirror the coverage pipeline split: **lightweight reports are committed**;
**bulk or intermediate artifacts stay in cache** (`verif/cache/`, gitignored).

### Checked in (`verif/quality/`)

Committed audit trail, parallel to `verif/coverage/` — PRs show gap deltas over
time.

| File | Purpose |
| --- | --- |
| `tracing-instrument.csv` | Full inventory with `instrumented` column |
| `tracing-instrument.checklist.md` | Human review queue — gaps only |
| `summary.md` | Per-crate table + workspace totals |

Regenerate with `elicit_doc quality tracing`; commit updated files after a run
(like `just run` → commit `verif/coverage/`).

### Cache only (`verif/cache/quality/` or similar)

Local-only, not checked in:

| Artifact | Purpose |
| --- | --- |
| Per-crate `ScanReport` JSON | Intermediate scan results for reruns |
| Source fingerprints / manifest | Skip rescan when `src/` unchanged |
| Raw parse diagnostics | Debug output from syn failures |

If a future artifact grows large (full AST dumps, cross-crate indexes), it
belongs here — not in `verif/quality/`.

### CSV columns (draft)

```text
crate,qualified_name,kind,visibility,file,line,instrumented
```

### Checklist format (mirror coverage checklists)

- Header with generation timestamp and gap count
- Sections per crate, then module
- Each line: `- [ ] \`path::to::fn\` — \`src/foo.rs:42\` (\`pub(crate)\`)`

---

## CLI integration

Add a **separate subcommand tree** so quality work does not entangle with
rustdoc stages:

```text
elicit_doc quality tracing
  [--crate-name CRATE] [--output-dir DIR] [--workspace PATH]
```

Defaults:

- `--output-dir` → `verif/quality/` inside elicit_doc repo
- `--workspace` → same resolution as coverage CLI (`ELICITATION_WORKSPACE`, etc.)
- When no `--crate-name`, scan **all workspace members** plus **`elicit_doc`**

Optional later: `elicit_doc quality tracing --fix` (out of scope).

---

## Implementation phases

Each phase ends with `just check`, `just test`, and a commit (when requested).

### Phase 0 — Planning (this document)

- [x] Confirm syn approach and policy (all `fn` in `src/`)
- [x] Record rustdoc negative result
- [x] Artifact policy: checklists/CSV/summary committed; bulk in `verif/cache/`
- [x] Exclude `fn main` by default
- [x] Review and approve plan

### Phase 1 — Core scanner + tests

**Goal:** library API that returns `ScanReport` for one crate root.

1. Add dependencies: `syn` (full), `walkdir` (or std `read_dir` only).
2. Create `src/quality/inventory.rs` with record types + builders.
3. Implement `src/quality/scan.rs`:
   - `scan_crate_sources(crate_root: &Path, crate_name: &str) -> ElicitDocResult<ScanReport>`
4. Add `tests/quality_scan_test.rs` with fixtures:
   - free fn without instrument → gap
   - `#[instrument]` and `#[tracing::instrument]` → covered
   - private fn, async fn, impl method, trait impl method
   - `#[cfg(test)] mod` excluded
   - `fn main` in binary root excluded by default
5. Export public types from `lib.rs` via `quality` module.

**Exit:** tests pass; manual call from test prints expected gap list for fixture
crate.

### Phase 2 — Assess + report writers

1. `assess_scan(report) -> GapReport`
2. `write_tracing_instrument_csv`, `write_tracing_instrument_checklist` in
   `quality/report.rs` (mirror `report/csv.rs` / `report/checklist.rs` style).
3. Multi-crate aggregation for `summary.md` section.
4. Extend tests: golden-file comparison on fixture output (temp dir).

**Exit:** test invokes scan + report writers; CSV/checklist content asserted.

### Phase 3 — CLI + dogfood

1. Add `quality` subcommand to `cli.rs`.
2. Wire workspace member discovery; always include `elicit_doc` when scanning
   full workspace.
3. Run on repo; commit initial `verif/quality/*` baseline (checklists, CSV,
   summary — same workflow as coverage reports).
4. README section: "Quality reports" under `verif/quality/`; cache layout under
   `verif/cache/quality/`.

**Exit:** `elicit_doc quality tracing` produces artifacts; README updated.

### Phase 4 — elicitation workspace rollout

1. Run against elicitation members; tune exclusions if macro-generated modules
   noise the report.
2. Add `just quality-tracing` recipe mirroring coverage recipes.
3. Optional CI job: fail if gap count increases vs committed baseline (defer
   until backlog shrinks).

**Exit:** full workspace inventory; summary shows per-member gap counts.

---

## Testing strategy

Follow project conventions:

- **No** `#[cfg(test)]` in `src/quality/*.rs`
- All tests in `tests/quality_scan_test.rs` (and `quality_report_test.rs` if split)
- Use `include_str!` for small fixture sources under `tests/fixtures/quality/`
- Test hooks via `elicit_doc::testing` only if other integration tests need them

Fixture cases to cover:

| Fixture | Expected |
| --- | --- |
| `simple_fn.rs` | one gap |
| `instrumented.rs` | zero gaps |
| `mixed_visibilities.rs` | gaps for all missing |
| `impl_methods.rs` | inherent + trait methods listed separately |
| `cfg_test_mod.rs` | fns inside `#[cfg(test)]` mod ignored |
| `main_fn.rs` | `fn main` excluded when in binary entry file |

---

## Dependencies

Add to workspace `Cargo.toml`:

```toml
syn = { version = "2", features = ["full", "visit"] }
walkdir = "2"   # optional; prefer if recursive walk stays simple
```

No `quote` / `proc-macro2` required unless we add codemods later.

---

## Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Macro-generated `fn` invisible to syn | Document limitation |
| `include!` / odd module layout | Phase 1: skip unless listed |
| Attribute aliases | Phase 2; document false gaps |
| Large workspace scan time | Cache by fingerprint (Phase 4+) |
| Duplicate names in checklist | `qualified_name` + file:line key |

---

## Future work (Layer B)

Separate planning doc when Layer A is stable:

- Heuristic rules: `TRACE-ERR-001` (`Result` return without error log on failure)
- `TRACE-SKIP-001`, `TRACE-FIELD-001`, etc.
- Reuse `FunctionRecord` + parse function body for macro calls
- Output: `tracing-quality.checklist.md`

---

## Decisions

| Question | Decision |
| --- | --- |
| Commit reports? | **Yes** — `verif/quality/` checked in like coverage |
| Intermediate / bulk? | **`verif/cache/`** — JSON, fingerprints, blobs |
| Exclude `main`? | **Yes** — `fn main` in binary entry file by default |
| Rollout order | Phase 3 `elicit_doc`, Phase 4 elicitation workspace |

## Remaining open questions

1. **Rename `CLAUDE.md` public-only tracing rule?** Follow-up doc fix, not a
   blocker for scanner.
2. **Exact cache subdirectory name** — `verif/cache/quality/` vs nested under
   existing manifest layout (decide in Phase 2).

---

## References

- Coverage checklist pattern: `src/report/checklist.rs`,
  `verif/coverage/*.checklist.md`
- Pipeline context (separate from quality for now):
  `src/pipeline/stages/context.rs`
- Rustdoc negative probe (local, 2026-07-05): `elicit_doc.json` with/without
  `--document-private-items` — zero `instrument` in `attrs`
