# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# TokenTavern — Scope & Rules

**Company:** TokenTavern Inc. (fictional) · **Difficulty:** hard · **Category:** saas

TokenTavern issues JWT session tokens. Over the years the admin API grew
three panels, each with its own token-verification middleware - and each
with its own mistake.

## In scope

- `http://127.0.0.1:18090`
- `http://tokentavern.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit tokentavern <flag>`.

## Endpoints

| Panel | Route |
|---|---|
| legacy | `GET /api/admin/users?token=…` |
| standard | `GET /api/admin/audit?token=…` |
| SSO | `GET /api/admin/billing?token=…` |

Log in with `POST /api/login` to get a valid token and decode it (base64url).

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-347 (improper signature verification) | legacy + SSO panels |
| CWE-22 (path traversal) | the `kid` header |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18090` | Node.js + Express (single container) |
