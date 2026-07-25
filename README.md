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

Run `elicit_doc` **from the target workspace** (or pass `--project`). All artifacts
land in a local store:

```text
~/.elicit_doc/{project}/
  coverage/     # rustdoc pipeline CSVs and checklists
  quality/      # syn-based style and error-handling reports
  cache/        # rustdoc JSON, scan JSON, build metadata
  snapshots/    # lightweight digests for drift review
  patches/      # coverage skip lists (optional; seeded from bundled `seeds/` on first run)
```

Nothing is committed to git — reports are cheap to regenerate. Agents can pipe output:

```sh
cd ~/repos/amenable
elicit_doc quality all
elicit_doc reports
elicit_doc view quality/summary.md | rg PANIC
elicit_doc ls cache/          # full store inventory including JSON intermediates
elicit_doc clean              # wipe this project's store
elicit_doc clean --all        # wipe ~/.elicit_doc entirely
```

Override the store location with `ELICIT_DOC_HOME` or `--store-home`.

Hand-curated **patch sets** (coverage skip lists and quality scanner exceptions) ship
under `seeds/{project}/` in this repo. On first run, missing patch files are copied into
your project store and never overwritten — customize them in `~/.elicit_doc/{project}/`.
After `just install`, seeds also live at `~/.elicit_doc/_seeds/`.

| Tree | Source | Purpose |
| --- | --- | --- |
| `coverage/` | rustdoc JSON + pipeline stages | Elicitation trait readiness, shadow drift, trenchcoats |
| `quality/` | syn scans of crate `src/` trees | Coding standards, error-chain hygiene, observability gaps |

Regenerate coverage with `elicit_doc run`; regenerate quality with `just quality-*`
(from the target repo, or from this repo when developing the tool).

---

## Coverage reports (`coverage/`)

Running `elicit_doc run` builds rustdoc JSON for every tracked crate and writes CSV
reports under `{store}/coverage/`. Coverage answers: *which types can participate in
elicitation and formal verification, and where are the gaps?*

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

---

## Code quality reports (`quality/`)

Static analysis of project source (no rustdoc). Quality scans walk every workspace
member's `src/**/*.rs` tree (excluding `#[cfg(test)]` modules) and emit CSV inventories
plus gap-only checklists under `{store}/quality/`.

Syn scan JSON is cached under `{store}/cache/quality/`. Regenerate with:

```sh
# From the target workspace root (or elicit_doc repo when developing the tool)
just quality-tracing              # #[instrument] gaps
just quality-tracing-apply        # patch sources from tracing-instrument.checklist.md
just quality-derives              # manual builders / getters / setters / new()
just quality-panics               # panic! / unreachable! / expect / compile_error!
just quality-antipatterns         # Box<dyn Error>, underscore args, etc.
just quality-modularity           # large files and functions ranked by line count
just quality-all                  # every scanner + unified quality-report.md
just quality-error-sites          # full error-site pipeline (all phases below)

# Different workspace
elicit_doc --project /path/to/amenable quality all

# Single crate
elicit_doc quality tracing --crate-name elicit_time
elicit_doc quality all            # full workspace rollup → quality-report.md
```

Global flags such as `--project`, `--store-home`, and `--cache-dir` may appear before
or after the subcommand. A scoped `--crate-name` run only scans that crate.

### Scan overview

| Scan | Key outputs | What it finds |
| --- | --- | --- |
| Tracing | `tracing-instrument.csv`, `.checklist.md`, `tracing-summary.md` | Public fns/methods missing `#[instrument]` |
| Derives | `derives.csv`, `.checklist.md`, `derives-summary.md` | Manual patterns that should use derives |
| Panics | `panics.csv`, `.checklist.md`, `panics-summary.md` | Non-`Result` failure sites in `src/` and `tests/`; documented exceptions in `{store}/quality/patches/panics/` |
| Antipatterns | `antipatterns.csv`, `.checklist.md`, `antipatterns-summary.md` | Erased error carriers; `&'static` struct fields; underscore-prefixed fn params |
| Modularity | `modularity.csv`, `.checklist.md`, `modularity-summary.md` | Large `src/` files and functions ranked by line count |
| Error sites | `error-sites*.csv/md`, `foreign-error-*.csv/md`, `internal-error-*.csv/md` | Control-flow sites + foreign typing + chain hygiene |

Workspace rollups live in per-scan `*-summary.md` files and **`summary.md`**
(bird's-eye totals from `just quality-all`), with resolution priority in
**`quality-report.md`**.

### Tracing (instrumentation gaps)

Every function and method under `src/` is inventoried with an `instrumented` column.
The checklist groups gaps by module for incremental cleanup.

To bulk-apply `#[instrument]` (with `skip(...)` for large or sensitive parameters), run
`just quality-tracing-apply` or `elicit_doc quality tracing --apply` after generating the
checklist. Use `--dry-run` to preview edits without writing files.

### Derives (`DERIVE-*`)

Flags struct construction patterns that should use project-standard derives instead of
hand-written boilerplate:

| Rule ID | Trigger |
| --- | --- |
| `DERIVE-BUILDER-001` | Manual fluent setters + `build()` without `#[derive(Builder)]` |
| `DERIVE-GETTER-001` | Manual getter methods on structs without `derive_getters` |
| `DERIVE-SETTER-001` | Manual `with_*` setters without `derive_setters` |
| `DERIVE-NEW-001` | Manual `new()` without `derive_new` |
| `DERIVE-PUB-FIELD-001` | Non-private struct fields (use getters/setters/builders instead of literals) |

### Panics (`PANIC-SOURCE-*`)

| Rule ID | Trigger |
| --- | --- |
| `PANIC-SOURCE-PANIC` | `panic!(…)` |
| `PANIC-SOURCE-UNREACHABLE` | `unreachable!(…)` |
| `PANIC-SOURCE-EXPECT` | `.expect(…)` |
| `PANIC-SOURCE-UNWRAP` | `.unwrap(…)` |
| `PANIC-SOURCE-COMPILE-ERROR` | `compile_error!(…)` |

Panics are tracked separately from the error-site inventory (which covers `Result`
control flow only).

Documented exceptions (scanner regression fixtures, etc.) live in
`{store}/quality/patches/panics/{crate}.json` — same role as coverage patch sets under
`{store}/patches/`. Each entry suppresses matching findings from the open checklist while
still listing them under **Documented exceptions** in `panics.checklist.md`:

```json
[
  {
    "file": "tests/fixtures/quality/panics/panic_sources.rs",
    "reason": "Scanner regression fixture …"
  },
  {
    "file": "src/example.rs",
    "line": 42,
    "kind": "unwrap",
    "reason": "Single-line exception with optional line/kind filters"
  }
]
```

Optional `line` and `kind` narrow the match; omit them to patch a whole file.

### Antipatterns (`ANTIPATTERN-*`)

| Rule ID | Trigger |
| --- | --- |
| `ANTIPATTERN-BOX-DYN-ERROR-001` | `Box<dyn Error>` or `Box<dyn std::error::Error>` as an error carrier |
| `ANTIPATTERN-STRUCT-STATIC-REF-001` | Struct field, enum variant tuple payload, or enum variant struct payload typed as `&'static T` (prefer owning `String`, `Arc`, etc.) |
| `ANTIPATTERN-UNUSED-UNDERSCORE-ARG-001` | Function parameter bound as `_` or `_name` (common in stub trait impls) |

Document accepted sites in `{store}/quality/patches/antipatterns/{crate}.json`:

```json
[
  {
    "file": "src/agent/handler.rs",
    "line": 42,
    "context": "Bot::handle",
    "rule_id": "unused_underscore_arg",
    "reason": "Upstream trait requires the parameter; value forwarded in a later PR"
  }
]
```

Optional `line`, `rule_id`, and `context` narrow the match; omit them to patch a whole file.

### Modularity (`MODULARITY-*`)

Ranks `src/**/*.rs` files and functions by line count. The CSV inventory includes
everything above the inventory floor; the checklist only lists items above the
“small fry” cutoffs.

| Default | Value | Meaning |
| --- | ---: | --- |
| File inventory floor | 500 lines | Appears in `modularity.csv` |
| Function inventory floor | 150 lines | Appears in `modularity.csv` |
| File checklist cutoff | 1000 lines | Action item in `.checklist.md` |
| Function checklist cutoff | 300 lines | Action item in `.checklist.md` |

Override thresholds:

```sh
just quality-modularity -- --file-checklist-min-lines 800 --function-checklist-min-lines 200
```

### Error sites — multi-phase pipeline

`just quality-error-sites` runs six linked phases. Each phase adds columns or
companion reports; later phases read earlier ones.

```text
Phase 1  site inventory     →  error-sites.csv
Phase 2  origin partition   →  error-sites-partitioned.csv, foreign-errors.checklist.md
Phase 2b foreign typing     →  foreign-error-types.csv
Phase 3  chain preservation →  error-chain-preserved.csv
Phase 3  attenuation join   →  foreign-error-attenuation.csv
Phase 4  internal type graph → internal-error-type-graph.csv
Phase 4  compliance scan    →  internal-error-compliance.csv
```

#### Phase 1 — site inventory (`ERROR-SITE-*`)

Each row is one control-flow site, not one error type:

| Rule ID | Pattern |
| --- | --- |
| `ERROR-SITE-QUESTION-MARK` | `expr?` |
| `ERROR-SITE-MAP-ERR` | `expr.map_err(…)` |
| `ERROR-SITE-RETURN-ERR` | `return Err(…)` |
| `ERROR-SITE-IF-LET-ERR` | `if let Err(…) = expr` |
| `ERROR-SITE-MATCH-ERR` | `match expr { Err(…) => … }` |
| `ERROR-SITE-OK-OR` | `option.ok_or(…)` / `ok_or_else(…)` |

Columns include `source_snippet` (the `Result`-bearing expression) and `site_snippet`
(the full site).

#### Phase 2 — origin partition (`ERROR-ORIGIN-*`)

Adds `origin_class` to every Phase 1 row:

| Class | Rule ID | Heuristic signals |
| --- | --- | --- |
| Internal | `ERROR-ORIGIN-INTERNAL` | `ElicitDocError` / domain constructors (`::invariant(`, `::artifact_missing(`, …); `crate::` or same-crate paths; bare local fn calls; all `ok_or` / `ok_or_else` sites; `?` after `.map_err` |
| Other | `ERROR-ORIGIN-OTHER` | `std::` / `core::` / `alloc::` paths; third-party crate path roots; `write!(…)` / `writeln!(…)` |
| Edge | `ERROR-ORIGIN-EDGE` | Opaque syn snippets (`…`); unresolved `return Err` payloads; method calls with unknown receiver type |

The **foreign pool** (other + edge) feeds Phase 2b. `foreign-errors.checklist.md`
lists foreign-pool rows for manual review.

#### Phase 2b — foreign error typing (`FOREIGN-ERROR-TYPE-*`)

Pattern-matches `source_snippet` on **other**-class rows (plus edge rows where the
callee resolves):

| Rule ID | Inferred type | Confidence | Trigger |
| --- | --- | --- | --- |
| `FOREIGN-ERROR-TYPE-STD-FMT-001` | `std::fmt::Error` | high | `write!(…)` / `writeln!(…)` |
| `FOREIGN-ERROR-TYPE-STD-IO-STATUS-001` | `std::io::Error` | high | `.status(…)` |
| `FOREIGN-ERROR-TYPE-STD-IO-FS-001` | `std::io::Error` | high | `std::fs::…` |
| `FOREIGN-ERROR-TYPE-STD-IO-UNQUAL-FS-001` | `std::io::Error` | high | `fs::…` (imported) |
| `FOREIGN-ERROR-TYPE-STD-IO-STDIO-001` | `std::io::Error` | high | `std::io::…` |
| `FOREIGN-ERROR-TYPE-STD-IO-ENSURE-DIRS-001` | `std::io::Error` | medium | `ensure_dirs(…)` |
| `FOREIGN-ERROR-TYPE-SERDE-JSON-001` | `serde_json::Error` | high | `serde_json::from_*` / `to_*` |
| `FOREIGN-ERROR-TYPE-CARGO-METADATA-001` | `cargo_metadata::Error` | high | `cargo_metadata::…` |
| `FOREIGN-ERROR-TYPE-CSV-WRITER-001` | `csv::Error` | high | `csv::Writer` / `csv::Reader` / `csv::…` |
| `FOREIGN-ERROR-TYPE-CSV-METHOD-001` | `csv::Error` | medium | `.write_record(…)` / `.flush(…)` / `.read_byte_record(…)` |
| `FOREIGN-ERROR-TYPE-SYN-PARSE-001` | `syn::Error` | high | `syn::parse_file` / `parse2` / `parse_str` |

Confidence labels: `FOREIGN-TYPE-CONFIDENCE-HIGH`, `FOREIGN-TYPE-CONFIDENCE-MEDIUM`.
Untyped rows remain in the foreign pool for manual classification.

`foreign-error-types.csv` also marks `chain_break` on `.map_err` sites (any map_err at
a typed foreign boundary — the attenuator distinguishes preserving vs stringifying
closures).

#### Phase 3 — chain preservation (`ERROR-CHAIN-*`)

Positive probes in `error-chain-preserved.csv` detect infrastructure and propagation
patterns that keep foreign `source` fields intact:

| Rule ID | What it detects |
| --- | --- |
| `ERROR-CHAIN-WRAPPER-SOURCE-001` | `*Source { source: ForeignError }` wrapper struct field |
| `ERROR-CHAIN-KIND-WRAPPER-PAYLOAD-001` | Umbrella enum variant wrapping a `*Source` type |
| `ERROR-CHAIN-FROM-BRIDGE-001` | `impl From<ForeignError> for *Source` |
| `ERROR-CHAIN-PRESERVED-QUESTION-MARK-001` | Direct `?` on a foreign call when `From` chain is wired |
| `ERROR-CHAIN-PRESERVED-MAP-ERR-001` | `.map_err(*Source::from)?` (or equivalent preserving closure) |

#### Phase 3 — attenuation (`ERROR-HANDLING-*`, `ERROR-RESOLUTION-*`)

Joins typed foreign sites with chain-preservation probes. Each row gets a handling
class and baked-in resolution:

| Handling class | Rule ID | Meaning |
| --- | --- | --- |
| Chain preserved | `ERROR-HANDLING-CHAIN-PRESERVED` | Site matches a preservation probe — keep as exemplar |
| Chain break | `ERROR-HANDLING-CHAIN-BREAK` | Stringifying `.map_err` at a typed foreign boundary |
| Pending infra | `ERROR-HANDLING-PENDING-INFRA` | Foreign `?` site awaiting wrapper / `From` wiring |
| Neutral | `ERROR-HANDLING-NEUTRAL` | Typed exposure without clear migrate/exemplar class (e.g. `.ok()?`) |

| Resolution | Rule ID | Typical action |
| --- | --- | --- |
| Maintain exemplar | `ERROR-RESOLUTION-MAINTAIN-EXEMPLAR` | No change — reference pattern |
| Replace stringify | `ERROR-RESOLUTION-REPLACE-STRINGIFY-MAP-ERR` | Add `*Source` + `From`, replace `.map_err(\|e\| e.to_string())` |
| Add infra then `?` | `ERROR-RESOLUTION-ADD-INFRA-THEN-QUESTION-MARK` | Wire wrapper/`ErrorKind`/`From`, use plain `?` |
| Manual review | `ERROR-RESOLUTION-MANUAL-REVIEW` | Edge inference or non-boundary site |

`foreign-error-attenuation-summary.md` reports preservation rate
(preserved / (preserved + chain breaks)) and migration backlog per foreign type.
Start remediation from `foreign-error-attenuation.checklist.md` (chain breaks first).

Wrapper labels inferred for resolutions: `Io`, `Fmt`, `Serde`, `Csv`, `Syn`,
`CargoMetadata`, etc. (see `src/error/sources.rs` in `elicit_doc`).

#### Phase 4 — internal error type graph (`ERROR-CHAIN-INTERNAL-*`)

Scans `src/error/**` to build the crate's typed error graph:

| Node class | Rule ID | Meaning |
| --- | --- | --- |
| Internal leaf | `ERROR-CHAIN-INTERNAL-LEAF-001` | Leaf `*Source { source: ForeignError }` struct |
| Internal link | `ERROR-CHAIN-INTERNAL-LINK-001` | `ErrorKind` variant → wrapper payload |
| Nested link | `ERROR-CHAIN-INTERNAL-NESTED-001` | Nested wrapper within another wrapper |
| Foreign bridge | (node class `ERROR-CHAIN-FOREIGN-BRIDGE`) | `impl From<ForeignError> for *Source` |
| Umbrella | (node class `ERROR-CHAIN-INTERNAL-UMBRELLA`) | Top-level `ElicitDocError` / `ErrorKind` wrapper |

Output: `internal-error-type-graph.csv`, `internal-error-chain.checklist.md`,
`internal-error-chain-summary.md`.

#### Phase 4 — compliance (`ERROR-CHAIN-COMPLIANCE-*`)

Scans all `src/**` for anti-patterns that break typed errors after infrastructure
exists:

| Rule ID | Trigger |
| --- | --- |
| `ERROR-CHAIN-COMPLIANCE-STRINGIFY-001` | `.map_err` closure (or `Err` payload) calling `.to_string()` on a foreign-bound error |
| `ERROR-CHAIN-COMPLIANCE-DISCARD-TYPED-001` | Constructing a typed error variant but dropping the foreign `source` field |

Output: `internal-error-compliance.csv` (violations only in checklist).

### Relating coverage and quality

| Question | Start here |
| --- | --- |
| Which types lack `ElicitComplete`? | `{store}/coverage/gaps-impl.csv` |
| Which upstream API is unshadowed? | `{store}/coverage/gaps-shadow.csv` |
| Which wrappers are incomplete? | `{store}/coverage/trenchcoats.csv` |
| Which fns lack tracing? | `{store}/quality/tracing-instrument.checklist.md` |
| Which foreign errors are stringified? | `{store}/quality/foreign-error-attenuation.checklist.md` |
| Is error infra complete for a crate? | `{store}/quality/internal-error-type-graph.csv` |

Coverage is rustdoc-driven and measures *elicitation reachability*. Quality is
source-driven and measures *implementation hygiene*. A type can show full trait coverage
while its crate still has chain-break `map_err` sites — both reports are needed before
merge.

Planning docs with implementation notes: `docs/planning/error-sites-inventory.md`,
`docs/planning/error-chain-preservation-probe.md`, `docs/planning/foreign-error-attenuation.md`.

---

## Usage

The tool runs as a **segmented pipeline**. Each stage writes inspectable JSON
artifacts under `{store}/cache/`; final CSV reports still land in `{store}/coverage/`.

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

Default log path: `{store}/cache/elicit_doc.log` (override with `--log-file`). The file
rotates at 10 MiB; five previous files are kept. Filter with `RUST_LOG` (defaults to
`info` when unset; use `RUST_LOG=debug` for troubleshooting). On failure the CLI prints
a miette diagnostic plus the log path hint.

### Pipeline cache and snapshots

```text
{store}/cache/                   # local-only (gitignored)
├── manifest.json
├── builds/*.build.json
├── rustdocs/*.json            # fingerprinted rustdoc JSON (~ hundreds of MB)
├── inventories/*.inventory.json
├── digests/*.json             # machine-readable stats for local refresh
├── extracts/
└── assessed/

{store}/snapshots/               # lightweight digests from `just run`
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

`just run` writes bulk artifacts under `{store}/cache/` and lightweight snapshots
under `{store}/snapshots/`. Nothing is committed to git — regenerate locally as needed.
A fresh run reuses the local cache when doc fingerprints still match the workspace
lockfile, crate versions/features, and rustdoc SHA-256. Use `--force` to rebuild anyway.

### Configuration

Run from the target workspace root, or pass `--project`. Optional overrides in
`.env` (copy from `.env.example`):

| Flag | Env var | Default |
|---|---|---|
| `--project` | `ELICIT_DOC_PROJECT` | Cargo workspace root containing cwd |
| `--store-home` | `ELICIT_DOC_HOME` | `~/.elicit_doc` |
| `--slug` | `ELICIT_DOC_SLUG` | Directory basename of the project root |
| `--output-dir` | — | `{store}/coverage/` for pipeline commands |
| `--cache-dir` | — | `{store}/cache/` |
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

7. **For error-chain hygiene, start with `foreign-error-attenuation.checklist.md`.**
   Rows tagged `ERROR-HANDLING-CHAIN-BREAK` are stringifying `.map_err` sites;
   `foreign-error-attenuation-summary.md` shows preservation rate per foreign type.
   Cross-check wired infrastructure in `internal-error-type-graph.csv` and remaining
   violations in `internal-error-compliance.csv`.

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
├── quality/         — syn-based code quality scans (tracing, derives, error sites, …)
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
