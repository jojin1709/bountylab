# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# CloudCorp — Scope & Rules

**Company:** CloudCorp Inc. (fictional) · **Difficulty:** hard · **Category:** saas

CloudCorp is a small cloud dashboard with its **own OAuth provider**, an
admin moderator bot and a billing API. Three bugs.

## In scope

- `http://127.0.0.1:18092`
- `http://cloudcorp.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks
- Hacking the bot's browser itself

## Rules

1. Only test this host.
2. Test account: `alice@test.local / Alice#2026`.
3. Submit flags with `bountylab submit cloudcorp <flag>`.

## The OAuth flow

```
GET /oauth/authorize?client_id=web&redirect_uri=http://127.0.0.1:18092/callback&response_type=code&scope=read
  -> 302 /callback?code=...
POST /oauth/token  (code=...)
  -> { access_token }
GET /api/me  with  Authorization: Bearer <token>
```

Registered redirect: `http://127.0.0.1:18092/callback`.

## The admin bot

`POST /api/report` with `{"url": "http://127.0.0.1:18092/..."}` makes the
admin open that URL with an admin session (a real browser follows the
redirect and runs the page).

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-601 (open redirect) | how the redirect_uri is validated |
| CWE-269 (improper privilege management) | the `scope` parameter |
| CWE-639 (IDOR) | invoices |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18092` | Node.js + Express + jsdom (single container) |
