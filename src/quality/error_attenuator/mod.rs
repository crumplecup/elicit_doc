//! Foreign-error handling attenuation — join positive and negative probes.

mod assess;
mod inventory;
mod report;

pub use assess::build_foreign_error_attenuation_report;
pub use inventory::{
    ErrorHandlingResolutionId, ForeignErrorAttenuationFinding, ForeignErrorAttenuationReport,
    ForeignErrorHandlingClass, WorkspaceForeignErrorAttenuationSummary,
    build_workspace_foreign_error_attenuation_summary,
};
pub use report::{
    write_foreign_error_attenuation_checklist, write_foreign_error_attenuation_csv,
    write_foreign_error_attenuation_summary,
};
