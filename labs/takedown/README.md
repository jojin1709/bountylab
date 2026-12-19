# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# TakeDown — Scope & Rules

**Company:** TakeDown Inc. (fictional) · **Difficulty:** hard · **Category:** web

Two hosts:

| Host | Port | What it is |
|---|---|---|
| `vault.takedown.bountylab.local` | `18104` | the vault app (loads a third-party widget) |
| `blog.takedown.bountylab.local` | `18105` | the abandoned widget host (unclaimed) |

The vault page loads `http://blog:8080/analytics.js` (the widget vendor,
reachable inside the lab network). The vendor is gone and the host is
**unclaimed** - anyone can claim what it serves.

## In scope

- `http://127.0.0.1:18104` and `http://127.0.0.1:18105`
- `http://vault.takedown.bountylab.local` and `http://blog.takedown.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks
- Hacking the bot's browser itself

## Rules

1. Only test these hosts.
2. No accounts are needed.
3. Submit flags with `bountylab submit takedown <flag>`.

## The admin bot

`POST /api/report` on the vault (`18104`) makes the admin open the vault in
a headless browser with an admin session cookie.

## Bug class

| CWE | Where to think |
|---|---|
| CWE-350 (reliance on reverse DNS / dangling reference) | who serves the widget |

## Stack

| Service | Port | Image |
|---|---|---|
| `vault` | `127.0.0.1:18104` | Node.js + Express + jsdom |
| `blog` | `127.0.0.1:18105` | Node.js + Express (the widget host) |
