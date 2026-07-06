//! Foreign error wrappers preserving the underlying `source` chain.

use tracing::instrument;

/// Preserved `std::io::Error` source.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct IoSource {
    pub source: std::io::Error,
}

impl From<std::io::Error> for IoSource {
    #[instrument]
    fn from(source: std::io::Error) -> Self {
        Self { source }
    }
}

/// Preserved `std::fmt::Error` source.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct FmtSource {
    pub source: std::fmt::Error,
}

impl From<std::fmt::Error> for FmtSource {
    #[instrument]
    fn from(source: std::fmt::Error) -> Self {
        Self { source }
    }
}

/// Preserved `csv::Error` source.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct CsvSource {
    pub source: csv::Error,
}

impl From<csv::Error> for CsvSource {
    #[instrument]
    fn from(source: csv::Error) -> Self {
        Self { source }
    }
}

/// Preserved serde data-format error (`serde_json` in this crate).
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct SerdeSource {
    pub source: serde_json::Error,
}

impl From<serde_json::Error> for SerdeSource {
    #[instrument]
    fn from(source: serde_json::Error) -> Self {
        Self { source }
    }
}

/// Preserved `serde_json::Error` source (JSON payload wrapper).
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct JsonSource {
    pub source: SerdeSource,
}

impl From<serde_json::Error> for JsonSource {
    #[instrument]
    fn from(source: serde_json::Error) -> Self {
        Self {
            source: SerdeSource::from(source),
        }
    }
}

impl From<SerdeSource> for JsonSource {
    #[instrument]
    fn from(source: SerdeSource) -> Self {
        Self { source }
    }
}

/// Rustdoc JSON parse failures.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("rustdoc JSON parse error: {source}")]
pub struct RustdocParseSource {
    pub source: JsonSource,
}

impl From<serde_json::Error> for RustdocParseSource {
    #[instrument]
    fn from(source: serde_json::Error) -> Self {
        Self {
            source: JsonSource::from(source),
        }
    }
}

impl From<JsonSource> for RustdocParseSource {
    #[instrument]
    fn from(source: JsonSource) -> Self {
        Self { source }
    }
}

/// Pipeline artifact JSON failures.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("artifact JSON error: {source}")]
pub struct ArtifactJsonSource {
    pub source: JsonSource,
}

impl From<serde_json::Error> for ArtifactJsonSource {
    #[instrument]
    fn from(source: serde_json::Error) -> Self {
        Self {
            source: JsonSource::from(source),
        }
    }
}

impl From<JsonSource> for ArtifactJsonSource {
    #[instrument]
    fn from(source: JsonSource) -> Self {
        Self { source }
    }
}

/// Preserved `cargo_metadata::Error` source.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct CargoMetadataSource {
    pub source: cargo_metadata::Error,
}

impl From<cargo_metadata::Error> for CargoMetadataSource {
    #[instrument]
    fn from(source: cargo_metadata::Error) -> Self {
        Self { source }
    }
}

/// Preserved `syn::Error` source.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct SynSource {
    pub source: syn::Error,
}

impl From<syn::Error> for SynSource {
    #[instrument]
    fn from(source: syn::Error) -> Self {
        Self { source }
    }
}
