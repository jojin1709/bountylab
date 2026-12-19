# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# MailForge — Scope & Rules

**Company:** MailForge Inc. (fictional) · **Difficulty:** hard · **Category:** saas

MailForge designs marketing emails: render an EJS template, browse saved
templates, keep your preferences in a cookie. Three bugs.

## In scope

- `http://127.0.0.1:18099`
- `http://mailforge.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit mailforge <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-1336 (template injection) | the preview |
| CWE-502 (deserialization) | the `prefs` cookie |
| CWE-639 (IDOR) | saved templates |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18099` | Node.js + Express + EJS + node-serialize (single container) |
