//! Foreign error wrappers preserving the underlying `source` chain.

use serde::Serialize;
use serde::de::DeserializeOwned;
use tracing::instrument;

/// Preserved `std::io::Error` source.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct IoSource {
    pub source: std::io::Error,
}

impl From<std::io::Error> for IoSource {
    #[instrument(skip(source))]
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
    #[instrument(skip(source))]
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
    #[instrument(skip(source))]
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
    #[instrument(skip(source))]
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
    #[instrument(skip(source))]
    fn from(source: serde_json::Error) -> Self {
        Self {
            source: SerdeSource::from(source),
        }
    }
}

impl From<SerdeSource> for JsonSource {
    #[instrument(skip(source))]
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
    #[instrument(skip(source))]
    fn from(source: serde_json::Error) -> Self {
        Self {
            source: JsonSource::from(source),
        }
    }
}

impl From<JsonSource> for RustdocParseSource {
    #[instrument(skip(source))]
    fn from(source: JsonSource) -> Self {
        Self { source }
    }
}

impl RustdocParseSource {
    /// Deserialize a rustdoc JSON document with chain-preserving error conversion.
    #[instrument(skip(content))]
    pub fn parse_crate_json(content: &str) -> Result<rustdoc_types::Crate, Self> {
        match serde_json::from_str(content) {
            Ok(krate) => Ok(krate),
            Err(source) => Err(source.into()),
        }
    }
}

/// Pipeline artifact JSON failures.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("artifact JSON error: {source}")]
pub struct ArtifactJsonSource {
    pub source: JsonSource,
}

impl From<serde_json::Error> for ArtifactJsonSource {
    #[instrument(skip(source))]
    fn from(source: serde_json::Error) -> Self {
        Self {
            source: JsonSource::from(source),
        }
    }
}

impl From<JsonSource> for ArtifactJsonSource {
    #[instrument(skip(source))]
    fn from(source: JsonSource) -> Self {
        Self { source }
    }
}

impl ArtifactJsonSource {
    /// Serialize a pipeline artifact value as pretty JSON.
    #[instrument(skip(value))]
    pub fn to_pretty_string<T: Serialize>(value: &T) -> Result<String, Self> {
        match serde_json::to_string_pretty(value) {
            Ok(body) => Ok(body),
            Err(source) => Err(source.into()),
        }
    }

    /// Deserialize a pipeline artifact JSON payload.
    #[instrument]
    pub fn from_json_str<T: DeserializeOwned>(body: &str) -> Result<T, Self> {
        match serde_json::from_str(body) {
            Ok(value) => Ok(value),
            Err(source) => Err(source.into()),
        }
    }
}

/// Preserved `cargo_metadata::Error` source.
#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("{source}")]
pub struct CargoMetadataSource {
    pub source: cargo_metadata::Error,
}

impl From<cargo_metadata::Error> for CargoMetadataSource {
    #[instrument(skip(source))]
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
    #[instrument(skip(source))]
    fn from(source: syn::Error) -> Self {
        Self { source }
    }
}
