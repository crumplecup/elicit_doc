# Derive patterns checklist

_Generated: 2026-07-07_

**Open items:** 0

**Documented exceptions:** 1

Replace manual builders, getters, setters, simple `new()`, and public struct fields with `derive_builder`, `derive_getters`, `derive_setters`, or `derive_new`. Documented custom initialization lives in `verif/quality/patches/derives/{crate}.json`.

## `elicit_doc`

### Documented exceptions

- [x] `error::wrapper::ElicitDocError::new` — ``fn new(…)` fills `ElicitDocError` via struct literal (≤4 params)` — _Custom initialization: #[track_caller] captures file/line at the error construction site; derive_new cannot preserve call-site location._

