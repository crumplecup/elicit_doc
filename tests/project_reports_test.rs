//! Actionable report listing (checklists and summaries).

use std::fs;
use std::path::PathBuf;

use elicit_doc::{ProjectOptions, actionable_report_paths, resolve_project};

#[test]
fn actionable_report_paths_includes_checklists_and_summaries_only() {
    let store_home = tempfile::tempdir().expect("temp store home");
    let store = store_home.path().join("demo");
    fs::create_dir_all(store.join("coverage")).expect("coverage dir");
    fs::create_dir_all(store.join("quality")).expect("quality dir");
    fs::write(store.join("coverage/bevy.checklist.md"), "# bevy").expect("checklist");
    fs::write(store.join("coverage/summary.md"), "# summary").expect("summary");
    fs::write(store.join("coverage/bevy.csv"), "a,b").expect("csv");
    fs::write(store.join("quality/panics-summary.md"), "# panics").expect("quality summary");
    fs::write(
        store.join("quality/tracing-instrument.checklist.md"),
        "# tracing",
    )
    .expect("quality checklist");

    let options = ProjectOptions {
        project: Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
        store_home: Some(store_home.path().to_path_buf()),
        slug: Some("demo".to_string()),
        coverage_dir: Some(store.join("coverage")),
        quality_dir: Some(store.join("quality")),
        ..ProjectOptions::default()
    };
    let project = resolve_project(&options).expect("resolve project");

    let paths = actionable_report_paths(&project, None).expect("list reports");
    assert!(paths.contains(&"coverage/bevy.checklist.md".to_string()));
    assert!(paths.contains(&"coverage/summary.md".to_string()));
    assert!(paths.contains(&"quality/panics-summary.md".to_string()));
    assert!(paths.contains(&"quality/tracing-instrument.checklist.md".to_string()));
    assert!(!paths.iter().any(|path| path.ends_with(".csv")));
    assert!(!paths.iter().any(|path| path.contains("cache/")));
}

#[test]
fn actionable_report_paths_respects_prefix() {
    let store_home = tempfile::tempdir().expect("temp store home");
    let store = store_home.path().join("demo");
    fs::create_dir_all(store.join("coverage")).expect("coverage dir");
    fs::create_dir_all(store.join("quality")).expect("quality dir");
    fs::write(store.join("coverage/summary.md"), "# coverage").expect("coverage summary");
    fs::write(store.join("quality/summary.md"), "# quality").expect("quality summary");

    let options = ProjectOptions {
        project: Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
        store_home: Some(store_home.path().to_path_buf()),
        slug: Some("demo".to_string()),
        coverage_dir: Some(store.join("coverage")),
        quality_dir: Some(store.join("quality")),
        ..ProjectOptions::default()
    };
    let project = resolve_project(&options).expect("resolve project");

    let paths =
        actionable_report_paths(&project, Some("quality".as_ref())).expect("quality prefix");
    assert_eq!(paths, vec!["quality/summary.md".to_string()]);
}
