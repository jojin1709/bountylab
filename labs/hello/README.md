# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# Hello Lab — smoke test

**Company:** Hello Labs Inc. (fictional) · **Difficulty:** easy · **Category:** web

This is BountyLab's **dummy lab**. It runs a single `hashicorp/http-echo`
container that answers on `http://127.0.0.1:18080` and exists to verify the
launcher end to end:

```powershell
bountylab start hello     # build/pull, start, print URLs
bountylab info hello      # scope, hosts, bugs
bountylab logs hello      # container logs
bountylab stop hello      # stop (data kept)
bountylab reset hello     # wipe + start fresh
```

## In scope

- `http://127.0.0.1:18080`

## Out of scope

- Anything outside `127.0.0.1:18080`

## The "bug"

Fetch the banner and submit the flag you find there with
`bountylab submit hello <flag>` (flag submission arrives in Phase 5).

## Safety

- The published port is hard-bound to `127.0.0.1` in `docker-compose.yml`;
  the launcher refuses to start any lab whose compose file publishes on
  `0.0.0.0`.
- No data volumes, no credentials, nothing persistent.
