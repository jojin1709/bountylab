# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# NoteLocker — Scope & Rules

**Company:** NoteLocker Inc. (fictional) · **Difficulty:** hard · **Category:** saas

NoteLocker keeps your notes and surrounds them with helpful little
features: a greeting generator, an XML importer and a link preview.
Three bugs, three modern CWE classes.

## In scope

- `http://127.0.0.1:18087`
- `http://notelocker.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit notelocker <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-1336 (template injection) | the greeting generator |
| CWE-611 (XXE) | the XML importer |
| CWE-918 (SSRF) | the link preview |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18087` | Python + FastAPI + Jinja2 + lxml (single container) |
