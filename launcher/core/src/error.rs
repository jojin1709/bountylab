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

    /// A lab with this id does not exist in the labs folder.
    #[error("lab '{id}' not found in {dir}")]
    LabNotFound { id: String, dir: PathBuf },

    /// The lab has no `docker-compose.yml`.
    #[error("compose file not found: {path}")]
    ComposeFileNotFound { path: PathBuf },

    /// The compose file could not be parsed (refused, fail closed).
    #[error("failed to parse compose file {path}: {source}")]
    ComposeParse {
        path: PathBuf,
        source: serde_yaml::Error,
    },

    /// The compose file publishes ports outside `127.0.0.1` or asks for
    /// dangerous container settings.
    #[error("refusing to start {path}: unsafe compose settings:\n  - {problems}")]
    UnsafeCompose { path: PathBuf, problems: String },

    /// The Docker engine is unreachable.
    #[error("Docker is not available: {0}")]
    DockerUnavailable(String),

    /// A `docker compose` invocation failed.
    #[error("docker compose failed (exit {code}): {stderr}")]
    ComposeFailed { code: i32, stderr: String },

    /// A `docker compose` invocation could not be launched at all.
    #[error("could not run docker compose: {0}")]
    ComposeLaunch(std::io::Error),

    /// The hosts file could not be read or written.
    #[error("failed to access the hosts file {path}: {source}")]
    HostsAccess {
        path: PathBuf,
        source: std::io::Error,
    },

    /// Administrator approval is required to edit the hosts file and the
    /// elevated write failed (UAC declined or the helper errored).
    #[error("administrator approval is required to edit {path}: {detail}")]
    ElevationFailed { path: PathBuf, detail: String },

    /// The progress file exists but is not valid JSON of the expected shape.
    #[error("failed to parse progress file {path}: {source}")]
    ProgressParse {
        path: PathBuf,
        source: serde_json::Error,
    },

    /// The progress file could not be written.
    #[error("failed to save progress to {path}: {detail}")]
    ProgressSave { path: PathBuf, detail: String },

    /// Neither `USERPROFILE` nor `HOME` is set.
    #[error("could not find the home directory (USERPROFILE/HOME are both unset)")]
    HomeNotFound,

    /// A per-lab runtime file (`~/.bountylab/run/<lab>/…`) could not be
    /// written or removed.
    #[error("failed to access the run directory {path}: {source}")]
    RunDir {
        path: PathBuf,
        source: std::io::Error,
    },

    /// The lab index is malformed or has an unsupported version.
    #[error("invalid lab index: {detail}")]
    IndexParse { detail: String },

    /// The index signature is malformed or does not match.
    #[error("lab index signature check failed: {detail}")]
    SignatureInvalid { detail: String },

    /// The index or an archive could not be downloaded.
    #[error("update download failed: {detail}")]
    UpdateFetch { detail: String },

    /// A downloaded lab archive is corrupt or unsafe.
    #[error("invalid lab archive: {detail}")]
    ArchiveInvalid { detail: String },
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
