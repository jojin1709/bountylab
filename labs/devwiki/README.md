# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# DevWiki — Scope & Rules

**Company:** DevWiki Inc. (fictional) · **Difficulty:** medium · **Category:** web

A tiny internal notes wiki written in plain PHP and served by Apache.
Three classic PHP bugs.

## In scope

- `http://127.0.0.1:18089`
- `http://devwiki.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. There are no test accounts: everything is reachable unauthenticated.
3. Submit flags with `bountylab submit devwiki <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-98 (file inclusion) | the `page` parameter |
| CWE-502 (deserialization) | the `prefs` cookie |
| CWE-78 (command injection) | the notes search |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18089` | PHP 8.3 + Apache (official `php:apache` image) |
