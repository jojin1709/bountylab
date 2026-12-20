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

/// Where `bountylab update` looks by default: the rolling lab release of
/// this repository. (Not `releases/latest`, which is the newest app
/// release and does not carry the lab index.)
pub const DEFAULT_INDEX_URL: &str =
    "https://github.com/jojin1709/bountylab/releases/download/labs-latest/index.json";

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
    let status = response.status();
    if !status.is_success() {
        let detail = if status.as_u16() == 403 || status.as_u16() == 429 {
            format!(
                "{url}: HTTP {status} (GitHub API rate limit) - try again later, or set BOUNTYLAB_UPDATE_TOKEN / GH_TOKEN"
            )
        } else {
            format!("{url}: HTTP {status}")
        };
        return Err(LabError::UpdateFetch { detail });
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
    let mut response = request.send().await.map_err(|e| LabError::UpdateFetch {
        detail: format!("{url}: {e}"),
    })?;
    if !response.status().is_success() {
        return Err(LabError::UpdateFetch {
            detail: format!("{url}: HTTP {}", response.status()),
        });
    }
    if let Some(length) = response.content_length()
        && length > MAX_DOWNLOAD_BYTES
    {
        return Err(LabError::ArchiveInvalid {
            detail: format!("download is {length} bytes (max {MAX_DOWNLOAD_BYTES})"),
        });
    }
    // Stream the body and abort as soon as the cap is exceeded.
    let mut data: Vec<u8> = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| LabError::UpdateFetch {
        detail: format!("{url}: {e}"),
    })? {
        if data.len() as u64 + chunk.len() as u64 > MAX_DOWNLOAD_BYTES {
            return Err(LabError::ArchiveInvalid {
                detail: format!("download exceeds the {MAX_DOWNLOAD_BYTES}-byte limit"),
            });
        }
        data.extend_from_slice(&chunk);
    }
    Ok(data)
}

/// Attach a bearer token only for GitHub URLs (never for third-party hosts).
fn authorized(
    request: reqwest::RequestBuilder,
    url: &str,
    token: Option<&str>,
) -> reqwest::RequestBuilder {
    match token {
        Some(token)
            if url.starts_with("https://github.com/")
                || url.starts_with("https://api.github.com/") =>
        {
            request.bearer_auth(token)
        }
        _ => request,
    }
}

/// Where the latest launcher release is announced (GitHub REST API).
pub const RELEASES_API: &str = "https://api.github.com/repos/jojin1709/bountylab/releases/latest";

/// The latest published launcher release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatestRelease {
    /// Tag name, e.g. `v0.1.2`.
    pub tag: String,
    /// Release page URL.
    pub url: String,
    /// ISO-8601 publish timestamp.
    pub published_at: String,
}

/// Ask GitHub for the latest launcher release (used by the app's update
/// check). Set `BOUNTYLAB_UPDATE_TOKEN` when API rate limits bite.
pub async fn check_latest_release() -> Result<LatestRelease, LabError> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("bountylab/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| LabError::UpdateFetch {
            detail: format!("could not create HTTP client: {e}"),
        })?;
    let token = ["BOUNTYLAB_UPDATE_TOKEN", "GH_TOKEN", "GITHUB_TOKEN"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|t| !t.trim().is_empty());
    let token = token.as_deref().map(str::trim);
    let text = get_text(&client, RELEASES_API, token).await?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| LabError::UpdateFetch {
            detail: format!("unreadable release response: {e}"),
        })?;
    let field = |name: &str| {
        value
            .get(name)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    Ok(LatestRelease {
        tag: field("tag_name"),
        url: field("html_url"),
        published_at: field("published_at"),
    })
}

/// True when `latest` (e.g. `v0.2.0`) is newer than `current` (`0.1.2`).
pub fn is_newer(latest: &str, current: &str) -> bool {
    version_tuple(latest) > version_tuple(current)
}

/// `v0.1.2-beta.1` → (0, 1, 2): the prerelease part is ignored.
fn version_tuple(text: &str) -> (u64, u64, u64) {
    let text = text.trim().trim_start_matches(['v', 'V']);
    let text = text.split(['-', '+']).next().unwrap_or(text);
    let mut parts = text
        .split('.')
        .map(|part| part.trim().parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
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
    // An interrupted update may have left staging folders or a half swap.
    cleanup_stale(labs_dir);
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
    // An index controls this id: never let it name a path.
    validate_lab_id(&entry.id)?;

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
    swap_in(&staging, &target)?;
    Ok(())
}

/// A lab id from the index must be a plain slug (no separators, no `..`).
pub fn validate_lab_id(id: &str) -> Result<(), LabError> {
    if crate::lab::is_slug(id) {
        Ok(())
    } else {
        Err(LabError::ArchiveInvalid {
            detail: format!("invalid lab id {id:?} in the index (must be a slug)"),
        })
    }
}

/// Replace `target` with `staging`, keeping the old lab until the new one is
/// in place (and restoring it if the swap fails).
pub fn swap_in(staging: &Path, target: &Path) -> Result<(), LabError> {
    let backup = PathBuf::from(format!("{}.bak", target.display()));
    let _ = std::fs::remove_dir_all(&backup);
    let had_old = target.exists();
    if had_old {
        std::fs::rename(target, &backup).map_err(|e| LabError::ArchiveInvalid {
            detail: format!("could not move the old lab {} aside: {e}", target.display()),
        })?;
    }
    if let Err(error) = std::fs::rename(staging, target) {
        // Put the old lab back: a failed update must not delete it.
        if had_old {
            let _ = std::fs::rename(&backup, target);
        }
        return Err(LabError::ArchiveInvalid {
            detail: format!("could not move the staged lab into place: {error}"),
        });
    }
    if had_old {
        let _ = std::fs::remove_dir_all(&backup);
    }
    Ok(())
}

/// Remove leftovers of an interrupted update: stale staging folders, and
/// `.bak` folders (restored when the lab itself is missing).
pub fn cleanup_stale(labs_dir: &Path) {
    let Ok(entries) = std::fs::read_dir(labs_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        if name.starts_with('.') && name.ends_with("-staging") {
            let _ = std::fs::remove_dir_all(&path);
        } else if let Some(target_name) = name.strip_suffix(".bak") {
            let target = labs_dir.join(target_name);
            if target.exists() {
                let _ = std::fs::remove_dir_all(&path);
            } else {
                // The swap was interrupted: put the old lab back.
                let _ = std::fs::rename(&path, &target);
            }
        }
    }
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

/// Hard limits for downloaded lab archives (a lab is a few hundred KB).
pub const MAX_DOWNLOAD_BYTES: u64 = 50 * 1024 * 1024;
/// Maximum total uncompressed size of one lab archive.
pub const MAX_EXTRACTED_BYTES: u64 = 200 * 1024 * 1024;
/// Maximum number of files in one lab archive.
pub const MAX_EXTRACTED_FILES: usize = 5000;

/// Extract a tar.gz archive, only regular files and directories, and
/// only inside `dest`, with the default size/file limits.
pub fn extract_tar_gz(bytes: &[u8], dest: &Path) -> Result<(), LabError> {
    extract_tar_gz_limited(bytes, dest, MAX_EXTRACTED_BYTES, MAX_EXTRACTED_FILES)
}

/// Like [`extract_tar_gz`] with explicit limits (tests, future tuning).
pub fn extract_tar_gz_limited(
    bytes: &[u8],
    dest: &Path,
    max_total_bytes: u64,
    max_files: usize,
) -> Result<(), LabError> {
    let decoder = flate2::read::GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive.entries().map_err(archive_err)?;
    let mut total_bytes: u64 = 0;
    let mut file_count: usize = 0;
    for entry in entries {
        let entry = entry.map_err(archive_err)?;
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
            // Count before writing: a gzip bomb is refused early.
            file_count += 1;
            if file_count > max_files {
                return Err(LabError::ArchiveInvalid {
                    detail: format!("archive has more than {max_files} files"),
                });
            }
            let remaining = max_total_bytes.saturating_sub(total_bytes);
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).map_err(archive_err)?;
            }
            // Count the bytes actually written (a header can lie).
            let mut limited = std::io::Read::take(entry, remaining + 1);
            let mut file = std::fs::File::create(&out).map_err(archive_err)?;
            let written = std::io::copy(&mut limited, &mut file).map_err(archive_err)?;
            total_bytes = total_bytes.saturating_add(written);
            if written > remaining {
                drop(file);
                let _ = std::fs::remove_file(&out);
                return Err(LabError::ArchiveInvalid {
                    detail: format!(
                        "archive expands to more than {} MiB",
                        max_total_bytes / (1024 * 1024)
                    ),
                });
            }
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
    fn index_ids_must_be_slugs() {
        for bad in ["../x", "..", "a/b", "a\\b", "C:/x", "", "-x", "Upper"] {
            assert!(validate_lab_id(bad).is_err(), "{bad:?} must be refused");
        }
        for good in ["paynest", "hello", "lab-2"] {
            assert!(validate_lab_id(good).is_ok(), "{good:?} must pass");
        }
    }

    #[test]
    fn extraction_limits_stop_a_gzip_bomb() {
        let dir = std::env::temp_dir().join(format!("bountylab-bomb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // 1 MiB of zeros compresses to almost nothing.
        let big = vec![0u8; 1024 * 1024];
        let bytes = archive(&[("bomb.bin", &big)]);
        let error =
            extract_tar_gz_limited(&bytes, &dir, 1024, 100).expect_err("bomb must be refused");
        assert!(
            error.to_string().contains("expands to more than"),
            "{error}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn extraction_limits_stop_too_many_files() {
        let dir = std::env::temp_dir().join(format!("bountylab-many-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bytes = archive(&[("a.txt", b"a"), ("b.txt", b"b"), ("c.txt", b"c")]);
        let error = extract_tar_gz_limited(&bytes, &dir, MAX_EXTRACTED_BYTES, 2)
            .expect_err("3 files with a limit of 2 must be refused");
        assert!(error.to_string().contains("more than 2 files"), "{error}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_swap_restores_the_old_lab() {
        let base = std::env::temp_dir().join(format!("bountylab-swap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let target = base.join("paynest");
        std::fs::create_dir_all(&target).expect("old lab");
        std::fs::write(target.join("lab.yml"), "id: paynest\n").expect("old lab file");
        // The staging folder does not exist: the rename fails.
        let error = swap_in(&base.join("missing-staging"), &target).expect_err("must fail");
        assert!(error.to_string().contains("staged lab"), "{error}");
        // ...and the old lab is still there.
        assert_eq!(
            std::fs::read_to_string(target.join("lab.yml")).expect("old lab restored"),
            "id: paynest\n"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn stale_update_folders_are_cleaned_up() {
        let dir = std::env::temp_dir().join(format!("bountylab-clean-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        // A .bak whose lab is missing is restored.
        std::fs::create_dir_all(dir.join("lost.bak")).unwrap();
        std::fs::write(dir.join("lost.bak").join("lab.yml"), "id: lost\n").unwrap();
        // A .bak whose lab exists is deleted.
        std::fs::create_dir_all(dir.join("kept")).unwrap();
        std::fs::create_dir_all(dir.join("kept.bak")).unwrap();
        // A stale staging folder is deleted.
        std::fs::create_dir_all(dir.join(".x-staging")).unwrap();

        cleanup_stale(&dir);

        assert!(
            dir.join("lost").join("lab.yml").exists(),
            "old lab restored"
        );
        assert!(!dir.join("lost.bak").exists());
        assert!(dir.join("kept").exists());
        assert!(!dir.join("kept.bak").exists());
        assert!(!dir.join(".x-staging").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sha256_bytes_known_vector() {
        assert_eq!(
            sha256_hex_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("v0.2.0", "0.1.2"));
        assert!(is_newer("0.1.3", "0.1.2"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("v0.1.2", "0.1.2"));
        assert!(!is_newer("v0.1.1", "0.1.2"));
        // Prerelease suffixes are ignored for the comparison.
        assert!(is_newer("v0.2.0-beta.1", "0.1.2"));
        assert!(!is_newer("garbage", "0.1.2"));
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
