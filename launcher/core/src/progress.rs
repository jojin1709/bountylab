//! Local player progress: found bugs, revealed hints, points.
//!
//! Stored in `~/.bountylab/progress.json` (override the folder with the
//! `BOUNTYLAB_HOME` environment variable). Nothing is ever sent anywhere.
//! Only bug ids and point counts are stored — never the plain flags.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::LabError;
use crate::lab::Lab;

/// One found bug.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundBug {
    /// Points the bug was worth when found.
    pub points: u32,
    /// Unix timestamp (seconds) of the discovery.
    pub found_at: u64,
}

/// Progress for a single lab.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabProgress {
    /// Bug id → discovery record.
    #[serde(default)]
    pub found: BTreeMap<String, FoundBug>,
    /// How many hints (in lab.yml order) have been revealed.
    #[serde(default)]
    pub hints_revealed: usize,
    /// Solution was unlocked (all bugs found, or the player gave up).
    #[serde(default)]
    pub solution_unlocked: bool,
}

impl LabProgress {
    /// Total points earned in this lab.
    pub fn points(&self) -> u32 {
        self.found.values().map(|b| b.points).sum()
    }
}

/// The whole progress file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    /// Format version (currently 1).
    pub version: u32,
    /// Lab id → progress.
    #[serde(default)]
    pub labs: BTreeMap<String, LabProgress>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            version: 1,
            labs: BTreeMap::new(),
        }
    }
}

impl Progress {
    /// `~/.bountylab/progress.json` (or `$BOUNTYLAB_HOME/progress.json`).
    pub fn default_path() -> Result<PathBuf, LabError> {
        let home = match std::env::var("BOUNTYLAB_HOME") {
            Ok(home) if !home.trim().is_empty() => PathBuf::from(home),
            _ => home_dir()?,
        };
        Ok(home.join(".bountylab").join("progress.json"))
    }

    /// Load progress from `path`; a missing file is empty progress.
    pub fn load_from(path: &Path) -> Result<Self, LabError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(path).map_err(|source| LabError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        if text.trim().is_empty() {
            return Ok(Self::default());
        }
        serde_json::from_str(&text).map_err(|source| LabError::ProgressParse {
            path: path.to_path_buf(),
            source,
        })
    }

    /// Save atomically (write a temp file, then rename over the target).
    pub fn save_to(&self, path: &Path) -> Result<(), LabError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| LabError::ProgressSave {
                path: path.to_path_buf(),
                detail: source.to_string(),
            })?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|source| LabError::ProgressSave {
            path: path.to_path_buf(),
            detail: source.to_string(),
        })?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text + "\n").map_err(|source| LabError::ProgressSave {
            path: path.to_path_buf(),
            detail: source.to_string(),
        })?;
        // std::fs::rename replaces the target on Windows too.
        std::fs::rename(&tmp, path).map_err(|source| LabError::ProgressSave {
            path: path.to_path_buf(),
            detail: source.to_string(),
        })
    }

    /// Load, mutate and save under the cross-process lock, so the CLI and
    /// the desktop app never overwrite each other's changes.
    pub fn update_with<T>(
        path: &Path,
        mutate: impl FnOnce(&mut Progress) -> T,
    ) -> Result<T, LabError> {
        let _lock = ProgressLock::acquire(path, std::time::Duration::from_secs(3))?;
        let mut progress = Self::load_from(path)?;
        let result = mutate(&mut progress);
        progress.save_to(path)?;
        Ok(result)
    }

    /// Progress of one lab (empty when untouched).
    pub fn lab(&self, lab_id: &str) -> LabProgress {
        self.labs.get(lab_id).cloned().unwrap_or_default()
    }

    /// Mutable progress of one lab, created on demand.
    pub fn lab_mut(&mut self, lab_id: &str) -> &mut LabProgress {
        self.labs.entry(lab_id.to_string()).or_default()
    }

    /// Record a bug as found. Returns `false` when it was already found.
    pub fn mark_found(&mut self, lab_id: &str, bug_id: &str, points: u32) -> bool {
        let lab = self.lab_mut(lab_id);
        if lab.found.contains_key(bug_id) {
            return false;
        }
        lab.found.insert(
            bug_id.to_string(),
            FoundBug {
                points,
                found_at: unix_now(),
            },
        );
        true
    }

    /// Reveal the next hint of a lab. Returns `(index, total)` of the
    /// revealed hint, or `None` when every hint is already revealed.
    pub fn reveal_hint(&mut self, lab: &Lab) -> Option<(usize, usize)> {
        let total = lab.hints.len();
        let entry = self.lab_mut(&lab.id);
        if entry.hints_revealed >= total {
            return None;
        }
        entry.hints_revealed += 1;
        Some((entry.hints_revealed - 1, total))
    }

    /// Total points earned across every lab.
    pub fn total_points(&self) -> u32 {
        self.labs.values().map(LabProgress::points).sum()
    }

    /// True when every bug of the lab has been found.
    pub fn lab_complete(&self, lab: &Lab) -> bool {
        let progress = self.lab(&lab.id);
        lab.bugs
            .iter()
            .all(|bug| progress.found.contains_key(&bug.id))
    }

    /// Mark the lab's solution as unlocked (after completion or giving up).
    pub fn unlock_solution(&mut self, lab_id: &str) {
        self.lab_mut(lab_id).solution_unlocked = true;
    }
}

/// A cross-process lock for the progress file (a lock file created with
/// `create_new`). Dropping it removes the lock.
pub struct ProgressLock {
    path: PathBuf,
}

impl ProgressLock {
    /// Acquire `<progress>.lock`, retrying briefly. A lock older than 30 s
    /// is considered stale (a crashed process) and removed.
    pub fn acquire(progress_path: &Path, timeout: std::time::Duration) -> Result<Self, LabError> {
        let lock_path = progress_path.with_extension("json.lock");
        if let Some(parent) = lock_path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| LabError::ProgressSave {
                path: lock_path.clone(),
                detail: source.to_string(),
            })?;
        }
        let deadline = std::time::Instant::now() + timeout;
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock_path)
            {
                Ok(_) => return Ok(Self { path: lock_path }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let stale = std::fs::metadata(&lock_path)
                        .and_then(|meta| meta.modified())
                        .ok()
                        .and_then(|modified| modified.elapsed().ok())
                        .map(|age| age.as_secs() > 30)
                        .unwrap_or(false);
                    if stale {
                        let _ = std::fs::remove_file(&lock_path);
                        continue;
                    }
                    if std::time::Instant::now() >= deadline {
                        return Err(LabError::ProgressSave {
                            path: progress_path.to_path_buf(),
                            detail: "another BountyLab process holds the progress lock".to_string(),
                        });
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(e) => {
                    return Err(LabError::ProgressSave {
                        path: progress_path.to_path_buf(),
                        detail: e.to_string(),
                    });
                }
            }
        }
    }
}

impl Drop for ProgressLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// The user's home directory (`USERPROFILE` on Windows, `HOME` elsewhere).
pub fn home_dir() -> Result<PathBuf, LabError> {
    for var in ["USERPROFILE", "HOME"] {
        if let Ok(home) = std::env::var(var)
            && !home.trim().is_empty()
        {
            return Ok(PathBuf::from(home));
        }
    }
    Err(LabError::HomeNotFound)
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Lowercase sha256 hex of a string.
pub fn sha256_hex(input: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(input.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Normalize a submitted flag: trim surrounding whitespace.
pub fn normalize_flag(flag: &str) -> &str {
    flag.trim()
}

/// Find the bug whose `flag_hash` matches this flag (case-insensitive
/// hex comparison of the sha256 digest). `None` = wrong flag.
pub fn match_flag<'a>(lab: &'a Lab, flag: &str) -> Option<&'a crate::lab::Bug> {
    let digest = sha256_hex(normalize_flag(flag));
    lab.bugs
        .iter()
        .find(|bug| bug.flag_hash.eq_ignore_ascii_case(&digest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab() -> Lab {
        serde_yaml::from_str(&format!(
            "id: t\nname: T\ncompany: T Inc. (fictional)\ncategory: web\ndifficulty: easy\n\
             version: 1\nsummary: s\nscope: {{ in: [\"http://127.0.0.1:80\"] }}\n\
             hosts: [t.bountylab.local]\n\
             bugs:\n  - id: b1\n    title: one\n    severity: low\n    cwe: CWE-200\n    points: 10\n    flag_hash: \"{}\"\n\
             \x20 - id: b2\n    title: two\n    severity: high\n    cwe: CWE-639\n    points: 20\n    flag_hash: \"{}\"\n\
             hints:\n  - {{ bug: b1, text: hint one }}\n  - {{ bug: b2, text: hint two }}\n",
            sha256_hex("FLAG{one}"),
            sha256_hex("FLAG{two}")
        ))
        .expect("test lab")
    }

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            sha256_hex(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn flags_match_by_hash_only() {
        let lab = lab();
        assert_eq!(
            match_flag(&lab, "FLAG{one}").map(|b| b.id.as_str()),
            Some("b1")
        );
        assert_eq!(
            match_flag(&lab, "  FLAG{two}  ").map(|b| b.id.as_str()),
            Some("b2")
        );
        assert!(match_flag(&lab, "FLAG{wrong}").is_none());
        assert!(match_flag(&lab, "").is_none());
        // Uppercase flag_hash hex is accepted too.
        let mut upper = lab.clone();
        upper.bugs[0].flag_hash = upper.bugs[0].flag_hash.to_uppercase();
        assert!(match_flag(&upper, "FLAG{one}").is_some());
    }

    #[test]
    fn progress_roundtrip() {
        let dir = std::env::temp_dir().join(format!("bountylab-progress-{}", std::process::id()));
        let path = dir.join("progress.json");
        let _ = std::fs::remove_dir_all(&dir);

        let mut progress = Progress::load_from(&path).expect("missing file = empty");
        assert_eq!(progress, Progress::default());

        assert!(progress.mark_found("t", "b1", 10));
        assert!(!progress.mark_found("t", "b1", 10), "already found");
        progress.mark_found("t", "b2", 20);
        progress.save_to(&path).expect("save");

        let loaded = Progress::load_from(&path).expect("load");
        assert_eq!(loaded.lab("t").points(), 30);
        assert_eq!(loaded.total_points(), 30);
        assert!(loaded.lab_complete(&lab()));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hints_reveal_one_at_a_time() {
        let lab = lab();
        let mut progress = Progress::default();
        assert_eq!(progress.reveal_hint(&lab), Some((0, 2)));
        assert_eq!(progress.reveal_hint(&lab), Some((1, 2)));
        assert_eq!(progress.reveal_hint(&lab), None);
        assert_eq!(progress.lab("t").hints_revealed, 2);
        // Other labs are unaffected.
        assert_eq!(progress.lab("other").hints_revealed, 0);
    }

    #[test]
    fn unknown_fields_are_tolerated() {
        // Forward compatibility: a newer version may add fields.
        let json = r#"{"version":1,"labs":{"t":{"found":{},"hints_revealed":1,"solution_unlocked":false,"future_field":true}},"new_top":1}"#;
        let progress: Progress = serde_json::from_str(json).expect("unknown fields ignored");
        assert_eq!(progress.lab("t").hints_revealed, 1);
    }

    #[test]
    fn update_with_locks_and_merges() {
        let dir = std::env::temp_dir().join(format!("bountylab-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("progress.json");
        Progress::update_with(&path, |p| p.mark_found("t", "b1", 10)).expect("first");
        Progress::update_with(&path, |p| p.mark_found("t", "b2", 20)).expect("second");
        let loaded = Progress::load_from(&path).expect("load");
        assert_eq!(loaded.lab("t").points(), 30);
        // The lock file is gone afterwards.
        assert!(!path.with_extension("json.lock").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_held_lock_makes_the_second_acquire_time_out() {
        let dir = std::env::temp_dir().join(format!("bountylab-lock2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("progress.json");
        let held = ProgressLock::acquire(&path, std::time::Duration::from_secs(1)).expect("lock");
        let second = ProgressLock::acquire(&path, std::time::Duration::from_millis(200));
        assert!(second.is_err(), "the second acquire must time out");
        drop(held);
        assert!(ProgressLock::acquire(&path, std::time::Duration::from_secs(1)).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_progress_json_is_an_error() {
        let dir = std::env::temp_dir().join(format!("bountylab-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("progress.json");
        std::fs::write(&path, "{ not json").unwrap();
        assert!(Progress::load_from(&path).is_err());
        // A missing file, however, is fine.
        assert!(Progress::load_from(&dir.join("nope.json")).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
