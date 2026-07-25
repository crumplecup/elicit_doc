# Framework trait coverage (std type lists)

Planning document for **crate-specific trait gap reports**: walk a target type
list, compare against registered impls, emit CSV + checklist + gaps — the
workflow used for amenable `Provenance`/`Witness` and homecoming `Code`.

## Pattern (three repos, one shape)

| Layer | Elicitation | Amenable | Homecoming |
| --- | --- | --- | --- |
| **Trait(s)** | `ElicitComplete` (+ 5 supertraits) | `RustStdType` → `Standard` → `Witness<V>` | `Code` (later `Scope`, `Extent`) |
| **Impl crate** | `elicitation` | `amenable_std` | `homecoming_core` |
| **Denominator** | Upstream crate rustdoc (`uuid`, `bevy`, …) | `std` / `core` / `alloc` rustdoc inventory | Same std inventory |
| **Numerator** | `impl ElicitComplete for T` in elicitation rustdoc | `inventory` registry + `RustStdType` / `ProofRecord` | `impl Code for T` in `homecoming_core` rustdoc |
| **Intentional skips** | `{store}/patches/{upstream}.json` | `{store}/patches/amenable.json` | `{store}/patches/homecoming.json` |
| **Actionable output** | `{upstream}.checklist.md`, `gaps-impl.csv` | *(not wired yet)* | *(not wired yet)* |
| **Registry CLI** | — | `amenable dump-registry` | *(planned: optional `inventory` submit)* |

**Agent workflow (target end state):**

```sh
cd ~/repos/homecoming
elicit_doc run
elicit_doc reports
elicit_doc view coverage/std.checklist.md   # open Code gaps
elicit_doc view coverage/gaps-impl.csv
```

## Current state in elicit_doc

| Capability | Elicitation | Amenable / Homecoming |
| --- | --- | --- |
| Hub detection | `elicitation` | `amenable` (homecoming next) |
| Quality scans | yes | yes |
| Patch seeds | per-upstream + chrono/time | `seeds/amenable/patches/amenable.json` |
| Coverage pipeline | full (`ElicitComplete`, shadows) | runs but empty — still ElicitComplete-oriented |
| `reports` command | yes | yes (quality only today) |

Amenable already has in-repo coverage via `proof_chain_test.rs` + `dump-registry`;
elicit_doc should **consume** that output rather than re-derive witness layers.

## Proposed `CoverageProfile`

Add to `WorkspacePipelineConfig`:

```rust
pub enum CoverageProfile {
    /// Upstream crates + shadow mirrors + ElicitComplete (today's pipeline).
    Elicitation,
    /// Std type inventory vs framework trait impls in a sibling impl crate.
    FrameworkStd {
        hub_crate: &'static str,
        impl_crate: &'static str,
        patch_set: &'static str,
        mode: FrameworkStdMode,
    },
}

pub enum FrameworkStdMode {
    Amenable {
        registry_bin: &'static str,  // "amenable dump-registry"
    },
    Homecoming {
        primary_trait: &'static str,  // "Code"
    },
}
```

Hub resolution order: `elicitation` → `amenable` → `homecoming`.

## Phase 1 — Homecoming `Code` (simplest)

**Goal:** one trait, one impl crate, std denominator — prove the profile before
amenable's three-layer registry.

1. **Build std inventory** — rustdoc on `std` (existing dep-probe path in
   `collect/dep.rs`); emit concrete/public types only.
2. **Scan impl crate** — rustdoc on `homecoming_core`; detect `impl Code for T`
   (including macro-generated monomorphizations visible in JSON).
3. **Gap report** — reuse checklist/CSV writers with columns:
   `type_path`, `has_code`, `status` (`Complete` / `Missing` / `Skipped`).
4. **Patches** — seed `seeds/homecoming/patches/homecoming.json` (std skips,
   largely shared with amenable).
5. **Hub wiring** — `resolve_hub_crate` includes `homecoming`; profile selects
   `impl_crate = homecoming_core`.

**Exit criteria:**

- `elicit_doc run` from `~/repos/homecoming` produces non-empty
  `coverage/std.checklist.md` listing missing `Code` impls.
- Patched types appear in checklist "Documented exceptions" section.
- Primitives + compositional generics already impl'd show as covered.

## Phase 2 — Amenable Provenance / Witness

**Goal:** multi-column gap report aligned with amenable's registration model.

1. Run `amenable dump-registry --out {cache}/registry.json` during extract.
2. Map `EvidenceLink.name` (`RustStdStandard<T>`) → std type path `T`.
3. Columns per type:
   - `rust_std_type` (Provenance metadata)
   - `evidence_link`
   - `kani_witness`, `creusot_witness`, `verus_witness`
   - `proof_test` (from `proof_chain_test.rs` parser)
4. Reuse existing `seeds/amenable/patches/amenable.json`.

**Exit criteria:**

- Checklist rows match what `proof_chain_test.rs` already asserts manually.
- `elicit_doc view coverage/gaps-impl.csv` prioritizes missing witness layers.

## Phase 3 — Shared infrastructure

- `summary.md` template varies by profile (not "elicitation Coverage Summary").
- Proof harness parser per profile (`proof_chain("RustStdStandard<…>")` vs
  elicitation's `assert_proofs_non_empty`).
- Optional: `homecoming` Extent registry via `inventory` when Phase 4 lands.

## Files to touch

| File | Change |
| --- | --- |
| `src/pipeline/config.rs` | `CoverageProfile`, homecoming hub |
| `src/pipeline/stages/impl_stages.rs` | Branch on profile |
| `src/collect/` | New `framework_impls.rs` or extend `prereqs.rs` |
| `src/impl_coverage.rs` | Generalize beyond `ElicitComplete` |
| `seeds/homecoming/patches/homecoming.json` | Std skip list |
| `README.md` | Framework coverage section |

## Non-goals (this plan)

- Shadow mirror drift (elicitation-only).
- Trenchcoats / wrapper coverage (elicitation-only).
- Generic-family registration (`impl Code for Option<T>`) as countable rows —
  inventory is concrete-type keyed; generics are coverage via monomorphizations
  only.
