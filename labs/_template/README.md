# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# <Lab name> — Scope & Rules

**Company:** MyLab Inc. (fictional)
**Difficulty:** easy · **Category:** web

## In scope

- `http://mylab.bountylab.local`

## Out of scope

- Anything outside `*.bountylab.local`
- Denial of service, social engineering, physical attacks

## Rules

1. Only test assets listed above.
2. Use the test accounts below — do not attack other users' data.
3. Find the bugs, submit the flags with `bountylab submit my-lab <flag>`.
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
| alice@test.local | Alice#2026 | user |
