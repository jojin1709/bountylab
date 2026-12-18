//! `bountylab update`: fetch the signed lab index, verify its minisign
//! signature, then download only new or changed labs.
//!
//! Trust chain: the embedded public key (compiled in) verifies
//! `index.json.minisig` over the exact index bytes; the index's per-lab
//! sha256 verifies each archive; extraction refuses any archive entry
//! that could escape the lab folder (no absolute paths, no `..`, no
//! links/devices).

use std::path::{Component, Path, PathBuf};

use crate::error::LabError;
use crate::index::{Index, LabEntry, verify_signature};

/// Where `bountylab update` looks by default: the latest GitHub release
/// of this repository.
pub const DEFAULT_INDEX_URL: &str =
    "https://github.com/jojin1709/bountylab/releases/latest/download/index.json";

/// What an update run did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateReport {
    /// Labs downloaded and replaced.
    pub updated: Vec<String>,
    /// Labs already at the published version.
    pub unchanged: Vec<String>,
}

async fn get_text(
    client: &reqwest::Client,
    url: &str,
    token: Option<&str>,
) -> Result<String, LabError> {
    let request = authorized(client.get(url), url, token);
    let response = request.send().await.map_err(|e| LabError::UpdateFetch {
        detail: format!("{url}: {e}"),
    })?;
    if !response.status().is_success() {
        return Err(LabError::UpdateFetch {
            detail: format!("{url}: HTTP {}", response.status()),
        });
    }
    response.text().await.map_err(|e| LabError::UpdateFetch {
        detail: format!("{url}: {e}"),
    })
}

async fn get_bytes(
    client: &reqwest::Client,
    url: &str,
    token: Option<&str>,
) -> Result<Vec<u8>, LabError> {
    let request = authorized(client.get(url), url, token);
    let response = request.send().await.map_err(|e| LabError::UpdateFetch {
        detail: format!("{url}: {e}"),
    })?;
    if !response.status().is_success() {
        return Err(LabError::UpdateFetch {
            detail: format!("{url}: HTTP {}", response.status()),
        });
    }
    let bytes = response.bytes().await.map_err(|e| LabError::UpdateFetch {
        detail: format!("{url}: {e}"),
    })?;
    Ok(bytes.to_vec())
}

/// Attach a bearer token only for GitHub URLs (never for third-party hosts).
fn authorized(
    request: reqwest::RequestBuilder,
    url: &str,
    token: Option<&str>,
) -> reqwest::RequestBuilder {
    match token {
        Some(token) if url.starts_with("https://github.com/") => request.bearer_auth(token),
        _ => request,
    }
}

/// The version of an installed lab, if it exists and parses.
fn installed_version(lab_dir: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(lab_dir.join("lab.yml")).ok()?;
    let lab: crate::lab::Lab = serde_yaml::from_str(&text).ok()?;
    Some(lab.version)
}

/// Fetch, verify and apply the index at `index_url` into `labs_dir`.
pub async fn fetch_update(
    index_url: &str,
    labs_dir: &Path,
    force: bool,
) -> Result<UpdateReport, LabError> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("bountylab/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| LabError::UpdateFetch {
            detail: format!("could not create HTTP client: {e}"),
        })?;

    // 1. Download the index and its detached signature. A token is only
    //    needed when the release lives in a private repository.
    let token = std::env::var("BOUNTYLAB_UPDATE_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());
    let token = token.as_deref().map(str::trim);
    let index_text = get_text(&client, index_url, token).await?;
    let signature_text = get_text(&client, &format!("{index_url}.minisig"), token).await?;

    // 2. Verify the signature over the exact bytes before parsing.
    verify_signature(&index_text, &signature_text)?;
    let index = Index::parse(&index_text)?;

    // 3. Download only new or changed labs.
    let mut report = UpdateReport::default();
    for entry in &index.labs {
        let lab_dir = labs_dir.join(&entry.id);
        if !force && installed_version(&lab_dir).is_some_and(|v| v >= entry.version) {
            report.unchanged.push(entry.id.clone());
            continue;
        }
        install_lab(&client, entry, labs_dir, token).await?;
        report.updated.push(entry.id.clone());
    }
    Ok(report)
}

async fn install_lab(
    client: &reqwest::Client,
    entry: &LabEntry,
    labs_dir: &Path,
    token: Option<&str>,
) -> Result<(), LabError> {
    let bytes = get_bytes(client, &entry.archive_url, token).await?;
    let digest = sha256_hex_bytes(&bytes);
    if !digest.eq_ignore_ascii_case(&entry.archive_sha256) {
        return Err(LabError::ArchiveInvalid {
            detail: format!(
                "'{}': sha256 mismatch (index {}, download {digest})",
                entry.id, entry.archive_sha256
            ),
        });
    }

    // Extract into a hidden staging folder (skipped by the loader), then
    // swap it in only after a full, safe extraction.
    let staging = labs_dir.join(format!(".{}-staging", entry.id));
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| LabError::ArchiveInvalid {
            detail: format!("could not clear staging folder {}: {e}", staging.display()),
        })?;
    }
    extract_tar_gz(&bytes, &staging)?;

    // The archive must contain a real lab.
    let lab_yml = staging.join("lab.yml");
    if !lab_yml.is_file() {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(LabError::ArchiveInvalid {
            detail: format!("'{}': archive has no lab.yml at its root", entry.id),
        });
    }

    let target = labs_dir.join(&entry.id);
    if target.exists() {
        std::fs::remove_dir_all(&target).map_err(|e| LabError::ArchiveInvalid {
            detail: format!("could not replace {}: {e}", target.display()),
        })?;
    }
    std::fs::rename(&staging, &target).map_err(|e| LabError::ArchiveInvalid {
        detail: format!("could not move staged lab into place: {e}"),
    })?;
    Ok(())
}

fn archive_err(e: impl std::fmt::Display) -> LabError {
    LabError::ArchiveInvalid {
        detail: e.to_string(),
    }
}

/// Join an archive entry path under `dest`, refusing anything that could
/// escape it (absolute paths, drive prefixes, `..`). Plain `.` components
/// (`./lab.yml`, produced by `tar -C dir .`) are harmless and skipped.
fn safe_join(dest: &Path, entry: &Path) -> Option<PathBuf> {
    if entry.as_os_str().is_empty() {
        return None;
    }
    let mut out = dest.to_path_buf();
    let mut pushed = false;
    for component in entry.components() {
        match component {
            Component::Normal(part) => {
                out.push(part);
                pushed = true;
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) | Component::ParentDir => return None,
        }
    }
    pushed.then_some(out)
}

/// Extract a tar.gz archive, only regular files and directories, and
/// only inside `dest`.
pub fn extract_tar_gz(bytes: &[u8], dest: &Path) -> Result<(), LabError> {
    let decoder = flate2::read::GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive.entries().map_err(archive_err)?;
    for entry in entries {
        let mut entry = entry.map_err(archive_err)?;
        let path = entry.path().map_err(archive_err)?.into_owned();
        let out = match safe_join(dest, &path) {
            Some(out) => out,
            // `tar -C dir .` starts with a `./` root entry: harmless, skip.
            None if path.components().all(|c| matches!(c, Component::CurDir)) => {
                std::fs::create_dir_all(dest).map_err(archive_err)?;
                continue;
            }
            None => {
                return Err(LabError::ArchiveInvalid {
                    detail: format!(
                        "refusing archive entry {path:?} (path escapes the lab folder)"
                    ),
                });
            }
        };
        let kind = entry.header().entry_type();
        if kind.is_dir() {
            std::fs::create_dir_all(&out).map_err(archive_err)?;
        } else if kind.is_file() {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).map_err(archive_err)?;
            }
            entry.unpack(&out).map_err(archive_err)?;
        }
        // Links, devices and other special entries are skipped.
    }
    Ok(())
}

/// Lowercase sha256 hex of arbitrary bytes.
pub fn sha256_hex_bytes(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_bytes_known_vector() {
        assert_eq!(
            sha256_hex_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn safe_join_refuses_escapes() {
        let dest = Path::new("C:/labs/paynest");
        assert_eq!(
            safe_join(dest, Path::new("src/api/server.js")),
            Some(dest.join("src").join("api").join("server.js"))
        );
        assert_eq!(
            safe_join(dest, Path::new("lab.yml")),
            Some(dest.join("lab.yml"))
        );
        assert_eq!(safe_join(dest, Path::new("../evil.txt")), None);
        assert_eq!(safe_join(dest, Path::new("a/../../evil.txt")), None);
        assert_eq!(safe_join(dest, Path::new("")), None);
        assert_eq!(safe_join(dest, Path::new(".")), None);
        // `tar -C dir .` archives start entries with `./` — allowed.
        assert_eq!(
            safe_join(dest, Path::new("./lab.yml")),
            Some(dest.join("lab.yml"))
        );
        assert_eq!(
            safe_join(dest, Path::new("./src/./api/server.js")),
            Some(dest.join("src").join("api").join("server.js"))
        );
        assert_eq!(safe_join(dest, Path::new("./../evil.txt")), None);
        if cfg!(windows) {
            assert_eq!(
                safe_join(dest, Path::new("C:/Windows/System32/evil.dll")),
                None
            );
            assert_eq!(
                safe_join(dest, Path::new("\\\\server\\share\\evil.txt")),
                None
            );
        } else {
            assert_eq!(safe_join(dest, Path::new("/etc/passwd")), None);
        }
    }

    /// Build a tar.gz in memory from `(path, contents)` pairs.
    fn archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for (path, data) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder
                .append_data(&mut header, path, *data)
                .unwrap_or_else(|e| panic!("append {path}: {e}"));
        }
        let tar = builder.into_inner().unwrap();
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut encoder, &tar).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn extracts_a_valid_archive() {
        let dir = std::env::temp_dir().join(format!("bountylab-extract-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bytes = archive(&[
            ("lab.yml", b"id: t\n"),
            ("src/api/server.js", b"console.log(1)\n"),
        ]);
        extract_tar_gz(&bytes, &dir).expect("valid archive extracts");
        assert_eq!(
            std::fs::read_to_string(dir.join("src/api/server.js")).unwrap(),
            "console.log(1)\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn accepts_the_root_entry_of_dot_archives() {
        let dir = std::env::temp_dir().join(format!("bountylab-root-{}", std::process::id()));
        let src = std::env::temp_dir().join(format!("bountylab-root-src-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&src);
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("lab.yml"), b"id: t\n").unwrap();

        // Mirror `tar -C labs/<id> .`: a "./" root entry plus "./file".
        let mut builder = tar::Builder::new(Vec::new());
        builder.append_dir("./", &src).unwrap();
        builder.append_dir_all("./", &src).unwrap();
        let tar = builder.into_inner().unwrap();
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut encoder, &tar).unwrap();
        let bytes = encoder.finish().unwrap();

        extract_tar_gz(&bytes, &dir).expect("dot archives extract");
        assert!(dir.join("lab.yml").is_file());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&src);
    }

    #[test]
    fn rejects_corrupt_archives() {
        let dir = std::env::temp_dir().join(format!("bountylab-corrupt-{}", std::process::id()));
        assert!(extract_tar_gz(b"not gzip at all", &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
