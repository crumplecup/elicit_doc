# Internal error chain checklist

_Generated: 2026-07-07_

**Type graph nodes:** 28 — **Compliance violations:** 0

Static inventory of crate error types (internal leaves vs links vs foreign bridges) and call sites that stringify or discard typed foreign errors.

## `elicit_doc`

### Type graph

#### ERROR-CHAIN-FOREIGN-BRIDGE

- [x] `sources::CargoMetadataSource` → `cargo_metadata::Error` (depth 1, foreign=true) — `src/error/sources.rs:178`
- [x] `sources::CsvSource` → `csv::Error` (depth 1, foreign=true) — `src/error/sources.rs:46`
- [x] `sources::FmtSource` → `std::fmt::Error` (depth 1, foreign=true) — `src/error/sources.rs:30`
- [x] `sources::IoSource` → `std::io::Error` (depth 1, foreign=true) — `src/error/sources.rs:14`
- [x] `sources::SerdeSource` → `serde_json::Error` (depth 1, foreign=true) — `src/error/sources.rs:62`
- [x] `sources::SynSource` → `syn::Error` (depth 1, foreign=true) — `src/error/sources.rs:194`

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
- [x] `CargoMetadataError` → `None` (depth 1, foreign=false) — `src/error/kind.rs:131`
- [x] `CargoMetadataError::Source` → `CargoMetadataSource` (depth 1, foreign=false) — `src/error/kind.rs:22`
- [x] `ElicitDocErrorKind::Artifact` → `ArtifactError` (depth 2, foreign=false) — `src/error/kind.rs:75`
- [x] `ElicitDocErrorKind::CargoMetadata` → `CargoMetadataError` (depth 2, foreign=false) — `src/error/kind.rs:43`
- [x] `ElicitDocErrorKind::Csv` → `CsvSource` (depth 1, foreign=false) — `src/error/kind.rs:55`
- [x] `ElicitDocErrorKind::Fmt` → `FmtSource` (depth 1, foreign=false) — `src/error/kind.rs:51`
- [x] `ElicitDocErrorKind::Io` → `IoSource` (depth 1, foreign=false) — `src/error/kind.rs:47`
- [x] `ElicitDocErrorKind::RustdocParse` → `RustdocParseSource` (depth 1, foreign=false) — `src/error/kind.rs:39`
- [x] `ElicitDocErrorKind::Serde` → `SerdeSource` (depth 1, foreign=false) — `src/error/kind.rs:59`
- [x] `ElicitDocErrorKind::SynParse` → `SynSource` (depth 1, foreign=false) — `src/error/kind.rs:63`
- [x] `sources::ArtifactJsonSource` → `JsonSource` (depth 1, foreign=false) — `src/error/sources.rs:135`
- [x] `sources::JsonSource` → `SerdeSource` (depth 1, foreign=false) — `src/error/sources.rs:78`
- [x] `sources::RustdocParseSource` → `JsonSource` (depth 1, foreign=false) — `src/error/sources.rs:101`
- [x] `wrapper::ElicitDocError` → `ElicitDocErrorKind` (depth 1, foreign=true) — `src/error/wrapper.rs:14`

