# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# MongoNest — Scope & Rules

**Company:** MongoNest Inc. (fictional) · **Difficulty:** medium · **Category:** saas

MongoNest stores notes in MongoDB. Login, search, and read notes by id.
Three bugs.

## In scope

- `http://127.0.0.1:18094`
- `http://mongonest.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks
- The `db` container (no published ports)

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit mongonest <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-943 (NoSQL injection) | the login body, the search query string |
| CWE-639 (IDOR) | note ids |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18094` | Node.js + Express + the official `mongodb` driver |
| `db` | none | MongoDB 7 (seeded by `src/db/init.js`) |
