# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# ShopKart — Scope & Rules

**Company:** ShopKart Inc. (fictional) · **Difficulty:** hard · **Category:** ecommerce

ShopKart is a small storefront API: products, orders, receipts and a
"fetch this image for me" proxy. Four bugs are planted, each from a
modern CWE class.

## In scope

- `http://127.0.0.1:18083`
- `http://shopkart.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test accounts: `alice@test.local / Alice#2026`, `bob@test.local / Bob#2026`.
3. Submit flags with `bountylab submit shopkart <flag>`.

## Bugs to find (CWE classes)

| Bug class | Where to think |
|---|---|
| CWE-639 (IDOR) | order objects belong to someone |
| CWE-918 (SSRF) | a proxy that trusts any URL |
| CWE-22 (path traversal) | a file name joined onto a folder |
| CWE-1321 (prototype pollution) | a recursive merge of user input |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18083` | Node.js + Express (single container, in-memory data) |

The internal metrics service listens on `127.0.0.1:9000` **inside** the
container and is not meant to be reachable from outside.
