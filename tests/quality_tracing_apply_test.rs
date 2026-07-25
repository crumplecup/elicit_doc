mod support;

use std::fs;
use std::path::Path;

use elicit_doc::{
    parse_tracing_instrument_checklist_text, run_quality_tracing_apply,
};

#[test]
fn parse_tracing_checklist_groups_by_crate_section() {
    let body = fs::read_to_string("tests/fixtures/quality/apply_checklist.md")
        .expect("read apply checklist fixture");
    let gaps = parse_tracing_instrument_checklist_text(&body);
    assert_eq!(gaps.len(), 2);
    assert_eq!(gaps[0].crate_name(), "fixture_crate");
    assert_eq!(gaps[0].qualified_name(), "apply_target::missing");
    assert_eq!(gaps[0].rel_path(), Path::new("src/lib.rs"));
    assert_eq!(*gaps[0].line(), 1);
}

#[test]
fn apply_inserts_instrument_from_checklist() -> miette::Result<()> {
    let temp = support::tempdir()?;
    let elicitation = temp.path().join("elicitation");
    let crate_root = elicitation.join("fixture_crate");
    let src_root = crate_root.join("src");
    support::io(fs::create_dir_all(&src_root))?;
    support::io(fs::copy(
        "tests/fixtures/quality/apply_target/src/lib.rs",
        src_root.join("lib.rs"),
    ))?;

    let own_root = temp.path().join("elicit_doc");
    support::io(fs::create_dir_all(&own_root))?;
    let checklist = own_root.join("tracing-instrument.checklist.md");
    support::io(fs::copy("tests/fixtures/quality/apply_checklist.md", &checklist))?;

    support::io(fs::write(
        crate_root.join("Cargo.toml"),
        "[package]\nname = \"fixture_crate\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    ))?;
    support::io(fs::write(
        elicitation.join("Cargo.toml"),
        "[workspace]\nmembers = [\"fixture_crate\"]\nresolver = \"2\"\n",
    ))?;

    let summary = support::library(run_quality_tracing_apply(
        &own_root,
        &elicitation,
        &checklist,
        Some("fixture_crate"),
        false,
    ))?;
    assert_eq!(*summary.changed_functions(), 2);
    assert_eq!(*summary.changed_files(), 1);

    let updated = support::read_to_string(src_root.join("lib.rs"))?;
    assert!(updated.contains("#[instrument(skip(path, report))]"));
    assert!(updated.contains("#[instrument(skip(path))]"));
    assert!(updated.contains("use tracing::instrument;"));
    Ok(())
}
