## New lab

**Lab id:** `...` · **Author:** @... · **Source:** community

### Checklist (all required)

- [ ] `lab.yml` sets `source: community` and `author: <my-github-handle>`
- [ ] The lab is **licensed under MIT** and I own / have the right to contribute it
- [ ] `docker-compose.yml` passes the sandbox policy
      (`bountylab doctor` or `cargo test -p launcher-core`)
- [ ] The lab contains **no malware, crypto-miners, or host-escape payloads**
- [ ] The lab does **not** mount host filesystem paths
      (no `/`, `C:\`, `/var/run/docker.sock`, `~`, etc.)
- [ ] The lab makes **no external network callbacks**
      (services are attached to an `internal: true` network)
- [ ] Ports bind `127.0.0.1` only
- [ ] `lab.yml` contains **hashed flags only** (`flag_hash`, never `FLAG{...}`)
- [ ] The README starts with *"INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet."*
- [ ] All companies, people and data are fictional
- [ ] I verified `bountylab list`, `bountylab info <lab>` and `bountylab start <lab>`

### What the lab teaches

Bug classes, difficulty, and anything a reviewer should know.

### Trust & liability

I understand community labs are distributed **"as-is" without warranty**
(see [DISCLAIMER.md](../../DISCLAIMER.md)) and are reviewed before merge but
run at the user's own risk.
