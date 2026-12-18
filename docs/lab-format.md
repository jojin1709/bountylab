# Lab format (`lab.yml`)

Every lab lives in `labs/<lab-id>/` and MUST contain a `lab.yml` file in this format.
The launcher validates every lab on load; invalid labs are rejected with a list of all
problems found.

> **Flag rule:** `lab.yml` may only contain the **SHA-256 hash** of a flag, never the
> plain `FLAG{...}` string. The loader rejects any `lab.yml` that contains `FLAG{`.
> Plain flags belong only in `solution.md` (locked until the lab is finished).

## Folder conventions

| Rule | Meaning |
|---|---|
| One folder per lab | `labs/paynest/lab.yml`, `labs/paynest/docker-compose.yml`, ... |
| Folders starting with `_` are skipped | e.g. `labs/_template/` is never listed as a lab |
| Folders without `lab.yml` are ignored | stray files don't break `bountylab list` |
| Lab ids are unique across the whole folder | two labs may not share an `id` |

## Full example

```yaml
id: paynest                    # required, unique slug: [a-z0-9-], no leading/trailing dash
name: PayNest                  # required, display name
company: PayNest Inc. (fictional)  # required, always fictional
category: fintech              # required, free-form (fintech, social, ecommerce, ...)
difficulty: medium             # required: easy | medium | hard
version: 1                     # required, >= 1 (bump when the lab changes)
summary: Wallet and invoicing platform with a public API.  # required, one line

scope:                         # required
  in:                          # required, >= 1 entry (URLs shown to the player)
    - http://paynest.bountylab.local
    - http://api.paynest.bountylab.local
  out:                         # optional
    - anything outside *.bountylab.local

hosts:                         # required, >= 1 bare hostname (no http:// scheme)
  - paynest.bountylab.local
  - api.paynest.bountylab.local

accounts:                      # optional, but every real lab needs test accounts
  - { email: alice@test.local, password: "Alice#2026", role: user }
  - { email: bob@test.local,   password: "Bob#2026",   role: user }

bugs:                          # required, >= 1
  - id: idor-invoices          # required, unique slug within the lab
    title: IDOR on invoice endpoint   # required, non-empty
    severity: high             # required: low | medium | high | critical
    cwe: CWE-639               # required, format CWE-<number>
    points: 300                # required, > 0
    flag_hash: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"  # required, 64 hex chars
  - id: jwt-none
    title: JWT algorithm confusion
    severity: critical
    cwe: CWE-347
    points: 500
    flag_hash: "<sha256>"

hints:                         # optional
  - { bug: idor-invoices, text: "Look at how invoice IDs are generated." }
  #  ^ must reference an existing bug id
```

## Field reference

### Top level

| Field | Required | Rules |
|---|---|---|
| `id` | yes | slug: lowercase letters, digits, dashes; no leading/trailing dash |
| `name` | yes | non-empty |
| `company` | yes | non-empty, fictional only |
| `category` | yes | non-empty, free-form |
| `difficulty` | yes | `easy`, `medium`, or `hard` |
| `version` | yes | integer ≥ 1 |
| `summary` | yes | non-empty, one line |
| `scope` | yes | see below |
| `hosts` | yes | ≥ 1 bare hostname, no `://`, no empty entries |
| `accounts` | no | each needs `email`, `password`, `role`; emails unique |
| `bugs` | yes | ≥ 1 |
| `hints` | no | each needs `bug` (existing bug id) and non-empty `text` |
| `source` | no | `official` (default) or `community` |
| `author` | community only | required when `source: community`: a handle (letters, digits, `-`, `_`, max 39) |

Unknown top-level fields are **rejected** (catches typos like `diffficulty`).

### `scope`

- `in` (required): ≥ 1 non-empty target URL.
- `out` (optional): free-form descriptions.

### `bugs[]`

| Field | Rules |
|---|---|
| `id` | slug, unique within the lab |
| `title` | non-empty |
| `severity` | `low`, `medium`, `high`, `critical` |
| `cwe` | `CWE-<number>` (digits only after the dash) |
| `points` | integer > 0 |
| `flag_hash` | exactly 64 hex characters (sha256 of the flag, case-insensitive) |

## Creating a `flag_hash`

Generate the flag (e.g. `FLAG{some-unique-string}`), then hash it:

```powershell
# PowerShell (Windows)
[System.BitConverter]::ToString(
  [System.Security.Cryptography.SHA256]::Create().ComputeHash(
    [System.Text.Encoding]::UTF8.GetBytes("FLAG{some-unique-string}")
  )
).Replace("-","").ToLower()
```

```bash
# Python (any OS)
python -c "import hashlib; print(hashlib.sha256(b'FLAG{some-unique-string}').hexdigest())"
```

Store ONLY the 64-character digest in `flag_hash`.

## Validation errors

`bountylab` refuses to load a lab when any of these are violated:

- a required field is missing or empty
- an unknown field is present
- `id` / bug `id` is not a valid slug, or two labs share the same `id`
- two bugs share the same `id`
- `flag_hash` is not 64 hex characters, or the file contains `FLAG{`
- a hint references a bug id that does not exist
- `cwe` doesn't match `CWE-<number>`, `points` is 0, `version` is 0
- duplicate account emails, empty passwords

The error output lists **every** problem in the file at once, prefixed with the file path.
