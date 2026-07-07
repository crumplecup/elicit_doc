use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use elicit_doc::{
    ImplStatus, ItemKind, ShadowReport, SummaryInputs, TestStatus,
    TraitPrereqs, TraitPrereqsBuilder, WrapperCoverage, WrapperCoverageMap,
    impl_coverage_report_from_entries, write_summary_md,
};

mod report_helpers;

use report_helpers::{all_traits_present, build_impl_coverage_entry, impl_entry, impl_report_for_crate};

fn build_prereqs(
    configure: impl FnOnce(&mut TraitPrereqsBuilder),
) -> miette::Result<TraitPrereqs> {
    let mut builder = TraitPrereqsBuilder::default();
    configure(&mut builder);
    builder
        .build()
        .map_err(|err| miette::miette!("valid TraitPrereqs: {err}"))
}

fn temp_summary_path(test_name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("elicit_doc-{test_name}-{nanos}.md"))
}

fn empty_shadow_report(target_crate: &str, shadow_crate: &str) -> ShadowReport {
    ShadowReport::new(
        target_crate.to_string(),
        "1.0.0".to_string(),
        shadow_crate.to_string(),
        "1.0.0".to_string(),
        Vec::new(),
        0,
        0,
        0,
        0,
        0.0,
        0,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
}

#[test]
fn summary_sorts_impl_and_shadow_sections_alphabetically() {
    let summary_path = temp_summary_path("summary-order");
    let impl_reports = vec![
        (
            "url".to_string(),
            impl_coverage_report_from_entries("url".to_string(), "1.0.0".to_string(), Vec::new()),
        ),
        (
            "chrono".to_string(),
            impl_coverage_report_from_entries(
                "chrono".to_string(),
                "1.0.0".to_string(),
                Vec::new(),
            ),
        ),
        (
            "reqwest".to_string(),
            impl_coverage_report_from_entries(
                "reqwest".to_string(),
                "1.0.0".to_string(),
                Vec::new(),
            ),
        ),
    ];
    let shadow_reports = vec![
        (
            "url".to_string(),
            "elicit_url".to_string(),
            empty_shadow_report("url", "elicit_url"),
        ),
        (
            "chrono".to_string(),
            "elicit_chrono".to_string(),
            empty_shadow_report("chrono", "elicit_chrono"),
        ),
        (
            "reqwest".to_string(),
            "elicit_reqwest".to_string(),
            empty_shadow_report("reqwest", "elicit_reqwest"),
        ),
    ];

    let write_result = write_summary_md(
        &SummaryInputs::new(
            &impl_reports,
            &[],
            None,
            &shadow_reports,
            &[],
            &[],
            None,
        ),
        &summary_path,
    );
    assert!(
        write_result.is_ok(),
        "summary should write: {write_result:?}"
    );

    let summary_result = fs::read_to_string(&summary_path);
    assert!(
        summary_result.is_ok(),
        "summary should be readable: {summary_result:?}"
    );
    let summary = summary_result.unwrap_or_default();
    let impl_chrono = summary.find("| `chrono` | 1.0.0 |");
    let impl_reqwest = summary.find("| `reqwest` | 1.0.0 |");
    let impl_url = summary.find("| `url` | 1.0.0 |");
    assert!(impl_chrono.is_some(), "chrono impl row");
    assert!(impl_reqwest.is_some(), "reqwest impl row");
    assert!(impl_url.is_some(), "url impl row");
    let impl_chrono = impl_chrono.unwrap_or_default();
    let impl_reqwest = impl_reqwest.unwrap_or_default();
    let impl_url = impl_url.unwrap_or_default();
    assert!(impl_chrono < impl_reqwest);
    assert!(impl_reqwest < impl_url);

    let shadow_chrono = summary.find("| `chrono` | 1.0.0 | `elicit_chrono` |");
    let shadow_reqwest = summary.find("| `reqwest` | 1.0.0 | `elicit_reqwest` |");
    let shadow_url = summary.find("| `url` | 1.0.0 | `elicit_url` |");
    assert!(shadow_chrono.is_some(), "chrono shadow row");
    assert!(shadow_reqwest.is_some(), "reqwest shadow row");
    assert!(shadow_url.is_some(), "url shadow row");
    let shadow_chrono = shadow_chrono.unwrap_or_default();
    let shadow_reqwest = shadow_reqwest.unwrap_or_default();
    let shadow_url = shadow_url.unwrap_or_default();
    assert!(shadow_chrono < shadow_reqwest);
    assert!(shadow_reqwest < shadow_url);

    let _ = fs::remove_file(summary_path);
}

#[test]
fn summary_uses_effective_coverage_not_only_direct_elicit_complete() -> miette::Result<()> {
    let summary_path = temp_summary_path("summary-effective-coverage");
    let impl_reports = vec![(
        "example".to_string(),
        impl_coverage_report_from_entries(
            "example".to_string(),
            "1.0.0".to_string(),
            vec![
                build_impl_coverage_entry(|builder| {
                    builder.type_path("example::Direct".to_string());
                    builder.type_kind(ItemKind::Struct);
                    builder.is_generic(false);
                    builder.lifetime_params(Vec::new());
                    builder.type_params(Vec::new());
                    builder.elicit_impl(ImplStatus::Complete);
                    builder.proof_test(TestStatus::Covered);
                    builder.composition_test(TestStatus::Covered);
                    builder.prereqs(all_traits_present()?);
                    builder.notes(String::new());
                    Ok(())
                })?,
                build_impl_coverage_entry(|builder| {
                    builder.type_path("example::Blocked".to_string());
                    builder.type_kind(ItemKind::Struct);
                    builder.is_generic(false);
                    builder.lifetime_params(Vec::new());
                    builder.type_params(Vec::new());
                    builder.elicit_impl(ImplStatus::Missing);
                    builder.proof_test(TestStatus::Missing);
                    builder.composition_test(TestStatus::Missing);
                    builder.prereqs(build_prereqs(|builder| {
                        builder.elicitation_trait(true);
                        builder.elicit_introspect(true);
                        builder.elicit_spec(true);
                        builder.elicit_prompt_tree(true);
                        builder.to_code_literal(true);
                    })?);
                    builder.notes(String::new());
                    Ok(())
                })?,
                build_impl_coverage_entry(|builder| {
                    builder.type_path("example::Borrowed".to_string());
                    builder.type_kind(ItemKind::Struct);
                    builder.is_generic(true);
                    builder.lifetime_params(vec!["'a".to_string()]);
                    builder.type_params(Vec::new());
                    builder.elicit_impl(ImplStatus::Missing);
                    builder.proof_test(TestStatus::Missing);
                    builder.composition_test(TestStatus::Missing);
                    builder.prereqs(build_prereqs(|builder| {
                        builder.serialize(true);
                        builder.deserialize(true);
                        builder.json_schema(true);
                        builder.elicit_spec(true);
                        builder.elicit_prompt_tree(true);
                        builder.to_code_literal(true);
                    })?);
                    builder.notes(String::new());
                    Ok(())
                })?,
                build_impl_coverage_entry(|builder| {
                    builder.type_path("example::Gap".to_string());
                    builder.type_kind(ItemKind::Struct);
                    builder.is_generic(false);
                    builder.lifetime_params(Vec::new());
                    builder.type_params(Vec::new());
                    builder.elicit_impl(ImplStatus::Missing);
                    builder.proof_test(TestStatus::Missing);
                    builder.composition_test(TestStatus::Missing);
                    builder.prereqs(build_prereqs(|builder| {
                        builder.serialize(true);
                        builder.deserialize(true);
                        builder.json_schema(true);
                        builder.elicitation_trait(true);
                        builder.elicit_introspect(true);
                        builder.elicit_prompt_tree(true);
                        builder.to_code_literal(true);
                    })?);
                    builder.notes(String::new());
                    Ok(())
                })?,
            ],
        ),
    )];

    let write_result = write_summary_md(
        &SummaryInputs::new(
            &impl_reports,
            &[],
            None,
            &[],
            &[],
            &[],
            None,
        ),
        &summary_path,
    );
    assert!(
        write_result.is_ok(),
        "summary should write: {write_result:?}"
    );

    let summary_result = fs::read_to_string(&summary_path);
    assert!(
        summary_result.is_ok(),
        "summary should be readable: {summary_result:?}"
    );
    let summary = summary_result.unwrap_or_default();
    assert!(
        summary.contains("| `example` | 1.0.0 | 4 | 3 | 1 | 1 | 0 | 1 | 75.0% |"),
        "summary should count effective coverage, not only direct ElicitComplete:\n{summary}"
    );
    assert!(
        summary.contains(
            "| **Total** | | **4** | **3** | **1** | **1** | **0** | **1** | **75.0%** |"
        ),
        "total row should use effective coverage:\n{summary}"
    );

    let _ = fs::remove_file(summary_path);
    Ok(())
}

#[test]
fn summary_counts_wrapper_coverage_as_done() -> miette::Result<()> {
    let summary_path = temp_summary_path("summary-wrapper-coverage");
    let impl_reports = vec![(
        "reqwest".to_string(),
        impl_report_for_crate(
            "reqwest",
            "1.0.0",
            vec![impl_entry(
                "reqwest::Client",
                ImplStatus::Missing,
                elicit_doc::TraitPrereqs::default(),
            )?],
        ),
    )];
    let mut wrapper_coverage = WrapperCoverageMap::new();
    wrapper_coverage.insert(
        "reqwest::Client".to_string(),
        vec![WrapperCoverage::new(
            "elicitation::ReqwestClientCoat".to_string(),
            true,
            all_traits_present()?,
        )],
    );

    let write_result = write_summary_md(
        &SummaryInputs::new(
            &impl_reports,
            &[],
            Some(&wrapper_coverage),
            &[],
            &[],
            &[],
            None,
        ),
        &summary_path,
    );
    assert!(
        write_result.is_ok(),
        "summary should write: {write_result:?}"
    );

    let summary_result = fs::read_to_string(&summary_path);
    assert!(
        summary_result.is_ok(),
        "summary should be readable: {summary_result:?}"
    );
    let summary = summary_result.unwrap_or_default();
    assert!(
        summary.contains("| `reqwest` | 1.0.0 | 1 | 1 | 0 | 0 | 0 | 0 | 100.0% |"),
        "summary should treat wrapper coverage as complete:\n{summary}"
    );

    let _ = fs::remove_file(summary_path);
    Ok(())
}
