# SocketChat — Solution

> Locked until every bug is found (or you give up). Unlock with
> `bountylab solution socketchat`.

Start with `bountylab start socketchat` and open `http://127.0.0.1:18098`
(or talk to `ws://127.0.0.1:18098/ws` with any WebSocket client).

Easiest client: the browser devtools console on the page:

```js
const s = new WebSocket('ws://127.0.0.1:18098/ws');
s.onmessage = (e) => console.log(e.data);
s.onopen = () => s.send(JSON.stringify({ type: 'join', channel: 'staff' }));
```

---

## 1. `ws-channel-no-authz` (high, CWE-862, 400 points)

**Root cause:** `join` returns any channel's history - there is no check that
you are staff.

```js
s.send(JSON.stringify({ type: 'join', channel: 'staff' }));
```

The history includes:

```
FLAG(w3bs0ck3t_ch4nn3l_n0_4uthz)
```

**Fix:** authenticate the socket (session cookie or signed token), authorize
per channel, and only send history the user may read.

---

## 2. `dm-channel-idor` (high, CWE-639, 400 points)

**Root cause:** DM channels are just ids (`dm-<from>-<to>`) and joining one
checks nothing.

```js
s.send(JSON.stringify({ type: 'join', channel: 'dm-2-3' }));
```

The admin's DM contains:

```
FLAG(dm_1d0r_by_ch4nn3l_1d)
```

**Fix:** derive the channel from the authenticated user, never from a client
string; or check membership before returning messages.
