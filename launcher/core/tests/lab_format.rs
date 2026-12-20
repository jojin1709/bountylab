//! Integration tests for parsing, validating, and loading `lab.yml` files.

use std::path::PathBuf;

use launcher_core::{LabError, find_labs_dir, load_all, load_one, scan_labs};

fn fixture(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(rel)
}

#[test]
fn parses_valid_lab() {
    let lab = load_one(&fixture("valid/lab.yml")).expect("valid lab should load");
    assert_eq!(lab.id, "samplelab");
    assert_eq!(lab.difficulty, launcher_core::Difficulty::Easy);
    assert_eq!(lab.bugs.len(), 1);
    assert_eq!(lab.hints.len(), 1);
    assert_eq!(lab.accounts.len(), 1);
    assert_eq!(lab.total_points(), 300);
    assert!(lab.validate().is_empty());
}

#[test]
fn rejects_missing_required_field() {
    let err = load_one(&fixture("invalid-missing-field/lab.yml")).unwrap_err();
    assert!(matches!(err, LabError::Invalid { .. }), "got: {err}");
    assert!(err.to_string().contains("missing field"), "got: {err}");
}

#[test]
fn rejects_duplicate_bug_ids() {
    let err = load_one(&fixture("invalid-duplicate-bugs/lab.yml")).unwrap_err();
    assert!(err.to_string().contains("duplicate bug id"), "got: {err}");
}

#[test]
fn rejects_plain_flags() {
    let err = load_one(&fixture("invalid-plain-flag/lab.yml")).unwrap_err();
    assert!(matches!(err, LabError::PlainFlag { .. }), "got: {err}");
}

#[test]
fn rejects_malformed_flag_hash() {
    let err = load_one(&fixture("invalid-bad-hash/lab.yml")).unwrap_err();
    assert!(err.to_string().contains("flag_hash"), "got: {err}");
}

#[test]
fn rejects_hint_pointing_at_unknown_bug() {
    let err = load_one(&fixture("invalid-hint-unknown-bug/lab.yml")).unwrap_err();
    assert!(
        err.to_string().contains("does not match any bug id"),
        "got: {err}"
    );
}

#[test]
fn rejects_unknown_fields() {
    let err = load_one(&fixture("invalid-unknown-field/lab.yml")).unwrap_err();
    assert!(err.to_string().contains("unknown field"), "got: {err}");
}

#[test]
fn load_all_skips_underscore_and_non_lab_dirs() {
    let labs = load_all(&fixture("load-root")).expect("load-root should load");
    let ids: Vec<&str> = labs.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(
        ids,
        ["alpha"],
        "only non-underscore dirs with lab.yml count"
    );
}

#[test]
fn load_all_skips_labs_whose_id_differs_from_the_folder() {
    let (labs, warnings) = scan_labs(&fixture("dup-root")).expect("scan works");
    assert!(labs.is_empty(), "both folders declare id 'dupe': {labs:?}");
    assert_eq!(
        warnings.len(),
        2,
        "one warning per skipped lab: {warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .all(|w| w.contains("must match the folder name")),
        "{warnings:?}"
    );
}

#[test]
fn finds_labs_dir_by_walking_up() {
    let start = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = find_labs_dir(&start).expect("repo root labs/ should be found");
    assert!(dir.ends_with("labs"), "got: {}", dir.display());
}

#[test]
fn template_lab_is_valid() {
    // labs/_template/lab.yml must always parse and validate, so authors can
    // copy it and only edit values.
    let template = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../labs/_template/lab.yml");
    let lab = load_one(&template).expect("labs/_template/lab.yml must stay valid");
    assert_eq!(lab.id, "my-lab");
    assert_eq!(lab.bugs.len(), 1);
    assert_eq!(lab.hints.len(), 1);
    assert!(lab.validate().is_empty());
}

#[test]
fn missing_labs_dir_errors() {
    let err = find_labs_dir(&std::env::temp_dir()).unwrap_err();
    assert!(
        matches!(err, LabError::LabsDirNotFound { .. }),
        "got: {err}"
    );
}
