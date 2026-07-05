# Error reporting boundary (miette)

Planning document for **miette at presentation boundaries only**, while library
code keeps strongly typed `ElicitDocError` / `ElicitDocResult` routing.

Future library error-handling heuristics can ignore main/tests because failures
there are converted at the boundary, not mixed into `src/` patterns.

---

## Policy

| Layer | Error type | Reporting |
| --- | --- | --- |
| `src/` (library) | `ElicitDocResult<T>`, `ElicitDocError` | `derive_more`, tracing |
| `src/main.rs`, `src/boundary.rs` | miette `Report` | Fancy hook, `CliError` wrapper |
| `tests/` | miette `Report` via `tests/support.rs` | `TestError` wrapper + `library()` |

**Do not** add miette imports to `src/` library modules (except optional feature
TBD). Wrappers live in binary-only and test-only code to satisfy orphan rules.

---

## Conversion patterns

**Main:**

```rust
// src/boundary.rs
elicit_doc::cli::run().map_err(|err| Report::from(CliError(err)))?;
```

**Tests:**

```rust
mod support;

#[test]
fn example() -> miette::Result<()> {
    let value = support::library(elicit_doc::some_api())?;
    Ok(())
}
```

---

## Future scanner (library error-handling)

Once boundaries use miette, scan **`src/` only** for:

- Manual `map_err` stringification
- `?` on foreign errors without `error_from!` bridge
- Missing `#[instrument]` on error constructors (existing tracing loop)

Exclude `src/main.rs`, `src/boundary.rs`, `tests/**` from those rules.

---

## Dependencies

```toml
[dependencies.miette]
version = "7"
optional = true
features = ["fancy"]

[features]
default = ["cli"]
cli = ["dep:miette"]

[dev-dependencies.miette]
version = "7"
features = ["fancy"]
```
