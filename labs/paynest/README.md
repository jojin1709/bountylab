# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# PayNest — Scope & Rules

**Company:** PayNest Inc. (fictional) · **Difficulty:** medium · **Category:** fintech

PayNest is a wallet and invoicing platform: users hold balances, send money to
each other, and receive invoices. The public API backs a small web frontend.

## In scope

- `http://paynest.bountylab.local` — web frontend
- `http://api.paynest.bountylab.local` — API
- `http://127.0.0.1:18081` — web frontend (direct, until hosts are configured)
- `http://127.0.0.1:18082` — API (direct, until hosts are configured)

## Out of scope

- Anything outside `*.bountylab.local` and `127.0.0.1:18081/18082`
- Denial of service, social engineering, physical attacks
- The `db` container (no published ports — never in scope)

## Rules

1. Only test the assets listed above.
2. Use the test accounts below — do not attack other users' data *except*
   where the lab intends it (the accounts exist to be attacked).
3. Find the bugs, submit the flags with `bountylab submit paynest <flag>`.
4. Write your report using `report-template.md`.

## Severity table

| Severity | Meaning | Example |
|---|---|---|
| critical | Full account/platform takeover | Auth bypass, RCE |
| high | Access to other users' data | IDOR, stored XSS |
| medium | Limited data exposure | Reflected XSS, CSRF |
| low | Minor info leak | Verbose errors, version disclosure |

## Test accounts

| Email | Password | Role |
|---|---|---|
| alice@test.local | Alice#2026 | user (start here) |
| bob@test.local | Bob#2026 | user (victim) |

> The admin account exists but its credentials are not disclosed — and its
> password reset is deliberately disabled.

## Stack

| Service | Port (loopback) | Image |
|---|---|---|
| `web` | `127.0.0.1:18081` | nginx static frontend, proxies `/api/` |
| `api` | `127.0.0.1:18082` | Node.js + Express |
| `db` | none | PostgreSQL 16 (seeded by `src/db/init.sql`) |

Everything binds `127.0.0.1` only; `bountylab start` refuses to run this lab
if any port is ever changed to publish on `0.0.0.0`.
