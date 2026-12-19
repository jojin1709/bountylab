# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# Snippetly — Scope & Rules

**Company:** Snippetly Inc. (fictional) · **Difficulty:** medium · **Category:** web

Snippetly shares code snippets. It has a search box, a hash router, an
admin bot and a JS bundle. Two bugs.

## In scope

- `http://127.0.0.1:18096`
- `http://snippetly.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks
- Hacking the bot's browser itself

## Rules

1. Only test this host.
2. Test account: `alice@test.local / Alice#2026`.
3. Submit flags with `bountylab submit snippetly <flag>`.

## The admin bot

`POST /api/report` with `{"url": "http://127.0.0.1:18096/..."}` makes the
admin open that URL (headless browser, admin cookie, scripts run).

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-79 (XSS) | the search page reflects your input |
| CWE-540 (secrets in source) | the frontend bundle |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18096` | Node.js + Express + jsdom (single container) |
