# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# DocDrop — Scope & Rules

**Company:** DocDrop Inc. (fictional) · **Difficulty:** hard · **Category:** saas

DocDrop is a small team file-sharing service: upload files, download them,
and let the thumbnail pipeline preview them. Three bugs, one of them
serious.

## In scope

- `http://127.0.0.1:18086`
- `http://docdrop.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit docdrop <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-639 | file metadata belongs to someone |
| CWE-22 | a name joined onto a folder |
| CWE-434 | what happens to the files you upload |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18086` | Node.js + Express + multer (single container) |
