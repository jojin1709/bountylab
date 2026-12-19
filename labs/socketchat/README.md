# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# SocketChat — Scope & Rules

**Company:** SocketChat Inc. (fictional) · **Difficulty:** medium · **Category:** social

SocketChat is a realtime chat served over WebSockets (`/ws`). The socket
protocol is JSON messages: `identify`, `join`, `msg`.

## In scope

- `http://127.0.0.1:18098`
- `ws://127.0.0.1:18098/ws`
- `http://socketchat.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. No accounts are needed (that is part of the problem).
3. Submit flags with `bountylab submit socketchat <flag>`.

## Protocol

```json
{"type":"identify","userId":1}
{"type":"join","channel":"general"}
{"type":"msg","text":"hello"}
```

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-862 (missing authorization) | joining channels |
| CWE-639 (IDOR) | direct-message channel ids |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18098` | Node.js + Express + `ws` (single container) |
