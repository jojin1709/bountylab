# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# Archiva — Scope & Rules

**Company:** Archiva Inc. (fictional) · **Difficulty:** medium · **Category:** saas

Archiva imports document archives (zip) and runs a preview worker over
job scripts. One bug, one chain: escape the extraction folder and get code
execution.

## In scope

- `http://127.0.0.1:18102`
- `http://archiva.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. No accounts are needed.
3. Submit flags with `bountylab submit archiva <flag>`.

## Flow

- `POST /api/import` (multipart, field `archive`) extracts a zip under `/docs/<batch>/`.
- `POST /api/jobs/run` loads every `.js` file in the jobs folder.
- Extracted documents are served at `/docs/<batch>/…`.

## Bug class

| CWE | Where to think |
|---|---|
| CWE-22 (path traversal) | the entry name during extraction |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18102` | Node.js + Express + adm-zip + multer (single container) |
