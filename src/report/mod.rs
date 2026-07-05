//! Coverage report writers (CSV + markdown checklists).

mod checklist;
mod csv;

pub use checklist::{write_impl_checklist_md, write_shadow_checklist_md};
pub use csv::{
    wrapper_aware_covered_count, write_impl_coverage_csv, write_impl_gaps_csv, write_shadow_csv,
    write_shadow_gaps_csv, write_trenchcoats_csv,
};
