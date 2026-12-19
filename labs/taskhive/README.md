# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# TaskHive — Scope & Rules

**Company:** TaskHive Inc. (fictional) · **Difficulty:** hard · **Category:** saas

TaskHive is a tiny task manager with a **GraphQL API**. The whole frontend is
the GraphiQL IDE at `/graphql`, so every bug is found by writing queries.

## In scope

- `http://127.0.0.1:18085`
- `http://taskhive.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit taskhive <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-200 | introspection shows more than the docs |
| CWE-639 | object lookups by id |
| CWE-307 | repeated attempts against a short secret |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18085` | Node.js + Express + GraphQL (in-memory data) |
