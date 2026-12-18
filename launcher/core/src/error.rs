//! Error type for lab loading and validation.

use std::path::PathBuf;

/// Errors produced while finding, reading, or validating labs.
#[derive(Debug, thiserror::Error)]
pub enum LabError {
    /// No `labs` directory exists at or above `start`.
    #[error("no 'labs' directory found starting from {start}")]
    LabsDirNotFound { start: PathBuf },

    /// A file or directory could not be read.
    #[error("failed to read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },

    /// The lab file contains a plain `FLAG{...}` string. Only sha256
    /// hashes are allowed in `lab.yml`, hints, and the README.
    #[error(
        "{path} contains a plain flag (FLAG{{...}}); lab.yml may only store sha256 flag_hash values"
    )]
    PlainFlag { path: PathBuf },

    /// The lab file parsed but failed validation; all problems are listed.
    #[error("invalid lab file {path}:\n  - {problems}")]
    Invalid { path: PathBuf, problems: String },

    /// Two labs in the same folder declare the same id.
    #[error("duplicate lab id '{id}': {path} and {other} both use it")]
    DuplicateLabId {
        id: String,
        path: PathBuf,
        other: PathBuf,
    },
}

impl LabError {
    /// Build an [`LabError::Invalid`] from a list of problem messages.
    pub fn invalid(path: impl Into<PathBuf>, problems: Vec<String>) -> Self {
        Self::Invalid {
            path: path.into(),
            problems: problems.join("\n  - "),
        }
    }
}
