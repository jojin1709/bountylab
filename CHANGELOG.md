# Changelog

Notable changes to BountyLab. Labs update independently through the signed
index (`bountylab update`), so they are not listed per version.

## [0.1.14] — 2026-12-20

### Security
- Full security audit of the launcher (see `docs/security-review.md` and
  `docs/audit-phase-d.md`): compose files are rendered by Docker and validated
  as JSON with an allow-list, host environment isolated, saved run config
  re-validated, hosts-file helper rewritten (no temp file, registry-based
  installer PATH), update archives capped and swapped safely, progress file
  locked, strict WebView CSP, least-privilege CI permissions with pinned actions.
- Every lab now runs non-root with a read-only root filesystem (tmpfs for the
  writable dirs); the shared proxy too. All 25 labs re-verified with their
  exploits.

### Changed
- Migrated the app and the website to **SvelteKit 3 + Vite 8** (configuration
  in the Vite plugin, `$lib` alias, typed `resolve()` routes).

### Added
- 13 more labs: AuthGate, CloudCorp, CouponKart, DirVault, EdgeFiles, Inboxly,
  MailForge, MongoNest, NewsByte, ProxyHop, Snippetly, SocketChat, TakeDown.

## [0.1.5] — 2026-12-19

### Added
- New lab **ShopKart** (hard): IDOR, SSRF, path traversal and prototype
  pollution (CWE-639, CWE-918, CWE-22, CWE-1321).
- Hello Lab now ships a report template.

### Changed
- Child processes (docker, wsl, winget, the hosts helper) run without console
  windows, so the app no longer flashes terminals.
- The proxy routes use explicit `http://` site addresses.
- Smaller UI fixes (bug plurals, hint button state).

### Fixed
- Docker 29 rejected the compose project filter (Start/Stop/Reset from the app).
- PayNest: JWT-confusion bug was blocked by jsonwebtoken 9 (now a realistic
  hand-rolled verifier); the transfer race needed a realistic delay.
- PayNest: API key path, nginx/postgres capabilities under `cap_drop: ALL`.

## [0.1.4] — 2026-12-19

- Rebuilt after live Docker testing: Docker label filter fix, network sandbox
  policy refinement, lab compose fixes.

## [0.1.3] — 2026-12-18

### Added
- `DISCLAIMER.md`: AS-IS/MIT, no warranty, no liability (official and community labs).
- `source` / `author` fields in `lab.yml` with `Official` / `Community (@handle)`
  badges and a trust warning before community labs start (CLI + app).
- Community-lab PR template and contribution rules.
- App update check in Settings (checks the latest GitHub release).
- Stable release asset names (`BountyLab_x64-setup.exe`) and direct download links on the website.

### Security
- Sandbox policy: every lab service must set `no-new-privileges`, `cap_drop: [ALL]`,
  `pids_limit ≤ 128`, `mem_limit ≤ 1 GiB`, `cpus ≤ 4`, and attach to an
  `internal: true` network. Host mounts outside the lab folder, Docker-socket mounts,
  `privileged`, host network/pid, devices and `ALL`/`SYS_ADMIN` caps are refused.
- All shipped labs (hello, PayNest, template) hardened accordingly.

## [0.1.2] — 2026-12-18

### Added
- Branded installer artwork (sidebar/header), installer icon and the MIT license page.
- Quit-on-close (no background process, no tray).
- Right-click context menu removed outside text inputs; external links open in the real browser.

### Fixed
- Release workflow now publishes installer artifacts that live in nested folders, and
  checksums them recursively.

## [0.1.1] — 2026-12-18

### Added
- The installer bundles the `bountylab` CLI, all labs, and the WebView2 bootstrapper.
- NSIS hooks: adds the install folder to PATH (removed on uninstall) and offers to
  install Docker Desktop via winget when Docker is missing.
- Setup check: WSL2 status and `.wslconfig` memory limit (with fix actions).
- Caddy `*.bountylab.local` proxy, reversible hosts management and Burp Suite helper.

## [0.1.0] — 2026-12-18

- First release: Rust core + CLI, `lab.yml` format and loader, Docker control with
  loopback-only port enforcement, Hello and PayNest labs, hints/flags/progress,
  signed lab updates, Tauri 2 + Svelte 5 desktop app, SvelteKit website.
