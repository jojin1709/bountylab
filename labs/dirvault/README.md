# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# DirVault — Scope & Rules

**Company:** DirVault Inc. (fictional) · **Difficulty:** medium · **Category:** saas

DirVault is an employee directory: a login form and a people search,
backed by a real LDAP server (running inside the container). Two bugs.

## In scope

- `http://127.0.0.1:18100`
- `http://dirvault.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Known accounts: `alice / Alice#2026`, `bob / Bob#2026`.
3. Submit flags with `bountylab submit dirvault <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-90 (LDAP injection) | the login filter, the people search |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18100` | Node.js + Express + ldapjs (LDAP server and client in one container) |
