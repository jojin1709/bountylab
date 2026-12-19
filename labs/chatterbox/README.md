# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# ChatterBox — Scope & Rules

**Company:** ChatterBox Inc. (fictional) · **Difficulty:** hard · **Category:** social

ChatterBox is a small comment feed. A moderator (admin bot) reviews the
feed and reported pages in a real headless browser, with an admin
session. Two bugs: stored XSS and CSRF.

## In scope

- `http://127.0.0.1:18088`
- `http://chatterbox.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks
- Hacking the bot's browser itself

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit chatterbox <flag>`.

## How the bot works

`POST /api/report` (or the button on the feed) makes the moderator visit
the feed and `/attacker.html` with an admin cookie in a headless browser
(jsdom). Scripts run, resources load, and `fetch` carries the cookie.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-79 (stored XSS) | comments are rendered unescaped |
| CWE-352 (CSRF) | a state-changing GET in the admin area |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18088` | Node.js + Express + jsdom (single container) |
