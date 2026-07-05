//! Gaps analysis — cross-crate actionable summary derived from impl and shadow reports.

mod r#impl;
mod shadow;

pub use r#impl::{
    ImplGapEntry, ImplGapKind, ImplRowAssessment, ImplRowKind, assess_impl_entry, build_impl_gaps,
};
pub use shadow::{
    ShadowCoverageKind, ShadowGapEntry, ShadowGapKind, assess_shadow_row, build_shadow_gaps,
    is_shadow_infrastructure_name,
};
