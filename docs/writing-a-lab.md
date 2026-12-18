# Writing a lab

A lab is one folder under `labs/`. The loader reads every folder with a
`lab.yml` (folders starting with `_` or `.` are skipped).

## 1. Start from the template

```powershell
Copy-Item -Recurse labs/_template labs/mylab
```

```
labs/mylab/
├─ lab.yml              the contract (scope, accounts, bugs, hints)
├─ docker-compose.yml   the vulnerable stack (loopback ports only!)
├─ README.md            scope + rules shown to the player
├─ hints.md             human-readable hints (also in lab.yml)
├─ solution.md          writeup, locked until finished
├─ report-template.md   what a good report looks like
└─ src/                 the vulnerable app
```

## 2. `lab.yml`

See [lab-format.md](lab-format.md) for every field. Rules enforced by the
loader:

- `id` is a slug (`[a-z0-9-]`), unique across the folder
- `hosts` are bare hostnames ending in `.bountylab.local`
- each bug has a **sha256 hex** `flag_hash`, never the flag itself
- hint `bug` ids must exist

Generate a flag hash:

```powershell
$flag = "FLAG{your-secret-flag}"
$bytes = [Text.Encoding]::UTF8.GetBytes($flag)
[BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($bytes)).Replace("-","").ToLower()
```

The plain flag belongs in the lab's seed data (database, file, config) so the
player can *find* it, never in `lab.yml`, the README or hints.

## 3. `docker-compose.yml`

The launcher validates it before starting anything:

- every published port must be `127.0.0.1:host:container`
- no `privileged: true`, `network_mode: host`, `pid: host`
- no `devices`, no `cap_add: [ALL]/[SYS_ADMIN]`
- bind mounts must stay inside the lab folder (named volumes are fine)

Typical layout: `web` (frontend), `api` (backend), `db` (database, no
published ports). Route hostnames by naming the service after the hostname
label: `api.mylab.bountylab.local` → service `api`.

## 4. Make the bugs realistic

Good labs have subtle bugs, not one-line giveaways:

- missing ownership checks (IDOR / BOLA)
- JWT algorithm confusion or weak verification
- check-then-write race conditions
- leaked secrets in endpoints players are not supposed to see
- chains: a small leak + a second flaw = account takeover

Each bug must be reachable by hand with curl or Burp, and its flag must be
findable in the running app.

## 5. Docs

- `README.md` **must start with**:
  `# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.`
- `hints.md` mirrors the hints in `lab.yml` (one per bug, teaching-oriented).
- `solution.md` explains root cause, exploit steps and the fix per bug.
- `report-template.md` teaches players to write a real bug report.

## 6. Verify

```powershell
cd launcher
cargo run -p bountylab-cli -- list
cargo run -p bountylab-cli -- info mylab
cargo run -p bountylab-cli -- doctor
cargo run -p bountylab-cli -- start mylab
# exploit each bug by hand, then:
cargo run -p bountylab-cli -- submit mylab "FLAG{...}"
cargo run -p bountylab-cli -- logs mylab
cargo run -p bountylab-cli -- stop mylab
cargo run -p bountylab-cli -- reset mylab
```

Also run the Rust tests: the compose policy tests check every real lab file.

## 7. Publish

Push to `main`. The `publish labs` workflow builds images, packages the lab,
regenerates and signs `index.json`, and updates the rolling release. Players
get it with `bountylab update`. Bump `version:` in `lab.yml` when you change a
lab so existing installs pick it up.
