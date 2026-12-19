# Bug report — Hello Lab

> Template. Copy it per bug and fill it in. `bountylab submit` accepts the
> flag; this file is for the *report* half of the workflow.

## Summary

- **Lab:** Hello Lab
- **Bug id:** `say-hello`
- **Severity:** low
- **CWE:** CWE-200 (Exposure of Sensitive Information)
- **Points:** 10

## Affected asset

```
http://127.0.0.1:18080/
```

## Steps to reproduce

1. Start the lab (`bountylab start hello`).
2. Request the root endpoint.
3. Read the banner returned by the service.

## Impact

The endpoint discloses internal service text to anyone who can reach
the port. In a real deployment that is the first step of reconnaissance.

## Proof of concept

```
curl.exe -s http://127.0.0.1:18080/
```

## Recommendation

Do not expose internal service text; require authentication for
anything sensitive and bind to loopback only.

## Flag

```
FLAG{...}
```
