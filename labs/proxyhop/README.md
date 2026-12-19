# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# ProxyHop — Scope & Rules

**Company:** ProxyHop Inc. (fictional) · **Difficulty:** hard · **Category:** web

ProxyHop is an edge proxy in front of an internal app. The proxy blocks
`/admin/*`; the backend trusts the proxy completely. One bug: request
smuggling.

## In scope

- `http://127.0.0.1:18103`
- `http://proxyhop.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. No accounts are needed.
3. Submit flags with `bountylab submit proxyhop <flag>`.

## Architecture

```
you -> front proxy (127.0.0.1:18103) -> backend (127.0.0.1:8081, inside)
```

The proxy reads the first request line, blocks `/admin`, and then pipes
everything to the backend.

## Bug class

| CWE | Where to think |
|---|---|
| CWE-444 (HTTP request smuggling) | two parsers, one connection |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18103` | Node.js (raw `net` proxy + `http` backend in one container) |
