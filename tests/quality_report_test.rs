mod support;

use elicit_doc::{
    build_code_quality_report, build_workspace_allows_summary, build_workspace_antipatterns_summary,
    build_workspace_derives_summary, build_workspace_foreign_error_attenuation_summary,
    build_workspace_internal_error_chain_summary, build_workspace_modularity_summary,
    build_workspace_panics_summary, build_workspace_summary, write_code_quality_report,
    write_quality_workspace_summary, CodeQualityReportInputs, ErrorHandlingScanSummaries,
};

#[test]
fn code_quality_report_lists_resolution_order() -> miette::Result<()> {
    let report = build_code_quality_report(&CodeQualityReportInputs::new(
        ErrorHandlingScanSummaries::new(
            build_workspace_foreign_error_attenuation_summary(&[]),
            build_workspace_internal_error_chain_summary(&[]),
        ),
        build_workspace_antipatterns_summary(&[]),
        build_workspace_panics_summary(&[]),
        build_workspace_derives_summary(&[]),
        build_workspace_allows_summary(&[]),
        build_workspace_summary(&[]),
        build_workspace_modularity_summary(&[]),
    ));
    assert_eq!(report.areas().len(), 6);
    assert_eq!(report.areas()[0].title(), "Error handling");
    assert_eq!(report.areas()[4].title(), "Tracing instrumentation");
    assert_eq!(report.areas()[5].title(), "Modularity");

    let temp = support::tempdir()?;
    let path = temp.path().join("quality-report.md");
    support::library(write_code_quality_report(&report, &path))?;
    let body = support::read_to_string(path)?;
    assert!(body.contains("## Resolution order"));
    assert!(body.contains("foreign-error-attenuation.checklist.md"));
    assert!(body.contains("tracing-summary.md"));
    assert!(body.contains("modularity-summary.md"));

    let summary_path = temp.path().join("summary.md");
    support::library(write_quality_workspace_summary(&report, &summary_path))?;
    let summary = support::read_to_string(summary_path)?;
    assert!(summary.contains("# Quality workspace summary"));
    assert!(summary.contains("## Heuristics"));
    assert!(summary.contains("quality-report.md"));
    assert!(summary.contains("Tracing instrumentation"));
    Ok(())
}
