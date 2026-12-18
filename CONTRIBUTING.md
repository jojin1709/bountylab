# Contributing to BountyLab

Thanks for helping! BountyLab is a Rust + Tauri 2 + Svelte 5 project that runs
intentionally vulnerable practice labs in Docker.

## Ground rules

- **Safety first.** Labs bind `127.0.0.1` only, always. Never add code that
  publishes on `0.0.0.0`, mounts host paths outside a lab folder, or runs
  arbitrary shell from lab files.
- **Fictional content only.** Fake companies, fake people, fake data, no real
  credentials, no real malware.
- **No plain flags in `lab.yml`, hints or the README.** Only `flag_hash`
  (sha256) is allowed there.

## Setup

```powershell
git clone https://github.com/jojin1709/bountylab
cd bountylab
# Rust: stable MSVC toolchain + Visual Studio C++ build tools
cd launcher
cargo build
# Desktop app + site (Node 20+, pnpm)
cd app; pnpm install
cd ..\..\site; pnpm install
```

## Before you push

```powershell
cd launcher
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

cd app
pnpm check
pnpm build
```

(Tauri builds also need `cargo build` inside `launcher/app/src-tauri`.)

## Adding a lab

See [docs/writing-a-lab.md](docs/writing-a-lab.md). In short: copy
`labs/_template`, fill in `lab.yml`, `docker-compose.yml`, docs, hints and a
solution, then verify with `bountylab list`, `bountylab start <lab>` and
`bountylab doctor`.

### Community labs

Labs contributed from outside the maintainer team must declare where they
come from in `lab.yml`:

```yaml
source: community
author: your-github-handle
```

The app and CLI show a `Community (@handle)` badge and a trust warning
before such a lab starts. Every community lab PR must follow
[.github/PULL_REQUEST_TEMPLATE/new_lab.md](.github/PULL_REQUEST_TEMPLATE/new_lab.md),
which certifies:

- no malware, crypto-miners, host-escape payloads or host filesystem mounts
- no external network callbacks (the compose sandbox enforces this)
- the lab is licensed under MIT
- the compose file passes the sandbox policy (`bountylab doctor`)

All labs are provided **as-is** with no warranty: see
[DISCLAIMER.md](DISCLAIMER.md).

## Commit style

Small commits with clear messages: `feat:`, `fix:`, `docs:`, `chore:`.

## Reporting security issues

The *labs* are intentionally vulnerable (that is the point). Problems with
the *launcher* (e.g. a lab file escaping its sandbox, signature bypass, hosts
file misuse) are serious: open a private report via GitHub Security Advisories
instead of a public issue.
