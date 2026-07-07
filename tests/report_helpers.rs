//! Shared helpers for report regression tests.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use elicit_doc::{
    ImplCoverageEntry, ImplCoverageEntryBuilder, ImplCoverageReport, ImplStatus, ItemKind,
    TestStatus, TraitPrereqs, TraitPrereqsBuilder, TypeFeatureProbe, TypeFeatureProbeBuilder,
    impl_coverage_report_from_entries,
};

pub fn temp_output_path(test_name: &str, suffix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("elicit_doc-{test_name}-{nanos}.{suffix}"))
}

pub fn build_trait_prereqs(
    configure: impl FnOnce(&mut TraitPrereqsBuilder),
) -> miette::Result<TraitPrereqs> {
    let mut builder = TraitPrereqsBuilder::default();
    configure(&mut builder);
    builder
        .build()
        .map_err(|err| miette::miette!("valid TraitPrereqs: {err}"))
}

pub fn build_type_feature_probe(
    configure: impl FnOnce(&mut TypeFeatureProbeBuilder),
) -> miette::Result<TypeFeatureProbe> {
    let mut builder = TypeFeatureProbeBuilder::default();
    configure(&mut builder);
    builder
        .build()
        .map_err(|err| miette::miette!("valid TypeFeatureProbe: {err}"))
}

pub fn impl_entry(
    type_path: &str,
    elicit_impl: ImplStatus,
    prereqs: TraitPrereqs,
) -> miette::Result<ImplCoverageEntry> {
    impl_entry_with_params(type_path, elicit_impl, prereqs, &[], &[])
}

pub fn impl_entry_with_params(
    type_path: &str,
    elicit_impl: ImplStatus,
    prereqs: TraitPrereqs,
    lifetime_params: &[&str],
    type_params: &[&str],
) -> miette::Result<ImplCoverageEntry> {
    ImplCoverageEntryBuilder::default()
        .type_path(type_path.to_string())
        .type_kind(ItemKind::Struct)
        .is_generic(!lifetime_params.is_empty() || !type_params.is_empty())
        .lifetime_params(
            lifetime_params
                .iter()
                .map(|s| (*s).to_string())
                .collect::<Vec<_>>(),
        )
        .type_params(
            type_params
                .iter()
                .map(|s| (*s).to_string())
                .collect::<Vec<_>>(),
        )
        .elicit_impl(elicit_impl)
        .proof_test(TestStatus::Missing)
        .composition_test(TestStatus::Missing)
        .prereqs(prereqs)
        .notes(String::new())
        .build()
        .map_err(|err| miette::miette!("valid ImplCoverageEntry: {err}"))
}

pub fn build_impl_coverage_entry(
    configure: impl FnOnce(&mut ImplCoverageEntryBuilder) -> miette::Result<()>,
) -> miette::Result<ImplCoverageEntry> {
    let mut builder = ImplCoverageEntryBuilder::default();
    configure(&mut builder)?;
    builder
        .build()
        .map_err(|err| miette::miette!("valid ImplCoverageEntry: {err}"))
}

pub fn impl_report(entries: Vec<ImplCoverageEntry>) -> ImplCoverageReport {
    impl_coverage_report_from_entries("demo".to_string(), "0.1.0".to_string(), entries)
}

pub fn impl_report_for_crate(
    source_crate: &str,
    source_version: &str,
    entries: Vec<ImplCoverageEntry>,
) -> ImplCoverageReport {
    impl_coverage_report_from_entries(
        source_crate.to_string(),
        source_version.to_string(),
        entries,
    )
}

pub fn all_traits_present() -> miette::Result<TraitPrereqs> {
    build_trait_prereqs(|builder| {
        builder.serialize(true);
        builder.deserialize(true);
        builder.json_schema(true);
        builder.elicitation_trait(true);
        builder.elicit_introspect(true);
        builder.elicit_spec(true);
        builder.elicit_prompt_tree(true);
        builder.to_code_literal(true);
    })
}

pub fn no_traits_present() -> TraitPrereqs {
    TraitPrereqs::default()
}

/// Return markdown section headings in document order.
pub fn markdown_section_headings(markdown: &str) -> Vec<String> {
    markdown
        .lines()
        .filter_map(|line| line.strip_prefix("## ").map(str::to_string))
        .collect()
}

/// Assert `needle` appears exactly `count` times in `haystack`.
pub fn assert_occurrences(haystack: &str, needle: &str, count: usize) {
    let actual = haystack.matches(needle).count();
    assert_eq!(
        actual, count,
        "expected {count} occurrences of `{needle}`; got {actual}\n---\n{haystack}"
    );
}
