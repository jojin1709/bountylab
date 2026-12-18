# Vulnerability Report — <Lab name>

**Title:** <one line, e.g. "IDOR on /api/invoices allows reading other users' invoices">
**Severity:** <low | medium | high | critical>
**CWE:** CWE-xxx
**Reporter:** <your name>
**Date:** <YYYY-MM-DD>

## Summary

What is wrong, in 2–3 sentences.

## Affected endpoint(s)

- `METHOD http://host/path` (e.g. `GET http://paynest.bountylab.local/api/invoices/123`)

## Steps to reproduce

1. Log in as `alice@test.local`.
2. ...
3. Observe that ...

Include the request/response (Burp: right-click → Copy to file).

## Proof of concept

The flag you submitted: `FLAG{...}`

## Impact

Who can abuse this, and what do they gain?

## Recommended fix

Concrete code-level remediation (e.g. "check invoice ownership against the session user
before returning the record").
