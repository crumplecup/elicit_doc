# Planning index

Active implementation plans for `elicit_doc`. Each document lists phases, exit
criteria, and links to artifacts.

| Document | Status | Summary |
| --- | --- | --- |
| [Tracing instrument scanner (Layer A)](docs/planning/tracing-instrument-scanner.md) | **In progress** | syn scan for `#[instrument]`; `verif/quality/tracing-*` |
| [Derive patterns scanner](docs/planning/derive-patterns-scanner.md) | **In progress** | derives / getters / pub fields → checklists |
| [Panic sources scanner](docs/planning/panic-sources-scanner.md) | **Phase 1** | `panic!`, `unreachable!`, `expect`, `unwrap`, `compile_error!` in `src/` + `tests/` |
| [Antipatterns scanner](docs/planning/antipatterns-scanner.md) | **Phase 1** | probe inventory; first probe: `Box<dyn Error>` |
| [Error sites inventory](docs/planning/error-sites-inventory.md) | **Phase 2** | intermediate sites + partition (internal / other / edge) |
| [Error chain preservation probe](docs/planning/error-chain-preservation-probe.md) | **Phase 1** | positive pattern: wrapper `source` + `?` propagation |
| [Foreign error attenuation](docs/planning/foreign-error-attenuation.md) | **Phase 3** | good vs bad join + resolution metrics |
| [Error reporting boundary](docs/planning/error-reporting-boundary.md) | **In progress** | miette in main/tests; typed errors in lib |
| [Framework trait coverage](docs/planning/framework-trait-coverage.md) | **Planned** | std type lists for amenable Provenance/Witness and homecoming `Code` |

## Completed / archived

_None yet._
