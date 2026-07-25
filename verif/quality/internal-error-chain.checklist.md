# Internal error chain checklist

_Generated: 2026-07-09_

**Type graph nodes:** 28 — **Compliance violations:** 6

Static inventory of crate error types (internal leaves vs links vs foreign bridges) and call sites that stringify or discard typed foreign errors.

## `elicit_doc`

### Type graph

#### ERROR-CHAIN-FOREIGN-BRIDGE

- [x] `sources::CargoMetadataSource` → `cargo_metadata::Error` (depth 1, foreign=true) — `src/error/sources.rs:167`
- [x] `sources::CsvSource` → `csv::Error` (depth 1, foreign=true) — `src/error/sources.rs:39`
- [x] `sources::FmtSource` → `std::fmt::Error` (depth 1, foreign=true) — `src/error/sources.rs:25`
- [x] `sources::IoSource` → `std::io::Error` (depth 1, foreign=true) — `src/error/sources.rs:11`
- [x] `sources::SerdeSource` → `serde_json::Error` (depth 1, foreign=true) — `src/error/sources.rs:53`
- [x] `sources::SynSource` → `syn::Error` (depth 1, foreign=true) — `src/error/sources.rs:181`

#### ERROR-CHAIN-INTERNAL-LEAF

- [x] `ArtifactError::Detail` → `—` (depth 0, foreign=false) — `src/error/kind.rs:15`
- [x] `CargoMetadataError::Detail` → `—` (depth 0, foreign=false) — `src/error/kind.rs:24`
- [x] `ElicitDocErrorKind::ArtifactMissing` → `—` (depth 0, foreign=false) — `src/error/kind.rs:71`
- [x] `ElicitDocErrorKind::CargoInvocation` → `—` (depth 0, foreign=false) — `src/error/kind.rs:31`
- [x] `ElicitDocErrorKind::Invariant` → `—` (depth 0, foreign=false) — `src/error/kind.rs:67`
- [x] `ElicitDocErrorKind::RustdocOutputMissing` → `—` (depth 0, foreign=false) — `src/error/kind.rs:35`

#### ERROR-CHAIN-INTERNAL-LINK

- [x] `ArtifactError` → `None` (depth 1, foreign=false) — `src/error/kind.rs:122`
- [x] `ArtifactError::Json` → `ArtifactJsonSource` (depth 1, foreign=false) — `src/error/kind.rs:13`
- [x] `CargoMetadataError` → `None` (depth 1, foreign=false) — `src/error/kind.rs:132`
- [x] `CargoMetadataError::Source` → `CargoMetadataSource` (depth 1, foreign=false) — `src/error/kind.rs:22`
- [x] `ElicitDocErrorKind::Artifact` → `ArtifactError` (depth 2, foreign=false) — `src/error/kind.rs:75`
- [x] `ElicitDocErrorKind::CargoMetadata` → `CargoMetadataError` (depth 2, foreign=false) — `src/error/kind.rs:43`
- [x] `ElicitDocErrorKind::Csv` → `CsvSource` (depth 1, foreign=false) — `src/error/kind.rs:55`
- [x] `ElicitDocErrorKind::Fmt` → `FmtSource` (depth 1, foreign=false) — `src/error/kind.rs:51`
- [x] `ElicitDocErrorKind::Io` → `IoSource` (depth 1, foreign=false) — `src/error/kind.rs:47`
- [x] `ElicitDocErrorKind::RustdocParse` → `RustdocParseSource` (depth 1, foreign=false) — `src/error/kind.rs:39`
- [x] `ElicitDocErrorKind::Serde` → `SerdeSource` (depth 1, foreign=false) — `src/error/kind.rs:59`
- [x] `ElicitDocErrorKind::SynParse` → `SynSource` (depth 1, foreign=false) — `src/error/kind.rs:63`
- [x] `sources::ArtifactJsonSource` → `JsonSource` (depth 1, foreign=false) — `src/error/sources.rs:124`
- [x] `sources::JsonSource` → `SerdeSource` (depth 1, foreign=false) — `src/error/sources.rs:67`
- [x] `sources::RustdocParseSource` → `JsonSource` (depth 1, foreign=false) — `src/error/sources.rs:90`
- [x] `wrapper::ElicitDocError` → `ElicitDocErrorKind` (depth 1, foreign=true) — `src/error/wrapper.rs:14`

### Compliance violations

#### ERROR-CHAIN-COMPLIANCE-DISCARD-TYPED-001

- [ ] `cli::load_dotenv` — `src/cli.rs:534` — foreign `foreign-bound` — constructor `ElicitDocError::invariant` — `match … {{ Err(…) => … }}`

## `elicit_rstar`

### Compliance violations

#### ERROR-CHAIN-COMPLIANCE-STRINGIFY-001

- [ ] `factory::serialize_success` — `src/factory.rs:417` — foreign `serde_json::Error` — constructor `—` — `serde_json::to_string(…).map_err(…)`

## `elicit_serde`

### Compliance violations

#### ERROR-CHAIN-COMPLIANCE-STRINGIFY-001

- [ ] `trait_factories::T::to_json` — `src/trait_factories.rs:49` — foreign `serde_json::Error` — constructor `—` — `serde_json::to_string(…).map_err(…)`
- [ ] `trait_factories::T::from_json` — `src/trait_factories.rs:66` — foreign `serde_json::Error` — constructor `—` — `serde_json::from_str(…).map_err(…)`

## `elicit_tokio`

### Compliance violations

#### ERROR-CHAIN-COMPLIANCE-STRINGIFY-001

- [ ] `runtime::runtime_inspect_flavor` — `src/runtime.rs:311` — foreign `serde_json::Error` — constructor `—` — `serde_json::to_string(…).map_err(…)`

## `elicitation`

### Compliance violations

#### ERROR-CHAIN-COMPLIANCE-STRINGIFY-001

- [ ] `primitives::tower_types::builder_types::TowerLayerKind::elicit` — `src/primitives/tower_types/builder_types.rs:140` — foreign `serde_json::Error` — constructor `—` — `serde_json::from_str(…).map_err(…)`

