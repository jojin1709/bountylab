# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# UserFirst — Scope & Rules

**Company:** UserFirst Inc. (fictional) · **Difficulty:** medium · **Category:** saas

UserFirst is a tiny user API: profiles, an update endpoint and a user
list. Three API-security bugs.

## In scope

- `http://127.0.0.1:18091`
- `http://userfirst.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit userfirst <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-639 (BOLA) | the user detail endpoint |
| CWE-213 (excessive data exposure) | the user list response |
| CWE-915 (mass assignment) | the profile update |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18091` | Node.js + Express (single container, in-memory data) |
