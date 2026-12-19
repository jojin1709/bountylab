# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# BookNest — Scope & Rules

**Company:** BookNest Inc. (fictional) · **Difficulty:** medium · **Category:** web

BookNest is a tiny bookstore: search books, sign in, look at your orders.
Three bugs are planted, two of them classic SQL injection.

## In scope

- `http://127.0.0.1:18084`
- `http://booknest.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks
- The `db` container (no published ports)

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit booknest <flag>`.

## Bug classes

| CWE | Where |
|---|---|
| CWE-89 SQL injection | the search box, the login form |
| CWE-639 IDOR | the order detail endpoint |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18084` | Node.js + Express |
| `db` | none | PostgreSQL 16 (seeded by `src/db/init.sql`) |
