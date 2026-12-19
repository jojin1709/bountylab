# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# AuthGate — Scope & Rules

**Company:** AuthGate Inc. (fictional) · **Difficulty:** hard · **Category:** saas

AuthGate is an OAuth provider with PKCE support and an admin bot. The
callback page hands the authorization code to third-party scripts, and the
token endpoint does not actually verify the PKCE verifier.

## In scope

- `http://127.0.0.1:18101`
- `http://authgate.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks
- Hacking the bot's browser itself

## Rules

1. Only test this host.
2. Test account: `alice@test.local / Alice#2026`.
3. Submit flags with `bountylab submit authgate <flag>`.

## OAuth flow

```
GET /oauth/authorize?response_type=code&redirect_uri=http://127.0.0.1:18101/callback&code_challenge=<x>
  -> 302 /callback?code=...
POST /oauth/token   (code=..., code_verifier=... optional)
  -> { access_token }
GET /api/admin/flag   (Authorization: Bearer <token>)
```

The admin bot opens reported URLs with an admin session:
`POST /api/report {"url": "http://127.0.0.1:18101/..."}`.

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18101` | Node.js + Express + jsdom (single container) |
