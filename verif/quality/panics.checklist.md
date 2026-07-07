# Panic sources checklist

_Generated: 2026-07-07_

**Open items:** 0

**Documented exceptions:** 5

Inventory of `panic!`, `unreachable!`, `.expect(…)`, `.unwrap(…)`, and `compile_error!` sites in `src/` and `tests/`. Documented exceptions live in `verif/quality/patches/panics/{crate}.json` (same role as coverage patch sets). Resolution strategies are out of scope for this checklist.

## `elicit_doc`

### Documented exceptions

- [x] `fixtures::quality::panics::panic_sources::explodes` — `tests/fixtures/quality/panics/panic_sources.rs:2` — `panic!("boom")` — _Scanner regression fixture: intentional panic!, unreachable!, expect, unwrap, and compile_error! samples exercised by tests/quality_panic_scan_test.rs_
- [x] `fixtures::quality::panics::panic_sources::not_possible` — `tests/fixtures/quality/panics/panic_sources.rs:6` — `unreachable!("not possible")` — _Scanner regression fixture: intentional panic!, unreachable!, expect, unwrap, and compile_error! samples exercised by tests/quality_panic_scan_test.rs_
- [x] `fixtures::quality::panics::panic_sources::expects` — `tests/fixtures/quality/panics/panic_sources.rs:10` — `.expect("missing value")` — _Scanner regression fixture: intentional panic!, unreachable!, expect, unwrap, and compile_error! samples exercised by tests/quality_panic_scan_test.rs_
- [x] `fixtures::quality::panics::panic_sources::unwraps` — `tests/fixtures/quality/panics/panic_sources.rs:14` — `.unwrap(…)` — _Scanner regression fixture: intentional panic!, unreachable!, expect, unwrap, and compile_error! samples exercised by tests/quality_panic_scan_test.rs_
- [x] `fixtures::quality::panics::panic_sources::compile_fail` — `tests/fixtures/quality/panics/panic_sources.rs:18` — `compile_error!("intentional fixture")` — _Scanner regression fixture: intentional panic!, unreachable!, expect, unwrap, and compile_error! samples exercised by tests/quality_panic_scan_test.rs_

