//! Bundled patch seeding into project stores.

use std::fs;
use std::path::PathBuf;

use elicit_doc::{ProjectOptions, resolve_project};

#[test]
fn seed_bundled_patches_copies_missing_files_without_overwriting() {
    let store_home = tempfile::tempdir().expect("temp store home");
    let seed_root = store_home.path().join("_seeds");
    fs::create_dir_all(seed_root.join("seed-test/patches")).expect("seed dir");
    fs::write(
        seed_root.join("seed-test/patches/example.json"),
        r#"[{"path":"demo::Type","reason":"seeded"}]"#,
    )
    .expect("seed file");

    let options = ProjectOptions {
        project: Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
        store_home: Some(store_home.path().to_path_buf()),
        slug: Some("seed-test".to_string()),
        ..ProjectOptions::default()
    };
    let project = resolve_project(&options).expect("resolve project");

    let dest = project.coverage_patches_dir().join("example.json");
    assert!(dest.is_file(), "expected seeded patch at {}", dest.display());
    assert!(fs::read_to_string(&dest)
        .expect("read seeded patch")
        .contains("seeded"));

    fs::write(&dest, "[]").expect("user override");
    let second = project.seed_bundled_patches().expect("second seed");
    assert_eq!(second, 0);
    assert_eq!(fs::read_to_string(&dest).expect("unchanged override"), "[]");
}
