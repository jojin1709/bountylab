//! Per-lab runtime files under `~/.bountylab/run/<lab-id>/`.
//!
//! `compose.json` there is the *rendered* compose file (what Docker will
//! actually read). The launcher runs it with `--project-directory` set to
//! the lab folder, so relative build paths keep working, and deletes it on
//! stop/reset.

use std::path::{Path, PathBuf};

use crate::compose;
use crate::error::LabError;
use crate::lab::Lab;
use crate::progress;

/// Name of the rendered compose file.
pub const RENDERED_FILE: &str = "compose.json";

/// Root for per-lab runtime files (`~/.bountylab/run`).
pub fn run_root() -> Result<PathBuf, LabError> {
    Ok(progress::home_dir()?.join(".bountylab").join("run"))
}

/// Folder holding a lab's runtime files.
pub fn run_dir(lab_id: &str) -> Result<PathBuf, LabError> {
    Ok(run_dir_at(&run_root()?, lab_id))
}

fn run_dir_at(root: &Path, lab_id: &str) -> PathBuf {
    root.join(lab_id)
}

/// Validate the lab's compose file and save the rendered JSON Docker will
/// run. Returns the path of the rendered file.
pub fn prepare_compose(lab: &Lab, lab_dir: &Path) -> Result<PathBuf, LabError> {
    prepare_compose_at(lab, lab_dir, &run_root()?)
}

/// Same as [`prepare_compose`] with an explicit run root (tests).
pub fn prepare_compose_at(lab: &Lab, lab_dir: &Path, root: &Path) -> Result<PathBuf, LabError> {
    prepare_compose_path(&lab_dir.join("docker-compose.yml"), &lab.id, lab_dir, root)
}

/// Render, validate and save any compose file (used by labs and by the
/// shared proxy). `run_id` names its folder under the run root.
pub fn prepare_compose_path(
    compose_file: &Path,
    run_id: &str,
    project_dir: &Path,
    root: &Path,
) -> Result<PathBuf, LabError> {
    let project = crate::docker::project_name(run_id);
    let rendered = compose::check_and_render_with(compose_file, Some(&project))?;

    // Always overwrite the run folder (no stale files survive).
    let dir = run_dir_at(root, run_id);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|source| LabError::RunDir {
            path: dir.clone(),
            source,
        })?;
    }
    std::fs::create_dir_all(&dir).map_err(|source| LabError::RunDir {
        path: dir.clone(),
        source,
    })?;
    let file = dir.join(RENDERED_FILE);
    std::fs::write(&file, &rendered).map_err(|source| LabError::RunDir {
        path: file.clone(),
        source,
    })?;

    // Re-read exactly what will be executed and validate those bytes.
    verify_saved(&file, &rendered, project_dir)?;
    Ok(file)
}

/// Re-check the saved rendered file right before it is used: it must be
/// byte-identical to what was validated, and still pass the policy.
pub fn verify_saved(file: &Path, expected: &str, lab_dir: &Path) -> Result<(), LabError> {
    let saved = std::fs::read_to_string(file).map_err(|source| LabError::RunDir {
        path: file.to_path_buf(),
        source,
    })?;
    if saved != expected {
        return Err(LabError::UnsafeCompose {
            path: file.to_path_buf(),
            problems: "the saved compose file changed after validation - refusing to run it"
                .to_string(),
        });
    }
    let problems = compose::policy_problems_json(&saved, lab_dir).map_err(|detail| {
        LabError::UnsafeCompose {
            path: file.to_path_buf(),
            problems: detail,
        }
    })?;
    if problems.is_empty() {
        Ok(())
    } else {
        Err(LabError::UnsafeCompose {
            path: file.to_path_buf(),
            problems: problems.join("\n  - "),
        })
    }
}

/// Remove a lab's runtime files (on stop/reset).
pub fn clear(lab_id: &str) -> Result<(), LabError> {
    clear_at(lab_id, &run_root()?)
}

/// Same as [`clear`] with an explicit run root (tests).
pub fn clear_at(lab_id: &str, root: &Path) -> Result<(), LabError> {
    let dir = run_dir_at(root, lab_id);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|source| LabError::RunDir { path: dir, source })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn docker_compose_available() -> bool {
        std::process::Command::new("docker")
            .args(["compose", "version"])
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    #[test]
    fn run_dir_is_under_the_run_root() {
        let root = Path::new("C:/Users/x/.bountylab/run");
        assert_eq!(run_dir_at(root, "paynest"), root.join("paynest"));
    }

    #[test]
    fn tampered_rendered_file_is_refused() {
        let dir = std::env::temp_dir().join(format!("bountylab-tamper-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let file = dir.join("compose.json");
        std::fs::write(&file, r#"{"services":{"web":{"privileged":true}}}"#).expect("write");

        // Differs from what was validated -> refused.
        assert!(verify_saved(&file, "{}", &dir).is_err());

        // Even with matching bytes, the policy runs on the saved content.
        let saved = std::fs::read_to_string(&file).expect("read");
        let error = verify_saved(&file, &saved, &dir).expect_err("privileged must be refused");
        assert!(error.to_string().contains("privileged"), "{error}");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rendered_compose_is_saved_and_cleared() {
        if !docker_compose_available() {
            eprintln!("docker compose not available, skipping");
            return;
        }
        let root = std::env::temp_dir().join(format!("bountylab-run-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);

        let labs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../labs");
        let lab_dir = labs.join("hello");
        if !lab_dir.join("lab.yml").exists() {
            return;
        }
        let lab = crate::loader::load_one(&lab_dir.join("lab.yml")).expect("hello lab");

        let file = prepare_compose_at(&lab, &lab_dir, &root).expect("render hello");
        assert!(file.exists(), "{}", file.display());
        let text = std::fs::read_to_string(&file).expect("read rendered");
        assert!(text.contains("\"services\""), "{text}");
        assert!(text.contains("hashicorp/http-echo"), "{text}");

        clear_at(&lab.id, &root).expect("clear");
        assert!(!file.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
