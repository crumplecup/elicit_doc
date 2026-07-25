//! Pipeline stage implementations.

mod assessment;
mod build;
mod context;
mod extract_stage;
mod framework_stages;
mod impl_stages;
mod inventory_stage;
mod options;
mod orchestration;
mod shadow_stages;
mod summarize;

pub use context::{PipelineContext, ReportKind, StageOptions};
pub use options::{
    crate_selected, full_run, shadow_pair_selected, should_write_impl_gaps,
    should_write_shadow_gaps,
};
pub use orchestration::{
    run_all, stage_assess, stage_build, stage_extract, stage_inventory, stage_report,
};
pub use summarize::{stage_summarize, summarize_from_cache};
