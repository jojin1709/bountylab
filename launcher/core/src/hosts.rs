//! Windows hosts file management for `*.bountylab.local` names.
//!
//! Safety (AGENTS.md §1/§6): the launcher only ever writes a
//! clearly-marked block of its own (`# BEGIN BOUNTYLAB MANAGED` …
//! `# END BOUNTYLAB MANAGED`) containing `127.0.0.1` + validated
//! hostnames (`[a-z0-9.-]` only). The file lives in a system directory,
//! so writing needs administrator rights: on Windows we relaunch a
//! *fixed* PowerShell helper via UAC (`-EncodedCommand`, no shell
//! interpolation of any lab-controlled text).

use std::path::{Path, PathBuf};

use crate::error::LabError;
use crate::lab::Lab;

/// Marker starting the managed block.
pub const BEGIN: &str = "# BEGIN BOUNTYLAB MANAGED";
/// Marker ending the managed block.
pub const END: &str = "# END BOUNTYLAB MANAGED";
/// The suffix every lab hostname ends with.
pub const SUFFIX: &str = ".bountylab.local";

/// Absolute path of the system hosts file.
pub fn hosts_path() -> PathBuf {
    #[cfg(windows)]
    {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        Path::new(&root)
            .join("System32")
            .join("drivers")
            .join("etc")
            .join("hosts")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/etc/hosts")
    }
}

/// A hostname is routable only if it is plain `[a-z0-9.-]`, bounded in
/// length, has no empty labels and ends with the BountyLab suffix.
pub fn valid_hostname(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.ends_with(SUFFIX)
        && host
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !host.contains("..")
        && !host.contains("-.")
        && !host.contains(".-")
}

/// Collect every lab's hostnames, validated, deduplicated, sorted.
/// Returns `(usable, skipped)` where `skipped` holds human-readable
/// reasons for hostnames that were refused.
pub fn collect_hosts(labs: &[Lab]) -> (Vec<String>, Vec<String>) {
    let mut usable: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    for lab in labs {
        for host in &lab.hosts {
            if !valid_hostname(host) {
                skipped.push(format!(
                    "lab '{}': refusing hostname {host:?} (invalid characters)",
                    lab.id
                ));
            } else if !usable.iter().any(|h| h == host) {
                usable.push(host.clone());
            }
        }
    }
    usable.sort();
    (usable, skipped)
}

/// Render the managed block for these hostnames (one `127.0.0.1 <host>`
/// line per hostname).
pub fn render_block(hosts: &[String]) -> String {
    let mut out = String::from(BEGIN);
    out.push('\n');
    for host in hosts {
        out.push_str("127.0.0.1 ");
        out.push_str(host);
        out.push('\n');
    }
    out.push_str(END);
    out.push('\n');
    out
}

/// True when the managed block (both markers, in order) is present.
pub fn block_present(content: &str) -> bool {
    matches!(
        (content.find(BEGIN), content.find(END)),
        (Some(start), Some(end)) if end > start
    )
}

/// Render the managed block with an explicit newline style.
pub fn render_block_with(hosts: &[String], newline: &str) -> String {
    let mut out = String::from(BEGIN);
    out.push_str(newline);
    for host in hosts {
        out.push_str("127.0.0.1 ");
        out.push_str(host);
        out.push_str(newline);
    }
    out.push_str(END);
    out.push_str(newline);
    out
}

/// Replace the managed block in `text` with one for `hostnames`
/// (or remove it entirely when the list is empty).
///
/// * the file's newline style (CRLF or LF) is detected and kept
/// * the line ending after the END marker is consumed
/// * every byte outside the block is preserved
/// * a missing END marker leaves the text untouched (and appends a new block)
pub fn update_block(text: &str, hostnames: &[String]) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = text.to_string();
    let start = out.find(BEGIN);
    let end = out.find(END);
    if let (Some(start), Some(end)) = (start, end)
        && end > start
    {
        let mut after = end + END.len();
        if out[after..].starts_with("\r\n") {
            after += 2;
        } else if out[after..].starts_with('\n') {
            after += 1;
        }
        out = format!("{}{}", &out[..start], &out[after..]);
    }
    if !hostnames.is_empty() {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(newline);
        }
        out.push_str(&render_block_with(hostnames, newline));
    }
    out
}

/// Insert or replace the managed block in the hosts content.
pub fn apply_block(existing: &str, block: &str) -> String {
    match (existing.find(BEGIN), existing.find(END)) {
        (Some(start), Some(end)) if end > start => {
            let after = skip_newline(&existing[end + END.len()..]);
            let mut out = String::with_capacity(existing.len() + block.len());
            out.push_str(&existing[..start]);
            out.push_str(block);
            out.push_str(after);
            out
        }
        _ => {
            let mut out = existing.to_string();
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(block);
            out
        }
    }
}

/// Remove the managed block from the hosts content (reversible).
pub fn remove_block(existing: &str) -> String {
    match (existing.find(BEGIN), existing.find(END)) {
        (Some(start), Some(end)) if end > start => {
            let after = skip_newline(&existing[end + END.len()..]);
            let mut out = String::with_capacity(existing.len());
            out.push_str(&existing[..start]);
            out.push_str(after);
            out
        }
        _ => existing.to_string(),
    }
}

fn skip_newline(text: &str) -> &str {
    text.strip_prefix('\n').unwrap_or(text)
}

/// Read the system hosts file.
pub fn read_hosts() -> Result<String, LabError> {
    let path = hosts_path();
    std::fs::read_to_string(&path).map_err(|source| LabError::HostsAccess { path, source })
}

/// Write the managed hosts block: `hostnames` are added (or the block is
/// removed when the list is empty). Tries a direct write first (works from
/// an already-elevated shell); on Windows it falls back to a UAC-elevated
/// script that receives the validated hostnames inside its encoded command
/// and rebuilds the managed block there. No temp file is ever staged.
pub fn write_managed(hostnames: &[String]) -> Result<(), LabError> {
    for host in hostnames {
        if !valid_hostname(host) {
            return Err(LabError::HostsAccess {
                path: hosts_path(),
                source: std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("refusing invalid hostname {host:?}"),
                ),
            });
        }
    }

    let path = hosts_path();
    let current = read_hosts()?;
    let updated = update_block(&current, hostnames);

    match std::fs::write(&path, &updated) {
        Ok(()) => Ok(()),
        Err(direct) => {
            #[cfg(windows)]
            {
                elevate_managed(hostnames).map_err(|detail| LabError::ElevationFailed {
                    path: path.clone(),
                    detail: format!("{detail} (direct write failed: {direct})"),
                })
            }
            #[cfg(not(windows))]
            {
                Err(LabError::HostsAccess {
                    path,
                    source: direct,
                })
            }
        }
    }
}

/// Windows: run an elevated PowerShell that edits the managed block of the
/// hosts file. The elevated script receives only the validated hostnames
/// (single-quote escaped): it computes the hosts path itself, re-validates
/// every hostname and replaces the file atomically.
#[cfg(windows)]
fn elevate_managed(hostnames: &[String]) -> Result<(), String> {
    let begin = ps_single_quote(BEGIN);
    let end = ps_single_quote(END);
    let list = if hostnames.is_empty() {
        "@()".to_string()
    } else {
        format!(
            "@({})",
            hostnames
                .iter()
                .map(|host| format!("'{}'", ps_single_quote(host)))
                .collect::<Vec<_>>()
                .join(",")
        )
    };

    // Fixed script; the only interpolated values are the two markers and
    // the validated hostnames. The script never trusts the caller: it
    // re-validates every hostname, computes the destination itself and
    // keeps the file's bytes and newline style.
    let inner = format!(
        r#"$begin = '{begin}'
$end = '{end}'
$hosts = {list}
$tmp = $null
try {{
  # Never trust the caller: every hostname must match the BountyLab pattern.
  $valid = '^[a-z0-9-]+(\.[a-z0-9-]+)*\.bountylab\.local\z'
  foreach ($h in $hosts) {{
    if ($h -cnotmatch $valid) {{ throw "invalid hostname: $h" }}
  }}
  # The destination is computed here - never passed in.
  $dst = Join-Path ([Environment]::SystemDirectory) 'drivers\etc\hosts'
  # Latin1 maps every byte to one char, so untouched bytes round-trip.
  $latin1 = [Text.Encoding]::GetEncoding(28591)
  $text = $latin1.GetString([IO.File]::ReadAllBytes($dst))
  $nl = if ($text.Contains("`r`n")) {{ "`r`n" }} else {{ "`n" }}
  $b = $text.IndexOf($begin, [StringComparison]::Ordinal)
  $e = $text.IndexOf($end, [StringComparison]::Ordinal)
  if ($b -ge 0 -and $e -gt $b) {{
    $after = $e + $end.Length
    if ($after -lt $text.Length -and $text[$after] -eq "`r") {{ $after++ }}
    if ($after -lt $text.Length -and $text[$after] -eq "`n") {{ $after++ }}
    $text = $text.Substring(0, $b) + $text.Substring($after)
  }}
  if ($hosts.Count -gt 0) {{
    if ($text.Length -gt 0 -and -not $text.EndsWith("`n")) {{ $text += $nl }}
    $block = $begin + $nl
    foreach ($h in $hosts) {{ $block += "127.0.0.1 " + $h + $nl }}
    $block += $end + $nl
    $text += $block
  }}
  # Atomic replace: write every byte first, then move over the original.
  $tmp = $dst + '.bountylab-new'
  [IO.File]::WriteAllBytes($tmp, $latin1.GetBytes($text))
  $item = Get-Item -LiteralPath $dst -Force
  if ($item.IsReadOnly) {{ $item.IsReadOnly = $false }}
  Move-Item -LiteralPath $tmp -Destination $dst -Force
  exit 0
}} catch {{
  if ($tmp -and (Test-Path -LiteralPath $tmp)) {{ Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue }}
  [Console]::Error.WriteLine($_.Exception.Message)
  exit 1
}}"#
    );
    run_elevated_script(&inner)
}

/// Ask Windows for elevation (UAC), run the script and wait for it.
#[cfg(windows)]
fn run_elevated_script(inner: &str) -> Result<(), String> {
    let encoded = base64_utf16le(inner);
    // Outer: everything here is fixed text + base64 ([A-Za-z0-9+/=]).
    let outer = format!(
        "$p = Start-Process -FilePath powershell.exe -Verb RunAs -Wait -PassThru \
         -ErrorAction Stop -ArgumentList '-NoProfile','-WindowStyle','Hidden','-EncodedCommand','{encoded}'; \
         exit $p.ExitCode"
    );
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-Command", &outer]);
    let status = crate::process::hidden(&mut cmd)
        .status()
        .map_err(|e| format!("could not launch PowerShell: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "the elevated helper exited with {status} (was the UAC prompt declined?)"
        ))
    }
}

#[cfg(windows)]
fn ps_single_quote(text: &str) -> String {
    text.replace('\'', "''")
}

/// Minimal standard Base64 encoder (avoids an extra dependency).
#[cfg(windows)]
fn base64_utf16le(text: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = text
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) as usize & 63] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(triple >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[triple as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hosts(labs: &[(&str, &[&str])]) -> Vec<String> {
        let labs: Vec<Lab> = labs
            .iter()
            .map(|(id, hosts)| Lab {
                id: (*id).to_string(),
                hosts: hosts.iter().map(|h| (*h).to_string()).collect(),
                ..default_lab()
            })
            .collect();
        collect_hosts(&labs).0
    }

    fn default_lab() -> Lab {
        // Minimal valid lab for host collection tests.
        serde_yaml::from_str(
            "id: t\nname: T\ncompany: T Inc. (fictional)\ncategory: web\ndifficulty: easy\n\
             version: 1\nsummary: s\nscope: { in: [\"http://127.0.0.1:80\"] }\n\
             hosts: []\nbugs: []\nhints: []\n",
        )
        .expect("minimal lab")
    }

    #[test]
    fn hostname_validation() {
        assert!(valid_hostname("paynest.bountylab.local"));
        assert!(valid_hostname("api.paynest.bountylab.local"));
        assert!(valid_hostname("hello2.bountylab.local"));
        assert!(!valid_hostname(""));
        assert!(!valid_hostname(".bountylab.local"));
        assert!(!valid_hostname("bountylab.local."));
        assert!(!valid_hostname("a..b.bountylab.local"));
        assert!(!valid_hostname("evil .bountylab.local"));
        assert!(!valid_hostname("x\tbountylab.local"));
        assert!(!valid_hostname("UPPER.bountylab.local"));
        assert!(!valid_hostname("a-.b.bountylab.local"));
    }

    #[test]
    fn collect_dedupes_and_sorts() {
        let got = hosts(&[
            (
                "paynest",
                &["paynest.bountylab.local", "api.paynest.bountylab.local"],
            ),
            ("hello", &["hello.bountylab.local"]),
        ]);
        assert_eq!(
            got,
            vec![
                "api.paynest.bountylab.local".to_string(),
                "hello.bountylab.local".to_string(),
                "paynest.bountylab.local".to_string(),
            ]
        );
        // Duplicate hostnames across labs appear once.
        let got = hosts(&[("a", &["x.bountylab.local"]), ("b", &["x.bountylab.local"])]);
        assert_eq!(got, vec!["x.bountylab.local".to_string()]);
    }

    #[test]
    fn block_roundtrip() {
        let block = render_block(&["a.bountylab.local".into(), "b.bountylab.local".into()]);
        assert!(block.starts_with(BEGIN));
        assert!(block.contains("127.0.0.1 a.bountylab.local\n"));
        assert!(block.ends_with(&format!("{END}\n")));

        // Insert into plain content.
        let original = "127.0.0.1 localhost\n::1 localhost\n";
        let with = apply_block(original, &block);
        assert!(with.starts_with(original));
        assert!(block_present(&with));

        // Re-apply replaces instead of duplicating.
        let again = apply_block(&with, &block);
        assert_eq!(again.matches(BEGIN).count(), 1);
        assert_eq!(again.matches(END).count(), 1);

        // Remove restores the original (reversible).
        let back = remove_block(&with);
        assert!(!block_present(&back));
        assert_eq!(back, original);
    }

    #[test]
    fn remove_without_block_is_noop() {
        let original = "127.0.0.1 localhost\n";
        assert_eq!(remove_block(original), original);
        assert!(!block_present(original));
    }

    #[test]
    fn unmanaged_content_survives_replace() {
        let original = "127.0.0.1 localhost\n# user comment\n10.0.0.5 internal\n";
        let block = render_block(&["hello.bountylab.local".into()]);
        let with = apply_block(original, &block);
        assert!(with.contains("# user comment"));
        assert!(with.contains("10.0.0.5 internal"));
        let back = remove_block(&with);
        assert!(back.contains("# user comment"));
        assert!(!back.contains("hello.bountylab.local"));
    }

    #[test]
    fn update_block_keeps_newline_style() {
        let hosts = vec!["hello.bountylab.local".to_string()];
        // LF file -> LF block
        let lf = "127.0.0.1 localhost\n";
        let out = update_block(lf, &hosts);
        assert!(out.starts_with(lf));
        assert!(
            out.contains(
                "# BEGIN BOUNTYLAB MANAGED\n127.0.0.1 hello.bountylab.local\n# END BOUNTYLAB MANAGED\n"
            ),
            "{out:?}"
        );
        // CRLF file -> CRLF block, and the line ending after END is consumed
        let crlf = "127.0.0.1 localhost\r\n";
        let out = update_block(crlf, &hosts);
        assert!(out.starts_with(crlf));
        assert!(
            out.contains(
                "MANAGED\r\n127.0.0.1 hello.bountylab.local\r\n# END BOUNTYLAB MANAGED\r\n"
            ),
            "{out:?}"
        );
        // Applying again changes nothing (idempotent)
        assert_eq!(update_block(&out, &hosts), out);
    }

    #[test]
    fn update_block_without_end_marker_appends() {
        let hosts = vec!["a.bountylab.local".to_string()];
        let text = "# BEGIN BOUNTYLAB MANAGED\n127.0.0.1 stale.bountylab.local\n";
        let out = update_block(text, &hosts);
        assert!(out.contains("a.bountylab.local"));
        // A block without END is never cut - the old text stays untouched.
        assert!(out.contains("stale.bountylab.local"));
    }

    #[test]
    fn update_block_empty_list_removes_it() {
        let hosts = vec!["a.bountylab.local".to_string()];
        let base = "127.0.0.1 localhost\r\n";
        let with = update_block(base, &hosts);
        assert_eq!(update_block(&with, &[]), base);
        // Nothing to remove: unchanged.
        assert_eq!(update_block(base, &[]), base);
    }

    #[test]
    fn update_block_preserves_non_ascii_outside_the_block() {
        let hosts = vec!["a.bountylab.local".to_string()];
        // `café` as Latin1-decoded (U+00E9), like the elevated script sees it.
        let text = "127.0.0.1 localhost\n# caf\u{e9} machine\n";
        let out = update_block(text, &hosts);
        assert!(out.starts_with(text), "{out:?}");
        assert!(out.contains("caf\u{e9}"));
        assert_eq!(update_block(&out, &[]), text);
    }

    #[cfg(windows)]
    #[test]
    fn base64_matches_known_vector() {
        // "Hello" in UTF-1LE → known Base64.
        assert_eq!(base64_utf16le("Hello"), "SABlAGwAbABvAA==");
        // Empty input.
        assert_eq!(base64_utf16le(""), "");
    }
}
