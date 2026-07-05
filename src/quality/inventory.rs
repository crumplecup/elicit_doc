//! Data model for tracing instrument scans.

use std::path::PathBuf;

use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use tracing::instrument;

/// How a discovered item is categorized.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FunctionKind {
    /// Module-level `fn`.
    Free,
    /// Method on an inherent `impl`.
    InherentMethod,
    /// Method on a trait `impl`.
    TraitImplMethod,
}

impl std::fmt::Display for FunctionKind {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Free => write!(f, "free"),
            Self::InherentMethod => write!(f, "inherent"),
            Self::TraitImplMethod => write!(f, "trait_impl"),
        }
    }
}

/// Rust visibility rendered for reports.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VisibilityLabel {
    Public,
    PubCrate,
    PubSuper,
    PubInPath(String),
    Private,
}

impl std::fmt::Display for VisibilityLabel {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Public => write!(f, "pub"),
            Self::PubCrate => write!(f, "pub(crate)"),
            Self::PubSuper => write!(f, "pub(super)"),
            Self::PubInPath(path) => write!(f, "pub({path})"),
            Self::Private => write!(f, "private"),
        }
    }
}

/// One discovered function or method in source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Builder)]
#[builder(setter(into))]
pub struct FunctionRecord {
    pub crate_name: String,
    pub qualified_name: String,
    pub kind: FunctionKind,
    pub visibility: VisibilityLabel,
    pub file: PathBuf,
    pub line: u32,
    pub instrumented: bool,
    pub instrument_args: Option<String>,
}

/// Scan configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanOptions {
    /// Skip `fn main` in binary entry files (default: true).
    pub exclude_main_in_binary_entry: bool,
}

impl Default for ScanOptions {
    #[instrument]
    fn default() -> Self {
        Self {
            exclude_main_in_binary_entry: true,
        }
    }
}

/// All functions discovered in one crate `src/` tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanReport {
    pub crate_name: String,
    pub records: Vec<FunctionRecord>,
}
