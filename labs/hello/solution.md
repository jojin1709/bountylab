# Hello Lab — Solution

> Locked until every bug is found (or you give up). Unlock with
> `bountylab solution hello`.

## Bug: `say-hello` (low, CWE-200, 10 points)

The lab is a single `hashicorp/http-echo` container serving on
`http://127.0.0.1:18080`.

1. Start the lab and request the endpoint:

   ```powershell
   bountylab start hello
   curl.exe -s http://127.0.0.1:18080/
   ```

2. The banner text comes back:

   ```
   BountyLab hello lab is running on 127.0.0.1
   ```

3. The flag for this lab is:

   ```
   FLAG{hello-bountylab-smoke-test}
   ```

4. Submit it:

   ```powershell
   bountylab submit hello FLAG{hello-bountylab-smoke-test}
   ```

## Root cause

An intentionally over-shared service: the echo endpoint is the whole
"app", so anything it returns is exposed to anyone who can reach the port.
Real-world analogue: verbose banners and debug endpoints leaking
information.

## Fix

- Do not expose internal service text on public endpoints.
- Bind loopback only and require auth for anything sensitive.
