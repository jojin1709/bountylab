<p align="center">
  <img src="docs/assets/icon.png" width="120" height="120" alt="BountyLab icon" />
</p>

<h1 align="center">BountyLab</h1>

<p align="center"><em>Practice real bug bounty hunting — locally.</em></p>

<p align="center"><em>A free, open-source desktop app + CLI for bug bounty practice labs: hands-on security labs, scoped and scored like a real program, running locally in Docker.</em></p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-1d1d1f?style=flat-square" alt="MIT License"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-stable-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust stable"></a>
  <a href="https://v2.tauri.app/"><img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2"></a>
  <a href="https://gitgem.org/github/jojin1709/bountylab"><img src="https://gitgem.org/api/badge/github/jojin1709/bountylab.svg" alt="GitGem"></a>
  <a href="https://trendshift.io/repositories/425749"><img src="https://img.shields.io/badge/Trendshift-jojin1709%2Fbountylab-6e40c9?style=flat-square" alt="Trendshift"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20first-214fc4?style=flat-square" alt="Platform: Windows first">
  <br>
  <a href="https://github.com/jojin1709/bountylab/stargazers"><img src="https://img.shields.io/github/stars/jojin1709/bountylab?style=social" alt="GitHub stars"></a>
  <a href="https://github.com/sponsors/jojin1709"><img src="https://img.shields.io/github/sponsors/jojin1709?style=social&label=Sponsor" alt="GitHub Sponsors"></a>
</p>

<p align="center">Rust + Tauri 2 + Svelte 5 · Docker labs bound to <code>127.0.0.1</code> only · Flags verified by SHA-256 · Fictional companies only</p>

<p align="center">
  <a href="https://www.youtube.com/watch?v=LcvTwNUdfDI">
    <img src="https://img.youtube.com/vi/LcvTwNUdfDI/hqdefault.jpg" alt="Watch the BountyLab demo" width="560" />
  </a>
  <br />
  <a href="https://www.youtube.com/watch?v=LcvTwNUdfDI">▶ Watch the demo on YouTube</a>
</p>

<p align="center">
  <a href="https://jojin1709.github.io/bountylab/">Website</a> ·
  <a href="docs/lab-format.md">Lab format</a> ·
  <a href="docs/writing-a-lab.md">Write a lab</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://github.com/jojin1709/bountylab/issues">Issues</a>
</p>

<p align="center">Made in India 🇮🇳 by <a href="https://github.com/jojin1709">JOJIN JOHN</a> · <a href="https://github.com/sponsors/jojin1709">❤️ Sponsor me</a> · <a href="https://www.linkedin.com/in/jojin-john/">LinkedIn</a></p>

<sub><strong>INTENTIONALLY VULNERABLE.</strong> Labs run locally on <code>127.0.0.1</code> only. Never expose them to the internet. For educational use only.</sub>

---

## Why BountyLab

- **Realistic programs** — every lab is a fictional company with a scope page (in/out of scope, rules, severity table), a vulnerable web app + API, test accounts, and several subtle, chainable bugs (IDOR, JWT flaws, race conditions, broken password reset, …).
- **Your real toolchain** — labs run in Docker, so you practice with Burp Suite / curl exactly like on a live HackerOne or Bugcrowd engagement.
- **Flags, points, hints, writeups** — submit SHA-256-verified flags for points, reveal hints one at a time, and unlock the full solution only after every bug is found (or you confirm you give up).
- **Safe by construction** — labs bind to `127.0.0.1` only, `lab.yml` may never contain a plain flag (the loader rejects `FLAG{`), and the launcher only talks to the Docker API — never arbitrary shell from lab files. Containers run unprivileged with dropped capabilities, pid/memory/CPU limits and no host mounts.
- **Official vs. community** — labs declare `source: official|community`; community labs show the author and a trust warning before they start.
- **Desktop app + CLI** — a clean, Apple-style Tauri 2 + Svelte 5 UI (light & dark from day one) on top of a fully scriptable Rust CLI.

> Built by **JOJIN JOHN** because real practice is gated and expensive: you need permission, a target and a safe place to make mistakes.
> Connect on [LinkedIn](https://www.linkedin.com/in/jojin-john/).

---

---

## Labs

| Lab | Category | Difficulty | Bugs (CWE) |
| --- | --- | --- | --- |
| **Hello Lab** | web | easy | 1: information disclosure (CWE-200) |
| **PayNest** | fintech | medium | 4: IDOR (CWE-639), JWT confusion (CWE-347), transfer race (CWE-362), reset-token IDOR (CWE-639) |
| **ShopKart** | ecommerce | hard | 4: order IDOR (CWE-639), SSRF (CWE-918), path traversal (CWE-22), prototype pollution (CWE-1321) |
| **BookNest** | web | medium | 3: SQL injection in search (CWE-89), SQL injection login bypass (CWE-89), order IDOR (CWE-639) |
| **TaskHive** | saas | hard | 3: GraphQL introspection leak (CWE-200), task IDOR (CWE-639), batched PIN brute-force (CWE-307) |
| **DocDrop** | saas | hard | 3: file metadata IDOR (CWE-639), download path traversal (CWE-22), upload→plugin code execution (CWE-434) |
| **NoteLocker** | saas | hard | 3: Jinja SSTI (CWE-1336), XXE (CWE-611), SSRF (CWE-918) |
| **ChatterBox** | social | hard | 2: stored XSS executed by an admin bot (CWE-79), CSRF via a state-changing GET (CWE-352) |
| **DevWiki** | web | medium | 3: local file inclusion (CWE-98), PHP object injection → webshell (CWE-502), command injection (CWE-78) |
| **TokenTavern** | saas | hard | 3: alg=none accepted (CWE-347), `kid` path traversal (CWE-22), `jku` header trust (CWE-347) |
| **UserFirst** | saas | medium | 3: user-object BOLA (CWE-639), excessive data exposure (CWE-213), mass assignment to admin (CWE-915) |
| **CloudCorp** | saas | hard | 3: OAuth redirect_uri prefix bypass (CWE-601), scope escalation (CWE-269), invoice IDOR (CWE-639) |
| **CouponKart** | ecommerce | medium | 3: negative cart quantity (CWE-840), client-sent checkout price (CWE-602), coupon race (CWE-362) |
| **MongoNest** | saas | medium | 3: NoSQL login bypass (CWE-943), search operator injection (CWE-943), note IDOR (CWE-639) |
| **Inboxly** | saas | medium | 1: host-header password-reset poisoning (CWE-640/644) |
| **Snippetly** | web | medium | 2: reflected XSS in search (CWE-79), admin key in the JS bundle (CWE-540) |
| **NewsByte** | web | hard | 1: cache poisoning via X-Forwarded-Host → admin bot XSS (CWE-525) |
| **SocketChat** | social | medium | 2: WebSocket channel without authorization (CWE-862), DM channel IDOR (CWE-639) |
| **MailForge** | saas | hard | 3: EJS SSTI (CWE-1336), node-serialize cookie RCE (CWE-502), template IDOR (CWE-639) |
| **DirVault** | saas | medium | 2: LDAP injection in login (CWE-90), LDAP injection in search (CWE-90) |
| **AuthGate** | saas | hard | 1: OAuth PKCE downgrade + code leak to third-party scripts (CWE-287) |
| **Archiva** | saas | medium | 1: zip-slip into an executed jobs folder (CWE-22) |
| **ProxyHop** | web | hard | 1: CL.TE request smuggling past the proxy check (CWE-444) |
| **TakeDown** | web | hard | 1: subdomain takeover of a dangling widget host → admin session theft (CWE-350) |
| **EdgeFiles** | web | medium | 3: nginx alias traversal (CWE-22), backup autoindex (CWE-548), X-Accel-Redirect abuse (CWE-73) |

More labs arrive through `bountylab update` (the signed index) and community contributions.

---

## Quick start

**Prerequisites:** [Git](https://git-scm.com/), [Rust](https://rustup.rs/) (stable — MSVC toolchain on Windows) and Docker Desktop to run the labs.

```powershell
git clone https://github.com/jojin1709/bountylab.git
cd bountylab\launcher
cargo test --workspace                          # 93 tests
cargo run -p bountylab-cli -- list              # scan labs/ and print the table
```

```text
ID           NAME         CATEGORY   DIFFICULTY  BUGS  POINTS
archiva      Archiva      saas       medium      0/1   600
authgate     AuthGate     saas       hard        0/1   600
booknest     BookNest     web        medium      0/3   1200
chatterbox   ChatterBox   social     hard        0/2   900
cloudcorp    CloudCorp    saas       hard        0/3   1200
couponkart   CouponKart   ecommerce  medium      0/3   1200
devwiki      DevWiki      web        medium      0/3   1300
dirvault     DirVault     saas       medium      0/2   900
docdrop      DocDrop      saas       hard        0/3   1200
edgefiles    EdgeFiles    web        medium      0/3   1050
hello        Hello Lab    web        easy        0/1   10
inboxly      Inboxly      saas       medium      0/1   600
mailforge    MailForge    saas       hard        0/3   1300
mongonest    MongoNest    saas       medium      0/3   1200
newsbyte     NewsByte     web        hard        0/1   600
notelocker   NoteLocker   saas       hard        0/3   1300
paynest      PayNest      fintech    medium      0/4   1700
proxyhop     ProxyHop     web        hard        0/1   600
shopkart     ShopKart     ecommerce  hard        1/4   1550
snippetly    Snippetly    web        medium      0/2   750
socketchat   SocketChat   social     medium      0/2   800
takedown     TakeDown     web        hard        0/1   600
taskhive     TaskHive     saas       hard        0/3   1200
tokentavern  TokenTavern  saas       hard        0/3   1500
userfirst    UserFirst    saas       medium      0/3   1200

25 lab(s), 25060 total points, 500 earned
```

---

## CLI commands (v1)

| Command | What it does | Status |
| --- | --- | --- |
| `bountylab list` | Show all labs (id, category, difficulty, bugs, points) | ✅ |
| `bountylab doctor` | Check Docker, WSL2, ports, permissions | ✅ |
| `bountylab info <lab>` | Scope, rules, test accounts | ✅ |
| `bountylab start <lab>` | Pull images, start containers, print scope + URLs | ✅ |
| `bountylab stop <lab>` / `reset <lab>` | Stop containers / wipe data and restart fresh | ✅ |
| `bountylab logs <lab>` | Recent container logs | ✅ |
| `bountylab dev <lab>` | Start a lab and open it in your browser | ✅ |
| `bountylab hint <lab>` | Reveal the next hint (one at a time) | ✅ |
| `bountylab submit <lab> <flag>` | Verify a flag (SHA-256), award points | ✅ |
| `bountylab solution <lab>` | Unlock the writeup after all bugs are found | ✅ |
| `bountylab update` | Download new labs from the signed GitHub index | ✅ |
| `bountylab hosts add\|remove\|status` | Manage `*.bountylab.local` entries + Caddy proxy (asks for admin, always reversible) | ✅ |

Progress lives in `~/.bountylab/progress.json`. Nothing is sent anywhere.

---

## Lab format

Each lab is one folder with a `lab.yml` contract — required fields, unique ids, and **hashed flags only** (the loader rejects any `lab.yml` containing `FLAG{`):

```yaml
id: paynest
name: PayNest
company: PayNest Inc. (fictional)
difficulty: medium          # easy | medium | hard
hosts: [paynest.bountylab.local]
source: official            # official | community (community requires author)
bugs:
  - id: idor-invoices
    title: IDOR on invoice endpoint
    severity: high          # low | medium | high | critical
    cwe: CWE-639
    points: 300
    flag_hash: "<sha256 of the flag>"
```

Full contract: **[docs/lab-format.md](docs/lab-format.md)** · copy **[labs/_template/](labs/_template/)** to start a new lab.

---

## Architecture

```mermaid
flowchart LR
    CLI["bountylab CLI (clap)"] --> CORE["launcher-core (lab.yml model + loader + validation)"]
    APP["Tauri 2 + Svelte 5 app"] --> CORE
    CORE --> DOCK["bollard → Docker / Compose"]
    DOCK --> LABS["labs/* containers on 127.0.0.1"]
    CORE --> PROG["~/.bountylab/progress.json"]
```

| Crate / folder | Responsibility |
| --- | --- |
| [`launcher/core`](launcher/core) | `lab.yml` data model, validation rules, folder loader, compose sandbox policy, Docker control, updates, progress (`thiserror`). |
| [`launcher/cli`](launcher/cli) | `bountylab` binary (`clap` + `colored`): every command from the table above. |
| `launcher/app` | Tauri 2 + Svelte 5 desktop UI (same core, async commands + progress events). |
| [`site/`](site) | Static SvelteKit website deployed to GitHub Pages. |
| [`labs/`](labs) | One folder per lab: `lab.yml`, compose file, scope README, hints, locked solution, report template. |
| [`docs/`](docs) | Lab format contract, lab authoring, publishing and the security review. |

---

## Safety rules

1. Labs bind to **`127.0.0.1` only** — never `0.0.0.0`, never LAN or internet.
2. **Fictional companies only** — no real company names, real data, or real credentials. Bug *patterns* are rebuilt from scratch.
3. **No plain flags in `lab.yml`** — only SHA-256 hashes; plain flags live only in the locked `solution.md`.
4. **No real malware** — vulnerabilities stay inside the lab containers and never damage the host.
5. Every lab README starts with: *"INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet."*
6. **Sandboxed containers** — the launcher refuses any lab that skips `no-new-privileges`, `cap_drop: ALL`, pid/memory/CPU limits, host mounts, host namespaces or an internal network for services without published ports (see [docs/security-review.md](docs/security-review.md)).

---

## Credits & thanks

Built and maintained by **[JOJIN JOHN](https://github.com/jojin1709)**.

Standing on the shoulders of:

- **Rust** & **Cargo** · **Tauri 2** and **Wry/WebView2** for the desktop shell
- **Svelte 5 / SvelteKit** and **Vite** for the app and this website
- **Docker & Compose**, **Caddy** for the hostname proxy
- **Bollard** (Docker API for Rust), **minisign** for update signing
- The lab stacks: **Node/Express**, **PostgreSQL**, **nginx**
- **Geist** & **Geist Mono** fonts, **lucide** icons
- Everyone who tries the labs and reports what's confusing

## License & policies

BountyLab's launcher is **MIT** — see [LICENSE](LICENSE). Lab content is for **educational use only**.

- [LICENSE](LICENSE) · [DISCLAIMER.md](DISCLAIMER.md) (no warranty, no liability) · [PRIVACY.md](PRIVACY.md) · [TERMS.md](TERMS.md) · [SECURITY.md](SECURITY.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [SUPPORT.md](SUPPORT.md) · [CHANGELOG.md](CHANGELOG.md)
- [AGENTS.md](AGENTS.md) (internal build brief) · [CONTRIBUTING.md](CONTRIBUTING.md) · [docs/lab-format.md](docs/lab-format.md) · [docs/writing-a-lab.md](docs/writing-a-lab.md)

<p align="center">
  <sub>Developed by <strong>JOJIN JOHN</strong> · <a href="mailto:jojinn1709@gmail.com">jojinn1709@gmail.com</a> · All companies and programs in labs are fictional. Not affiliated with any bug bounty platform.</sub>
</p>
