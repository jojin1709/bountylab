# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# NewsByte — Scope & Rules

**Company:** NewsByte Inc. (fictional) · **Difficulty:** hard · **Category:** web

NewsByte is a news site behind a small page cache. An admin bot reads the
homepage. One bug, one chain: poison the cache, own the admin.

## In scope

- `http://127.0.0.1:18097`
- `http://newsbyte.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks
- Hacking the bot's browser itself

## Rules

1. Only test this host.
2. No test accounts are needed.
3. Submit flags with `bountylab submit newsbyte <flag>`.

## The bot

`POST /api/report` (JSON, optional `{"url": "..."}`) makes the admin open the
homepage (or the given URL) in a headless browser with an admin cookie.

## Debug helpers

- `GET /debug/cache` shows the cache entries (path, age, preview).
- Responses carry `X-Cache: HIT|MISS`.

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18097` | Node.js + Express + jsdom (single container) |
