//! Umbrella error kind variants.

use tracing::instrument;

use crate::error::sources::{
    ArtifactJsonSource, CargoMetadataSource, CsvSource, FmtSource, IoSource, RustdocParseSource,
    SerdeSource, SynSource,
};

/// Non-foreign artifact failure detail (invariant / layout messages).
#[derive(Debug, derive_more::Display)]
pub enum ArtifactError {
    #[display("pipeline artifact error: {_0}")]
    Json(ArtifactJsonSource),
    #[display("pipeline artifact error: {detail}")]
    Detail { detail: String },
}

/// Non-foreign cargo metadata detail (workspace lookup messages).
#[derive(Debug, derive_more::Display)]
pub enum CargoMetadataError {
    #[display("cargo metadata error: {_0}")]
    Source(CargoMetadataSource),
    #[display("cargo metadata error: {detail}")]
    Detail { detail: String },
}

/// Error kind for elicit_doc operations.
#[derive(Debug, derive_more::Display, derive_more::Error)]
pub enum ElicitDocErrorKind {
    /// Failed to invoke or locate `cargo`.
    #[display("cargo invocation failed: {detail}")]
    CargoInvocation { detail: String },

    /// `cargo rustdoc` produced no JSON output file.
    #[display("rustdoc JSON not found at {path}")]
    RustdocOutputMissing { path: String },

    /// Failed to parse the rustdoc JSON.
    #[display("rustdoc JSON parse error: {source}")]
    RustdocParse { source: RustdocParseSource },

    /// Failed to locate the workspace root via `cargo metadata`.
    #[display("cargo metadata error: {_0}")]
    CargoMetadata(CargoMetadataError),

    /// IO error (reading/writing files).
    #[display("IO error: {source}")]
    Io { source: IoSource },

    /// Formatting error (`write!` / `writeln!` on `Write` targets).
    #[display("format error: {source}")]
    Fmt { source: FmtSource },

    /// CSV serialization error.
    #[display("CSV error: {source}")]
    Csv { source: CsvSource },

    /// Serde data-format error (`serde_json` in this crate).
    #[display("serde error: {source}")]
    Serde { source: SerdeSource },

    /// Syn parse failure during quality scans.
    #[display("syn parse error: {source}")]
    SynParse { source: SynSource },

    /// Internal analysis invariant was violated.
    #[display("analysis invariant violated: {detail}")]
    Invariant { detail: String },

    /// A required pipeline artifact is missing.
    #[display("pipeline artifact missing: {path}")]
    ArtifactMissing { path: String },

    /// Failed to serialize or deserialize a pipeline artifact.
    #[display("pipeline artifact error: {_0}")]
    Artifact(ArtifactError),
}

impl ElicitDocErrorKind {
    #[instrument(skip(source))]
    pub(crate) fn from_io(source: IoSource) -> Self {
        Self::Io { source }
    }

    #[instrument(skip(source))]
    pub(crate) fn from_fmt(source: FmtSource) -> Self {
        Self::Fmt { source }
    }

    #[instrument(skip(source))]
    pub(crate) fn from_csv(source: CsvSource) -> Self {
        Self::Csv { source }
    }

    #[instrument(skip(source))]
    pub(crate) fn from_serde(source: SerdeSource) -> Self {
        Self::Serde { source }
    }

    #[instrument(skip(source))]
    pub(crate) fn from_rustdoc_parse(source: RustdocParseSource) -> Self {
        Self::RustdocParse { source }
    }

    #[instrument(skip(source))]
    pub(crate) fn from_cargo_metadata(source: CargoMetadataSource) -> Self {
        Self::CargoMetadata(CargoMetadataError::Source(source))
    }

    #[instrument(skip(source))]
    pub(crate) fn from_artifact_json(source: ArtifactJsonSource) -> Self {
        Self::Artifact(ArtifactError::Json(source))
    }

    #[instrument(skip(source))]
    pub(crate) fn from_syn_parse(source: SynSource) -> Self {
        Self::SynParse { source }
    }
}

impl std::error::Error for ArtifactError {
    #[instrument]
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(inner) => Some(inner),
            Self::Detail { .. } => None,
        }
    }
}

impl std::error::Error for CargoMetadataError {
    #[instrument(skip(self))]
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Source(inner) => Some(inner),
            Self::Detail { .. } => None,
        }
    }
}
