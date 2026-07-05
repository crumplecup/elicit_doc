# elicit_doc

Coverage and drift analysis for the [elicitation](https://github.com/crumplecup/elicitation)
workspace.

---

## Background

The elicitation framework makes Rust types **agent-native** and **formally verifiable**.
The full capability is bundled in one trait: `ElicitComplete`.

A type that implements `ElicitComplete` can be:

- elicited interactively at runtime (structured prompt trees driven by JSON Schema)
- exposed as an MCP tool so AI agents can construct valid values directly
- used as a field in a Verified State Machine (VSM), enabling `#[derive(Kani)]`,
  `#[derive(Creusot)]`, and `#[derive(Verus)]` on the containing type

`ElicitComplete` is a supertrait of five traits:

| Trait | What it provides |
|---|---|
| `Elicitation` | Async interactive prompting |
| `ElicitIntrospect` | Runtime introspection and metadata |
| `ElicitSpec` | JSON Schema generation (`schemars::JsonSchema`) |
| `ElicitPromptTree` | Structured prompt tree construction |
| `ToCodeLiteral` | Round-trip to valid Rust source code |

Implementing all five requires that the type also implement `serde::Serialize`,
`serde::Deserialize`, and `schemars::JsonSchema`. For types we own, all of this can be
derived. For **foreign types** — types from third-party crates — the orphan rule prevents
us from adding those impls directly.

### Trenchcoats

A *trenchcoat* is an elicitation-owned wrapper type that provides the external traits
(`Serialize + Deserialize + JsonSchema`) for a foreign type, making the foreign type
transitively reachable from a fully verified VSM. The wrapper is detected structurally:
any `impl From<ForeignType> for ElicitationWrapper` where the wrapper is in the
`elicitation` namespace qualifies. This covers both `select_trenchcoat!`-generated
newtypes and hand-written wrappers.

### Shadow Crates

For large upstream crates (`bevy`, `egui`, `tokio`, etc.), elicitation maintains a
*shadow crate* — a parallel crate with one `ElicitComplete` wrapper per upstream public
type. Shadow coverage tracks how much of the upstream API surface is reachable from the
elicitation framework.

---

## What `elicit_doc` produces

Running `elicit_doc run` builds rustdoc JSON for every tracked crate and writes CSV
reports to `verif/coverage/`. All reports are committed to the repository as a
durable audit trail.

### Per-crate impl coverage (`<crate>.csv`, `internal.csv`)

One row per public type in the crate, recording:

| Column | Meaning |
|---|---|
| `type_path` | Canonical type path |
| `type_kind` | `Struct`, `Enum`, `TypeAlias`, … |
| `is_generic` | Whether the type has type parameters |
| `elicit_impl` | `Present` / `Missing` |
| `proof_test` | Whether a Kani proof harness exists |
| `has_serialize` / `has_deserialize` / `has_json_schema` | External trait status |
| `has_elicitation` … `has_to_code_literal` | Our 5 traits individually |
| `can_be_direct` | True if all external traits are present (no trenchcoat needed) |
| `external_blockers` | Which external traits are missing and why |

`internal.csv` covers elicitation's own types. Per-crate files (e.g. `chrono.csv`,
`url.csv`) cover third-party deps tracked as elicitation features.

### Impl gaps (`gaps-impl.csv`)

Consolidated, prioritised list of types without `ElicitComplete`. Each row includes a
short recommended action. Sorted highest-priority first:

| `gap_kind` | Meaning | Action |
|---|---|---|
| `MissingOurTraits` | One or more elicitation-owned support traits are missing | Add the missing support trait impls |
| `ReadyForElicitComplete` | All prerequisites are present, but `impl ElicitComplete` is still missing | Add the impl |
| `FeatureGatedExternal` | External serde/schemars traits may unlock behind more dep features | Enable features and re-check |

The CSV now separates the important axes explicitly:

- `our_traits_complete` tells you whether the type already has the five elicitation-owned traits
- `can_be_direct` tells you whether direct `ElicitComplete` is legal
- `blocked_by_orphan_rule` identifies types that are fully "everything but" and therefore should not be treated as direct `ElicitComplete` gaps

Fully-covered orphan-blocked types are intentionally omitted from `gaps-impl.csv`. They are covered enough for elicitation-core work, but still need a trenchcoat or shadow when formal verification requires a fully `ElicitComplete` type.

### Shadow coverage (`shadow-<crate>.csv`, `gaps-shadow.csv`)

Per-upstream-item status for each shadow crate:

| `status` | Meaning |
|---|---|
| `Covered` | Upstream public item has a matching shadow item |
| `Missing` | Upstream public item is not yet represented in the shadow crate |
| `Drifted` | Probable rename — similar name found in the shadow crate |
| `Extra` | Shadow crate has an item with no upstream match |

`gaps-shadow.csv` consolidates across all shadow pairs. `Extra` rows are further
classified as `InfrastructureExtra` (our own `*Params`, `*Plugin`, `*Ctx` types — expected)
or `PossiblyStale` (unexpected — may need removal or renaming). Matched type rows can
also produce `ShadowVerificationGap` when the shadow exists but is still not
`ElicitComplete`-ready.

### Trenchcoat inventory (`trenchcoats.csv`)

Structural inventory of all `impl From<ForeignType> for ElicitationWrapper` pairs.
Sorted: incomplete wrappers first.

| Column | Meaning |
|---|---|
| `foreign_crate` | Source crate of the wrapped type |
| `foreign_type` | Wrapped type (e.g. `url::SyntaxViolation`) |
| `wrapper_path` | Our wrapper (e.g. `elicitation::SyntaxViolationSelect`) |
| `wrapper_elicit_complete` | Whether the wrapper has `impl ElicitComplete` |
| `wrapper_missing_our_traits` | Which of our 5 traits the wrapper still lacks |
| `foreign_missing_our_traits` | Which of our 5 traits the foreign type still lacks |

This report is the primary tool for gap analysis on trenchcoats: an `ElicitComplete`
entry under a foreign type means that type is fully accessible from any VSM that uses it.

### Executive summary (`summary.md`)

High-level table summarising impl and shadow coverage across all tracked crates.
The impl summary distinguishes:

- support-trait completeness
- true direct `ElicitComplete` gaps
- orphan-blocked "everything but" coverage

The shadow summary uses the full public API surface as its denominator and also
surfaces matched shadow types that still fail verification readiness.

### Quality reports (`verif/quality/`)

Static analysis of project source (no rustdoc). The first quality pass inventories
every function and method under crate `src/` trees and reports missing
`#[instrument]` attributes.

| File | Meaning |
| --- | --- |
| `tracing-instrument.csv` | Full inventory with an `instrumented` column |
| `tracing-instrument.checklist.md` | Gap-only review queue grouped by module |
| `summary.md` | Per-crate totals and workspace coverage percentage |

Bulk scan JSON is cached under `verif/cache/quality/` (gitignored). Regenerate
with:

```sh
elicit_doc quality tracing
just quality-tracing              # elicit_doc + elicitation workspace when present
just quality-derives              # manual builders/getters/setters/new() scan
just quality-panics               # panic/unreachable/expect/compile_error inventory
just quality-antipatterns         # antipattern probes (Box<dyn Error>, …)
just quality-error-sites          # error-site intermediate inventory
elicit_doc quality tracing --crate-name elicit_doc
elicit_doc quality derives --crate-name elicit_doc
elicit_doc quality panics --crate-name elicit_doc
elicit_doc quality antipatterns --crate-name elicit_doc
elicit_doc quality error-sites --crate-name elicit_doc
```

---

## Usage

The tool runs as a **segmented pipeline**. Each stage writes inspectable JSON
artifacts under `verif/cache/`; final CSV reports still land in `verif/coverage/`.

```sh
# Full run — all stages, same output as before
elicit_doc run

# Run individual stages (inspect intermediate artifacts between steps)
elicit_doc build
elicit_doc inventory
elicit_doc extract
elicit_doc assess
elicit_doc report
elicit_doc summarize

# Impl reports only
elicit_doc run --only impls

# Shadow reports only
elicit_doc run --only shadows

# Single third-party crate
elicit_doc run --crate-name url

# Rebuild cached artifacts even when present
elicit_doc build --force

# Point at a different elicitation workspace
elicit_doc --workspace /path/to/elicitation run
```

### Terminal progress vs log file

Progress and status go to the terminal via **indicatif** (stage banners, `build 3/35: chrono`,
cache hits, spinners while `cargo rustdoc` runs). Structured diagnostics go to a log file
only — nothing from `tracing` is written to stderr, so spinners stay readable.

Default log path: `verif/cache/elicit_doc.log` (override with `--log-file`). The file
rotates at 10 MiB; five previous files are kept. Filter with `RUST_LOG` (defaults to
`info` when unset; use `RUST_LOG=debug` for troubleshooting). On failure the CLI prints
a miette diagnostic plus the log path hint.

### Pipeline cache and snapshots

```text
verif/cache/                   # local-only (gitignored)
├── manifest.json
├── builds/*.build.json
├── rustdocs/*.json            # fingerprinted rustdoc JSON (~ hundreds of MB)
├── inventories/*.inventory.json
├── digests/*.json             # machine-readable stats for local refresh
├── extracts/
└── assessed/

verif/snapshots/               # check in after `just run`
├── fingerprints.json          # compact doc fingerprints + skipped shadow pairs
├── index.md                   # links to digest markdown
└── digests/
    ├── member-elicitation.inventory.md
    ├── shadow-reqwest.compare.md
    └── impl-dep-url.trenchcoat.md
```

Human-readable digests summarize intermediate stages:

- **Inventory digest** — item counts by kind, function breakdown, type shape
- **Shadow mirror compare** — upstream vs `elicit_*` surface (same-name paradigm)
- **Trenchcoat overlay** — distinct-name wrappers for orphan-blocked foreign types

`just run` writes bulk artifacts under `verif/cache/` (local dev cache) and lightweight
snapshots under `verif/snapshots/` for review and version control. Commit
`verif/snapshots/` and `verif/coverage/` after a run; keep `verif/cache/` local.
A fresh run reuses the local cache when doc fingerprints still match the elicitation
workspace lockfile, crate versions/features, and rustdoc SHA-256. Use `--force` to
rebuild anyway.

### Configuration

| Flag | Env var | Default |
|---|---|---|
| `--workspace` | `ELICITATION_WORKSPACE` | `../elicitation` relative to this repo |
| `--output-dir` | — | `verif/coverage/` inside this repo |
| `--cache-dir` | — | `verif/cache/` inside this repo (local-only) |
| `--log-file` | — | `{cache_dir}/elicit_doc.log` |

---

## Interpreting the data for next steps

1. **Start with `gaps-impl.csv`, sorted by `gap_kind`.**
   `MissingOurTraits` rows are the first correctness problem: they indicate public
   target types that elicitation-core still does not fully model with its own traits.

2. **`ReadyForElicitComplete` rows** are the next easiest wins. The type already
   satisfies all prerequisites, so you only need to add `impl ElicitComplete for Type {}`.

3. **Treat fully-covered orphan-blocked types as coverage, not false-positive gaps.**
   If a type has all five of our traits but still lacks external serde/schemars support,
   it will show up in the summary as externally blocked rather than as an impl gap.

4. **Check `trenchcoats.csv` for incomplete wrappers.**
   A wrapper that exists but has `wrapper_elicit_complete = false` is a trenchcoat that
   didn't go all the way. The `wrapper_missing_our_traits` column shows exactly what
   remains.

5. **`FeatureGatedExternal` rows** may resolve automatically once the dep's serde/schemars
   feature flags are enabled in Cargo.toml. The per-target `impl_dep_features` in
   `pipeline/config.rs` (`TRACKED_TARGETS`) control what `elicit_doc` tries when building
   impl coverage from `elicitation`. Dep rustdoc runs through lockfile-seeded probe crates
   so transitive versions (e.g. `tracing` for `tower`) match the reference workspace.

6. **`gaps-shadow.csv` `Missing` rows** represent upstream public API surface that is
   not yet shadowed. `ShadowVerificationGap` rows are the follow-on queue for matched
   shadow types that still cannot participate in formal verification.

---

## Architecture

```
elicit_doc
├── pipeline/        — segmented stages + cache artifact I/O
│   ├── stages.rs    — build → inventory → extract → assess → report
│   ├── layout.rs    — cache path conventions
│   └── manifest.rs  — run manifest tying stages together
├── collect.rs       — rustdoc JSON parsing, dep builds, trait prereq extraction
├── impl_coverage.rs — per-type coverage entries and reports
├── gaps.rs          — ImplGapEntry / ShadowGapEntry classification
├── shadow.rs        — shadow crate drift analysis
├── trenchcoat.rs    — trenchcoat inventory and missing-trait analysis
├── report.rs        — CSV writers
├── summary.rs       — summary.md writer
├── inventory.rs     — type inventory primitives
└── cli.rs           — CLI parsing and stage dispatch
```

Reports are generated in two passes (each pass is six pipeline stages):

1. **Impl pass** — builds `elicitation` with all features, then builds each upstream
   target from `TRACKED_TARGETS` with `elicitation_impl: true` via `elicitation` (impl-dep)
   to extract trait presence. Targets with `elicitation_impl: false` are shadow-only for core
   metrics until wired in elicitation.
   Produces per-crate CSVs, `gaps-impl.csv`, and `trenchcoats.csv`.

2. **Shadow pass** — for the same `TRACKED_TARGETS` entries, builds each upstream crate
   via its shadow member (shadow-dep) and diffs the public surfaces against the shadow
   crate. Produces per-pair shadow CSVs and `gaps-shadow.csv`.
