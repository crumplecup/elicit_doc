//! Shared helpers for report regression tests.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use elicit_doc::{
    ImplCoverageEntry, ImplCoverageReport, ImplStatus, ItemKind, TestStatus, TraitPrereqs,
};

pub fn temp_output_path(test_name: &str, suffix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("elicit_doc-{test_name}-{nanos}.{suffix}"))
}

pub fn impl_entry(
    type_path: &str,
    elicit_impl: ImplStatus,
    prereqs: TraitPrereqs,
) -> ImplCoverageEntry {
    impl_entry_with_params(type_path, elicit_impl, prereqs, &[], &[])
}

pub fn impl_entry_with_params(
    type_path: &str,
    elicit_impl: ImplStatus,
    prereqs: TraitPrereqs,
    lifetime_params: &[&str],
    type_params: &[&str],
) -> ImplCoverageEntry {
    ImplCoverageEntry {
        type_path: type_path.to_string(),
        type_kind: ItemKind::Struct,
        is_generic: !lifetime_params.is_empty() || !type_params.is_empty(),
        lifetime_params: lifetime_params.iter().map(|s| (*s).to_string()).collect(),
        type_params: type_params.iter().map(|s| (*s).to_string()).collect(),
        elicit_impl,
        proof_test: TestStatus::Missing,
        composition_test: TestStatus::Missing,
        prereqs,
        notes: String::new(),
    }
}

pub fn impl_report(entries: Vec<ImplCoverageEntry>) -> ImplCoverageReport {
    let missing_impl_count = entries
        .iter()
        .filter(|e| matches!(e.elicit_impl, ImplStatus::Missing))
        .count();
    let total = entries.len();
    ImplCoverageReport {
        source_crate: "demo".to_string(),
        source_version: "0.1.0".to_string(),
        entries,
        complete_count: total - missing_impl_count,
        missing_impl_count,
        missing_test_count: total,
        flagged_concrete_count: 0,
    }
}

pub fn all_traits_present() -> TraitPrereqs {
    TraitPrereqs {
        serialize: true,
        deserialize: true,
        json_schema: true,
        elicitation_trait: true,
        elicit_introspect: true,
        elicit_spec: true,
        elicit_prompt_tree: true,
        to_code_literal: true,
    }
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
