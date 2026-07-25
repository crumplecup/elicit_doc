mod exceptions;
mod inventory;
mod report;
mod run;
mod scan;

pub use exceptions::{
    AntipatternExceptionEntry, AntipatternExceptionSet, AntipatternScanReportWithExceptions,
    DocumentedAntipatternFinding, apply_antipattern_exceptions, load_antipattern_exceptions,
    resolve_antipattern_patches_dir,
};

pub use inventory::{
    AntipatternFinding, AntipatternRuleId, AntipatternScanReport, WorkspaceAntipatternsSummary,
    build_workspace_antipatterns_summary,
};
pub use report::{
    write_antipatterns_checklist, write_antipatterns_csv, write_antipatterns_quality_summary,
};
pub use run::run_quality_antipatterns;
pub use scan::{
    scan_crate_antipatterns, scan_rust_source as scan_antipatterns_rust_source,
    write_antipatterns_scan_cache,
};
