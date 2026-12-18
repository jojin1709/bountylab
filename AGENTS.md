# BountyLab — Agent Instructions

> Put this file in the repo root as `AGENTS.md`. OpenCode reads it automatically.
> Then paste the **START PROMPT** (bottom of this file) into OpenCode.

---

## 0. What we are building

**BountyLab** = a free, open-source desktop app + CLI that lets cybersecurity students run
**realistic, intentionally vulnerable "fake bug bounty programs"** on their own PC,
inside Docker, and practice with Burp Suite like on a real HackerOne/Bugcrowd program.

Each lab is a **fake company** with:
- a scope page (in-scope / out-of-scope assets, rules, severity table)
- a vulnerable web app + API (several bugs, some chainable)
- test accounts
- hints (revealed one by one)
- flags to prove a bug was found
- a writeup (locked until the lab is finished)
- a report template (so users learn to write good reports)

Everything runs on `127.0.0.1` only. Nothing is exposed to the internet or LAN by default.

**v1 scope = WEB + API labs only.** Android, iOS, Windows .exe labs come later (v2+). Do NOT build them now.

Owner: Jojin (GitHub: jojin1709). Repo name: `bountylab`.

---

## 1. Hard rules (never break)

1. **Work one phase at a time.** Finish, verify, commit, then stop and report. Never start the next phase on your own.
2. **Small steps.** Edit a few files per step. Never rewrite the whole project in one go.
3. **Verify every step** by running real commands (see "Verification" below). Never say "done" without showing the command output passed.
4. **No fake code.** No `todo!()` / placeholder logic left in finished phases. If something can't be done, say so clearly.
5. **Safety first** (this is a hacking-lab tool):
   - Vulnerable labs bind to `127.0.0.1` only.
   - Every lab README starts with: *"INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet."*
   - Never use real company names, real data, real credentials, or code copied from real programs. Rebuild bug *patterns* from scratch.
   - No real malware. No payloads that damage the host. Vulnerabilities must stay inside the lab containers.
   - The launcher must never run arbitrary shell from lab files. Only Docker API calls through known code paths.
6. **Ask before** installing anything big, editing the Windows hosts file, or changing system settings.
7. **Commit after each working step** with clear messages (`feat:`, `fix:`, `docs:`, `chore:`).
8. Keep answers short. Show what changed and the command results.
9. If stuck for more than 2 attempts on the same error, stop and show the exact error and what you tried.
10. Windows is the main target (PowerShell). Use cross-platform paths in code.

---

## 2. Tech stack (locked, do not change without asking)

| Part | Tech |
|---|---|
| Core logic | Rust crate `launcher-core` |
| CLI | Rust crate `bountylab-cli` (`clap`) |
| Desktop app | **Tauri 2 + Svelte 5 (SvelteKit, `adapter-static`, SPA) + TypeScript** |
| Styling | Tailwind CSS + CSS variables (design tokens below) |
| Docker control | `bollard` crate (Docker API) |
| Async / HTTP | `tokio`, `reqwest` (rustls) |
| Config / data | `serde`, `serde_yaml`, `serde_json` |
| Errors / logs | `thiserror`, `anyhow`, `tracing` |
| CLI output | `indicatif`, `colored` |
| Labs | Docker + Docker Compose, mixed stacks (Node/Express, Python/FastAPI, Next.js, PHP, GraphQL) |
| Reverse proxy | Caddy (container) for `*.bountylab.local` hostnames |
| CI/CD | GitHub Actions, GHCR images, GitHub Releases |
| Update signing | minisign |
| Website | SvelteKit (static) on GitHub Pages / Vercel |

---

## 3. Repo layout

```
bountylab/
├─ AGENTS.md
├─ README.md
├─ LICENSE                      (MIT for launcher; labs README states "educational use")
├─ launcher/                    (Cargo workspace)
│  ├─ Cargo.toml
│  ├─ core/                     (launcher-core: all logic)
│  ├─ cli/                      (bountylab-cli)
│  └─ app/                      (Tauri 2 + Svelte UI, added in Phase 7)
├─ labs/
│  ├─ _template/                (copy this to make a new lab)
│  └─ paynest/
│     ├─ lab.yml
│     ├─ docker-compose.yml
│     ├─ README.md              (scope + rules, shown to the user)
│     ├─ hints.md
│     ├─ solution.md            (locked until finished)
│     ├─ report-template.md
│     └─ src/ ...
├─ site/                        (SvelteKit website, Phase 8)
├─ docs/
│  ├─ lab-format.md
│  └─ writing-a-lab.md
└─ .github/workflows/
```

---

## 4. `lab.yml` format (the contract every lab follows)

```yaml
id: paynest
name: PayNest
company: PayNest Inc. (fictional)
category: fintech
difficulty: medium          # easy | medium | hard
version: 1
summary: Wallet and invoicing platform with a public API.
scope:
  in:
    - http://paynest.bountylab.local
    - http://api.paynest.bountylab.local
  out:
    - anything outside *.bountylab.local
hosts:
  - paynest.bountylab.local
  - api.paynest.bountylab.local
accounts:
  - { email: alice@test.local, password: "Alice#2026", role: user }
  - { email: bob@test.local,   password: "Bob#2026",   role: user }
bugs:
  - id: idor-invoices
    title: IDOR on invoice endpoint
    severity: high            # low | medium | high | critical
    cwe: CWE-639
    points: 300
    flag_hash: "<sha256 of FLAG{...}>"   # never store plain flags
  - id: jwt-none
    title: JWT algorithm confusion
    severity: critical
    cwe: CWE-347
    points: 500
    flag_hash: "<sha256>"
hints:
  - { bug: idor-invoices, text: "Look at how invoice IDs are generated." }
```

Flags are verified by comparing SHA-256 hashes. Plain flags must never appear in `lab.yml`, hints, or the README.

---

## 5. CLI commands (v1)

```
bountylab doctor              check Docker, WSL2, ports, permissions
bountylab list                show all labs (+ progress)
bountylab info <lab>          scope, rules, accounts
bountylab start <lab>         pull images, start containers, print scope + URLs
bountylab stop <lab>
bountylab reset <lab>         wipe data and restart fresh
bountylab hint <lab>          next hint (one at a time)
bountylab submit <lab> <flag> verify flag, award points
bountylab solution <lab>      only after all bugs found (or user confirms giving up)
bountylab update              fetch new labs from the signed GitHub index
bountylab hosts add|remove    manage hosts file entries (needs admin, always ask first)
```

User progress is stored locally in `~/.bountylab/progress.json`. Nothing is sent anywhere.

---

## 6. UI / UX design

**Look:** clean, calm, Apple-style, professional. Think macOS Settings + Linear. Rounded, spacious, soft shadows.
**Do NOT use:** green-on-black hacker style, matrix effects, neon, skull icons, glitch fonts, cyberpunk. Never.

### Design tokens (CSS variables)

```css
:root {
  --bg: #f5f5f7;          --surface: #ffffff;     --surface-2: #fafafa;
  --text: #1d1d1f;        --text-2: #6e6e73;      --border: #e5e5ea;
  --accent: #0071e3;      --accent-hover: #0077ed;
  --easy: #30a46c;        --medium: #f5a524;      --hard: #e5484d;
  --radius: 14px;         --radius-sm: 10px;
  --shadow: 0 1px 2px rgba(0,0,0,.04), 0 8px 24px rgba(0,0,0,.06);
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #000000;        --surface: #1c1c1e;     --surface-2: #2c2c2e;
    --text: #f5f5f7;      --text-2: #98989d;      --border: #38383a;
    --accent: #0a84ff;    --accent-hover: #409cff;
    --shadow: 0 1px 2px rgba(0,0,0,.4), 0 8px 24px rgba(0,0,0,.5);
  }
}
```

- Font: **Inter** (fallback `-apple-system, "Segoe UI", system-ui, sans-serif`). Mono: **JetBrains Mono**.
- Icons: **lucide-svelte** only. Spacing scale: 4 / 8 / 12 / 16 / 24 / 32 / 48.
- Motion: subtle (150–250 ms ease-out). Respect `prefers-reduced-motion`.
- Both light and dark mode must work from day one.
- Accessible: visible focus rings, 4.5:1 contrast, keyboard navigable.

### Screens

1. **Setup check** (first run): checklist of Docker / WSL2 / ports with green ticks or a "Fix it" button each. Friendly wording, no jargon walls.
2. **Library** (home): left sidebar (Library, Progress, Settings, About). Main area = grid of lab cards.
   - Card: company name, category, difficulty badge, bug count, progress ring, Start button.
   - Search + filters (difficulty, category).
3. **Lab detail**:
   - Header: name, status pill (Stopped / Starting / Running), Start/Stop/Reset buttons.
   - Tabs: **Scope** · **Accounts** · **Hints** · **Flags** · **Report** · **Solution**
   - Scope tab shows in-scope URLs with copy buttons and a "Open in browser" action.
   - Hints tab: reveal one at a time with a gentle confirm.
   - Flags tab: input to submit a flag, list of bugs with found/not found.
4. **Progress**: total points, bugs found by class (IDOR, XSS, SSRF…), simple chart.
5. **Settings**: lab folder, proxy/Burp helper (shows proxy settings to copy), hosts file manager, update channel, theme.
6. **Update toast**: "3 new labs available" with an Update button.

Empty states, loading skeletons, and clear error messages are required, not optional.

---

## 7. Skills / things the agent must be good at (use them deliberately)

- **Rust**: workspace layout, error handling with `thiserror`/`anyhow`, async with `tokio`, `bollard` Docker API, `clap` derive.
- **Tauri 2**: commands, events (`emit`) for long-running progress, capabilities/permissions (allow only needed commands), updater plugin.
- **Svelte 5**: runes (`$state`, `$derived`, `$effect`), SvelteKit SPA with `adapter-static`, stores for lab status.
- **Docker/Compose**: healthchecks, named volumes, networks bound to `127.0.0.1`, resettable seed data.
- **Web security (for building the vulnerable labs)**: IDOR/BOLA, broken auth, JWT flaws, OAuth misconfig, SSRF, GraphQL issues, race conditions, business-logic flaws, file upload, XSS, CSRF. Bugs must be *realistic and subtle*, not obvious one-liners.
- **Technical writing**: clear scope docs, hints that teach, writeups that explain root cause and fix.
- **GitHub Actions**: matrix builds per lab, push to GHCR, generate `index.json`, sign with minisign.

---

## 8. Optional sub-agents (OpenCode `.opencode/agent/*.md`)

If the model supports agents, create these small roles. Otherwise follow the same roles yourself, in order.

- **planner**: reads the phase, lists the exact steps and files. Does not write code.
- **rust-dev**: writes and fixes Rust code in `launcher/`.
- **lab-builder**: builds vulnerable labs in `labs/`. Must follow the safety rules and `lab.yml` contract.
- **ui-dev**: Svelte/Tailwind UI following section 6 exactly.
- **reviewer**: after each phase, checks safety rules, runs the verification commands, and reports problems. Never edits code.

---

## 9. Verification (run after every step)

Rust:
```
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```
Labs:
```
docker compose -f labs/<lab>/docker-compose.yml config
docker compose -f labs/<lab>/docker-compose.yml up -d --build
curl -i http://127.0.0.1:<port>/health
docker compose -f labs/<lab>/docker-compose.yml down -v
```
UI:
```
pnpm install
pnpm check
pnpm build
pnpm tauri dev
```
A step is only "done" when these pass (for the parts that exist so far).

---

## 10. Things to download / install (tell the user if any is missing)

Required:
1. **Git** and **GitHub CLI** (`gh`)
2. **Rust** via rustup (stable, MSVC toolchain) + `cargo install tauri-cli --version "^2"`
3. **Visual Studio Build Tools** (C++ build tools workload) — needed by Rust on Windows
4. **WebView2 Runtime** (usually already on Windows 10/11)
5. **Node.js 20+** and **pnpm**
6. **Docker Desktop** (with WSL2 backend)
7. **Burp Suite Community** (to test the labs)

Nice to have:
- `minisign` (signing the lab index)
- `mkcert` (local HTTPS later)
- VS Code with rust-analyzer + Svelte extensions

---

## 11. PHASES

Do them in order. Stop after each one and report.

### Phase 0 — Setup
- Check all tools in section 10 (`rustc -V`, `cargo -V`, `node -v`, `pnpm -v`, `docker version`, `git --version`).
- Create repo skeleton from section 3, `README.md`, `LICENSE`, `.gitignore`.
- `git init`, first commit.
- **Done when:** the tree exists and every tool version is printed.

### Phase 1 — Core crate + lab format
- Cargo workspace with `launcher-core` and `bountylab-cli`.
- In `core`: structs for `lab.yml` (serde), loader that scans `labs/`, validation (required fields, unique ids, hashed flags only).
- Write `docs/lab-format.md` and `labs/_template/`.
- Unit tests for parsing valid and invalid labs.
- **Done when:** `cargo test` passes and `bountylab list` prints labs from the folder.

### Phase 2 — Docker control
- `bollard` integration: detect Docker, start/stop/reset a compose project for a lab, status, logs.
- `bountylab doctor`, `start`, `stop`, `reset`, `info`.
- Force `127.0.0.1` binding; refuse to start a lab whose compose file publishes ports on `0.0.0.0`.
- **Done when:** a dummy "hello" lab starts, responds on localhost, stops, and resets.

### Phase 3 — First real lab: PayNest
- Fictional fintech, Node/Express API + small web frontend + Postgres.
- Bugs (subtle, realistic): IDOR on invoices, JWT weakness, race condition on wallet transfer, IDOR + password reset chained to account takeover.
- Seed data, test accounts, scope README, hints, solution, report template, flags (hashed).
- **Done when:** all 4 bugs are exploitable by hand with Burp/curl and the app starts with `bountylab start paynest`.

### Phase 4 — Hostnames + proxy
- Caddy container routing `*.bountylab.local` to labs.
- `bountylab hosts add|remove` (asks for admin, shows exactly what it edits, reversible).
- Burp helper text: proxy address, how to scope the lab.
- **Done when:** `http://paynest.bountylab.local` works in a browser and through Burp.

### Phase 5 — Hints, flags, progress
- `hint`, `submit`, `solution` commands; SHA-256 flag check; progress file; points.
- **Done when:** submitting a correct flag marks the bug found; wrong flag is rejected; solution stays locked until all bugs found.

### Phase 6 — Updates + CI
- `index.json` format (lab id, version, image digest, signature).
- GitHub Actions: build lab images → push to GHCR → generate and sign `index.json` → attach to a Release.
- `bountylab update` downloads only new/changed labs and verifies the signature.
- **Done when:** pushing a new lab to GitHub makes it appear after `bountylab update`.

### Phase 7 — Desktop app (Tauri 2 + Svelte)
- Create `launcher/app`, reuse `launcher-core`.
- Implement every screen in section 6, both themes.
- Long actions (start, update) run async and stream progress events to the UI.
- Tauri capabilities: only the needed commands.
- **Done when:** the whole user flow (setup check → start lab → see scope → submit flag) works in the app.

### Phase 8 — Website
- SvelteKit static site: home, lab index (auto-built from `lab.yml`), docs, download page.
- Reuse the design tokens and components.
- **Done when:** it builds and deploys to GitHub Pages or Vercel.

### Phase 9 — Release hardening
- Windows installer (NSIS/MSI), SHA-256 checksums published, optional code signing.
- Security review of the launcher (path traversal in lab downloads, command injection, signature checks, hosts file edits).
- README with GIF demo, `CONTRIBUTING.md` (how others add labs), disclaimer, license.
- **Done when:** a clean Windows machine can install and run a lab following only the README.

### After v1 (do not start without being asked)
v2 Android labs · v3 Windows .exe labs (VM only) · v4 iOS labs · cloud labs (LocalStack) · community lab submissions.

---

## 12. Report format after each phase

```
Phase N: <name>
Changed: <files>
Verified: <commands + result>
Problems / decisions needed: <list or "none">
Next: Phase N+1 (waiting for go-ahead)
```

---

## START PROMPT (paste this into OpenCode)

```
You are the lead engineer for the project "BountyLab". Read AGENTS.md in this repo fully and follow it exactly.

Goal: a Rust + Tauri 2 + Svelte desktop app and CLI that runs realistic, intentionally vulnerable fake bug bounty labs locally in Docker, so students can practice with Burp Suite. v1 is web/API labs only.

Rules:
- Work on ONE phase at a time, starting with Phase 0.
- Make small steps, verify with real commands, show the output.
- Follow the safety rules, the locked tech stack, the lab.yml contract and the UI design system in AGENTS.md.
- Never start the next phase until I say "next".
- If something is missing (tool, permission, decision), stop and tell me exactly what.

Start now with Phase 0. First list the steps you will take, then do them.
```
