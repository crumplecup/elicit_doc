mod inventory;
mod report;
mod run;
mod scan;

pub use inventory::{
    ModularityFinding, ModularityKind, ModularityScanReport, ModularityThresholds,
    WorkspaceModularitySummary, build_workspace_modularity_summary,
};
pub use report::{
    write_modularity_checklist, write_modularity_csv, write_modularity_quality_summary,
};
pub use run::run_quality_modularity;
pub use scan::{
    scan_crate_modularity, scan_rust_source as scan_modularity_rust_source,
    write_modularity_scan_cache,
};
