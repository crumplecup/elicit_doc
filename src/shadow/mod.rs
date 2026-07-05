//! Shadow crate coverage analysis — use cases 3 and 4.
//!
//! Compares a target crate's [`Inventory`](crate::Inventory) against its shadow crate inventory
//! to produce a [`ShadowReport`] showing coverage, extras, and probable drifts.

mod build;
mod matching;
mod types;
mod verification;

pub use build::build_shadow_report;
pub use types::{
    DriftPair, ShadowBuildMaps, ShadowReport, ShadowRow, ShadowStatus, TraitImplCoverage,
    TypeMethodCoverage,
};
