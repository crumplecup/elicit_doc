//! Crate error wrapper with call-site location.

use tracing::instrument;

use crate::error::kind::{ArtifactError, CargoMetadataError, ElicitDocErrorKind};
use crate::error::sources::{
    ArtifactJsonSource, CargoMetadataSource, CsvSource, FmtSource, IoSource, RustdocParseSource,
    SerdeSource, SynSource,
};

/// Crate-level result alias.
pub type ElicitDocResult<T> = Result<T, ElicitDocError>;

/// Wrapper error carrying kind + call site location.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("elicit_doc: {kind} at {file}:{line}")]
pub struct ElicitDocError {
    pub kind: ElicitDocErrorKind,
    pub line: u32,
    pub file: &'static str,
}

impl ElicitDocError {
    #[track_caller]
    #[instrument(fields(?kind))]
    pub fn new(kind: ElicitDocErrorKind) -> Self {
        let loc = std::panic::Location::caller();
        Self {
            kind,
            line: loc.line(),
            file: loc.file(),
        }
    }

    #[track_caller]
    #[instrument(skip(msg))]
    pub fn cargo_invocation(msg: impl Into<String>) -> Self {
        Self::new(ElicitDocErrorKind::CargoInvocation { detail: msg.into() })
    }

    #[track_caller]
    #[instrument(skip(path))]
    pub fn rustdoc_missing(path: impl Into<String>) -> Self {
        Self::new(ElicitDocErrorKind::RustdocOutputMissing { path: path.into() })
    }

    #[track_caller]
    #[instrument(skip(msg))]
    pub fn cargo_metadata_detail(msg: impl Into<String>) -> Self {
        Self::new(ElicitDocErrorKind::CargoMetadata(
            CargoMetadataError::Detail { detail: msg.into() },
        ))
    }

    #[track_caller]
    #[instrument(skip(msg))]
    pub fn invariant(msg: impl Into<String>) -> Self {
        Self::new(ElicitDocErrorKind::Invariant { detail: msg.into() })
    }

    #[track_caller]
    #[instrument(skip(path))]
    pub fn artifact_missing(path: impl Into<String>) -> Self {
        Self::new(ElicitDocErrorKind::ArtifactMissing { path: path.into() })
    }

    #[track_caller]
    #[instrument(skip(msg))]
    pub fn artifact_detail(msg: impl Into<String>) -> Self {
        Self::new(ElicitDocErrorKind::Artifact(ArtifactError::Detail {
            detail: msg.into(),
        }))
    }
}

impl From<ElicitDocErrorKind> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(kind))]
    fn from(kind: ElicitDocErrorKind) -> Self {
        Self::new(kind)
    }
}

impl From<IoSource> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: IoSource) -> Self {
        Self::from_io(source)
    }
}

impl From<std::io::Error> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: std::io::Error) -> Self {
        Self::from_io(IoSource::from(source))
    }
}

impl From<FmtSource> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: FmtSource) -> Self {
        Self::from_fmt(source)
    }
}

impl From<std::fmt::Error> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: std::fmt::Error) -> Self {
        Self::from_fmt(FmtSource::from(source))
    }
}

impl From<CsvSource> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: CsvSource) -> Self {
        Self::from_csv(source)
    }
}

impl From<csv::Error> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: csv::Error) -> Self {
        Self::from_csv(CsvSource::from(source))
    }
}

impl From<SerdeSource> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: SerdeSource) -> Self {
        Self::from_serde(source)
    }
}

impl From<serde_json::Error> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: serde_json::Error) -> Self {
        Self::from_serde(SerdeSource::from(source))
    }
}

impl From<RustdocParseSource> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: RustdocParseSource) -> Self {
        Self::from_rustdoc_parse(source)
    }
}

impl From<ArtifactJsonSource> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: ArtifactJsonSource) -> Self {
        Self::from_artifact_json(source)
    }
}

impl From<CargoMetadataSource> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: CargoMetadataSource) -> Self {
        Self::from_cargo_metadata(source)
    }
}

impl From<cargo_metadata::Error> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: cargo_metadata::Error) -> Self {
        Self::from_cargo_metadata(CargoMetadataSource::from(source))
    }
}

impl From<SynSource> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: SynSource) -> Self {
        Self::from_syn_parse(source)
    }
}

impl From<syn::Error> for ElicitDocErrorKind {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: syn::Error) -> Self {
        Self::from_syn_parse(SynSource::from(source))
    }
}

impl From<IoSource> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: IoSource) -> Self {
        Self::new(source.into())
    }
}

impl From<std::io::Error> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: std::io::Error) -> Self {
        Self::from(IoSource::from(source))
    }
}

impl From<FmtSource> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: FmtSource) -> Self {
        Self::new(source.into())
    }
}

impl From<std::fmt::Error> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: std::fmt::Error) -> Self {
        Self::from(FmtSource::from(source))
    }
}

impl From<CsvSource> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: CsvSource) -> Self {
        Self::new(source.into())
    }
}

impl From<csv::Error> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: csv::Error) -> Self {
        Self::from(CsvSource::from(source))
    }
}

impl From<SerdeSource> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: SerdeSource) -> Self {
        Self::new(source.into())
    }
}

impl From<serde_json::Error> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: serde_json::Error) -> Self {
        Self::from(SerdeSource::from(source))
    }
}

impl From<RustdocParseSource> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: RustdocParseSource) -> Self {
        Self::new(source.into())
    }
}

impl From<ArtifactJsonSource> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: ArtifactJsonSource) -> Self {
        Self::new(source.into())
    }
}

impl From<CargoMetadataSource> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: CargoMetadataSource) -> Self {
        Self::new(source.into())
    }
}

impl From<cargo_metadata::Error> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: cargo_metadata::Error) -> Self {
        Self::from(CargoMetadataSource::from(source))
    }
}

impl From<SynSource> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: SynSource) -> Self {
        Self::new(source.into())
    }
}

impl From<syn::Error> for ElicitDocError {
    #[track_caller]
    #[instrument(skip(source))]
    fn from(source: syn::Error) -> Self {
        Self::from(SynSource::from(source))
    }
}
