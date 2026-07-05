# Panic sources checklist

_Generated: 2026-07-05_

**Open items:** 5

Inventory of `panic!`, `unreachable!`, `.expect(…)`, and `compile_error!` sites. Resolution strategies are out of scope for this checklist.

## `elicit_doc`

### PANIC-SOURCE-EXPECT

- [ ] `pipeline::fingerprint::hash_json_value` — `src/pipeline/fingerprint.rs:427` — `.expect("BuildInputs should serialize")`
- [ ] `quality::scan::FileScanVisitor::record_fn` — `src/quality/scan.rs:167` — `.expect("valid FunctionRecord")`
- [ ] `quality::targets::list_scan_targets` — `src/quality/targets.rs:74` — `.expect("checked some")`

### PANIC-SOURCE-PANIC

- [ ] `testing::assertions::assert_fingerprints_valid` — `src/testing/assertions.rs:157` — `panic!("build fingerprint should be valid, got {other:?}")`
- [ ] `testing::assertions::assert_fingerprints_valid` — `src/testing/assertions.rs:165` — `panic!("inventory fingerprint should be valid, got {other:?}")`

