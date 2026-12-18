//! Locates and loads labs from a `labs/` directory.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::LabError;
use crate::lab::Lab;

/// Walks up from `start` looking for a directory named `labs`.
pub fn find_labs_dir(start: &Path) -> Result<PathBuf, LabError> {
    let mut current = start;
    loop {
        let candidate = current.join("labs");
        if candidate.is_dir() {
            return Ok(candidate);
        }
        match current.parent() {
            Some(parent) => current = parent,
            None => {
                return Err(LabError::LabsDirNotFound {
                    start: start.to_path_buf(),
                });
            }
        }
    }
}

/// Loads every lab in `labs_dir`.
///
/// * Directories starting with `_` or `.` are skipped (e.g. `_template`).
/// * Directories without a `lab.yml` are skipped.
/// * Labs are returned sorted by id.
/// * Fails on the first invalid lab or on duplicate lab ids.
pub fn load_all(labs_dir: &Path) -> Result<Vec<Lab>, LabError> {
    Ok(load_all_with_dirs(labs_dir)?
        .into_iter()
        .map(|(lab, _dir)| lab)
        .collect())
}

/// Like [`load_all`], but also returns the folder each lab lives in.
pub fn load_all_with_dirs(labs_dir: &Path) -> Result<Vec<(Lab, PathBuf)>, LabError> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(labs_dir)
        .map_err(|source| LabError::Read {
            path: labs_dir.to_path_buf(),
            source,
        })?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter(|path| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            !name.starts_with('_') && !name.starts_with('.')
        })
        .filter(|path| path.join("lab.yml").is_file())
        .collect();
    dirs.sort();

    let mut labs: Vec<(Lab, PathBuf)> = Vec::new();
    let mut seen: Vec<(String, PathBuf)> = Vec::new();
    for dir in dirs {
        let path = dir.join("lab.yml");
        let lab = load_one(&path)?;
        if let Some((_, other_path)) = seen.iter().find(|(id, _)| *id == lab.id) {
            return Err(LabError::DuplicateLabId {
                id: lab.id.clone(),
                path: other_path.clone(),
                other: path,
            });
        }
        seen.push((lab.id.clone(), path));
        labs.push((lab, dir));
    }
    labs.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    Ok(labs)
}

/// Loads one lab by id, returning the lab and its folder.
pub fn find_lab(labs_dir: &Path, id: &str) -> Result<(Lab, PathBuf), LabError> {
    load_all_with_dirs(labs_dir)?
        .into_iter()
        .find(|(lab, _dir)| lab.id == id)
        .ok_or_else(|| LabError::LabNotFound {
            id: id.to_string(),
            dir: labs_dir.to_path_buf(),
        })
}

/// Parses and validates a single `lab.yml` file.
pub fn load_one(path: &Path) -> Result<Lab, LabError> {
    let raw = fs::read_to_string(path).map_err(|source| LabError::Read {
        path: path.to_path_buf(),
        source,
    })?;

    // Plain flags are forbidden anywhere in lab.yml (rule from AGENTS.md §4).
    if raw.contains("FLAG{") {
        return Err(LabError::PlainFlag {
            path: path.to_path_buf(),
        });
    }

    let lab: Lab =
        serde_yaml::from_str(&raw).map_err(|e| LabError::invalid(path, vec![format!("{e}")]))?;

    let problems = lab.validate();
    if !problems.is_empty() {
        return Err(LabError::invalid(path, problems));
    }
    Ok(lab)
}
