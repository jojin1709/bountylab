# Security review

Phase 9 review of the BountyLab launcher (Rust core, CLI, Tauri app), the lab
distribution chain and the hosts-file handling. Method: manual audit of every
entry point, trust-boundary analysis, and the automated tests listed at the
bottom.

## Trust boundaries

1. **Player machine ↔ lab containers** — the labs are *intentionally*
   vulnerable; the boundary is the published loopback port.
2. **Launcher ↔ lab files** (`lab.yml`, `docker-compose.yml`, `src/`) —
   authored content; treated as untrusted input to the launcher.
3. **Launcher ↔ remote index** (`index.json` + archives) — untrusted
   network input.
4. **Launcher process ↔ OS** (hosts file, UAC).
5. **WebView UI ↔ Rust commands** (Tauri IPC).

## Findings

### SR-1 (high, fixed) — compose policy only checked ports

`bountylab start` validated published ports but a lab's compose file could
still ask for `privileged: true`, `network_mode: host`, `pid: host`,
`devices`, `cap_add: [ALL|SYS_ADMIN]`, or bind-mount `C:\` (or the Docker
socket) into a container and reach the whole machine.

**Fix:** `launcher/core/src/compose.rs` now refuses all of those, and bind
mounts must stay inside the lab folder (named volumes are fine). Covered by
`rejects_privileged_and_host_namespaces`, `rejects_host_path_mounts` and
`real_compose_files_pass_the_full_policy`.

### SR-2 (medium, fixed) — no Content-Security-Policy in the WebView

The Tauri window was configured with `csp: null`. **Fix:** a strict CSP is
set in `launcher/app/src-tauri/tauri.conf.json`:

```
default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline';
connect-src ipc: http://ipc.localhost
```

### SR-3 (informational, by design) — trust in the local Docker daemon

Anyone who can talk to the Docker API is effectively administrator on the
machine. BountyLab uses that power for its purpose. The launcher never
mounts the daemon socket into a lab container (and now refuses such mounts).

### SR-4 (low, reviewed) — installer hooks edit PATH and can run winget

`installer-hooks.nsh` appends the install directory to the user PATH and
removes it on uninstall (whole-entry matching, `WM_SETTINGCHANGE` broadcast,
no system-wide hive unless the bundle is built per-machine). The Docker
check only prompts in interactive installs (`IfSilent` skips it), and the
`winget install` it can run is a fixed argument vector for
`Docker.DockerDesktop` after an explicit MessageBox confirmation.

## Verified controls

- **No shell from lab data.** `docker compose` is always spawned with a
  fixed argument vector (`Command::new("docker").args([...])`), never a
  shell; lab ids are validated slugs and paths come from validated lab
  directories.
- **Privileged helper is fixed.** Writing the hosts file goes through a
  constant PowerShell script passed as `-EncodedCommand` (UTF-16LE base64);
  the only interpolated values are single-quote-escaped paths. No
  lab-controlled text ever reaches it.
- **Hosts edits are narrow and reversible.** Only a marked block is
  touched, hostnames are validated (`[a-z0-9.-]`, no empties), and
  `bountylab hosts remove` restores the file byte-for-byte. The user sees
  the exact lines and confirms before the UAC prompt.
- **Update chain.** The minisign signature is verified with the embedded
  public key *before* the index is parsed; every archive is checked against
  the index's sha256; extraction refuses absolute paths, drive prefixes,
  `..`, links and devices, extracts only files/directories, and swaps in a
  staging folder only after success.
- **Ports fail closed.** Unparseable compose files are refused; 1- and
  2-part short syntax are refused (they default to `0.0.0.0`); long syntax
  requires `host_ip: 127.0.0.1`; every real lab file is tested.
- **Flags stay secret.** `lab.yml` may only contain sha256 hashes; the
  loader rejects any `FLAG{` literal.
- **No exfiltration.** Progress is local (`~/.bountylab/progress.json`); the
  optional update token is sent only to `https://github.com/` URLs.
- **Minimal Tauri capabilities.** The window gets `core:default` and
  `opener:default` only.

## Residual risks

- The labs are deliberately vulnerable: never expose them beyond loopback
  (all published ports are forced to `127.0.0.1`).
- Base images (`node`, `postgres`, `nginx`, `caddy`, …) come from Docker Hub;
  pinning them by digest is a future hardening step.
- The UAC prompt can be declined by the user at any time (the CLI reports it
  cleanly and changes nothing).

## Tests backing this review

`cargo test --workspace` includes the compose policy tests, safe-archive
extraction tests, signature verification against a real minisign signature,
hosts block round-trip tests, and port-validation tests.
