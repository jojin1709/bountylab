# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# Inboxly — Scope & Rules

**Company:** Inboxly Inc. (fictional) · **Difficulty:** medium · **Category:** saas

Inboxly is a tiny mail app with a password reset flow. The reset mail
contains an absolute link built from the request's host header, and the
admin's mail client opens it.

## In scope

- `http://127.0.0.1:18095`
- `http://inboxly.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test account: `alice@test.local / Alice#2026`.
3. Submit flags with `bountylab submit inboxly <flag>`.

## The victim

The admin (`admin@inboxly.test`) receives reset mails and clicks the link
about a second after it is sent. There is no way to log in as the admin.

## Bug class

| CWE | Where to think |
|---|---|
| CWE-640 (weak password recovery) + CWE-644 (host header) | how the reset link is built |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18095` | Node.js + Express (single container) |
