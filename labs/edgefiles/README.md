# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# EdgeFiles — Scope & Rules

**Company:** EdgeFiles Inc. (fictional) · **Difficulty:** medium · **Category:** web

EdgeFiles is a static host behind nginx: a marketing site, customer file
downloads, nightly backups and a private location that is only supposed to
be served through the app. Three nginx-flavoured bugs.

## In scope

- `http://127.0.0.1:18106`
- `http://edgefiles.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. No accounts are needed.
3. Submit flags with `bountylab submit edgefiles <flag>`.

## Architecture

```
you -> nginx (127.0.0.1:18106)
         /        marketing site (public/)
         /files   customer files (alias)
         /backup/ nightly backups (autoindex)
         /private/ internal only (served via X-Accel-Redirect)
         /api/    -> the Node app (internal network)
```

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-22 | the alias location |
| CWE-548 | directory listing |
| CWE-73 | the X-Accel-Redirect header |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18106` | nginx 1.27 (custom config) |
| `app` | internal | Node.js + Express |
