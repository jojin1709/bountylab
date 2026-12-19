# INTENTIONALLY VULNERABLE. Run locally only. Never expose to the internet.

# CouponKart — Scope & Rules

**Company:** CouponKart Inc. (fictional) · **Difficulty:** medium · **Category:** ecommerce

A working little storefront: products, cart, a coupon field, checkout and
orders. Your balance is $100. Three business-logic bugs.

## In scope

- `http://127.0.0.1:18093`
- `http://couponkart.bountylab.local`

## Out of scope

- Anything outside the above
- Denial of service, social engineering, physical attacks

## Rules

1. Only test this host.
2. Test account: `alice@test.local / Alice#2026`.
3. Submit flags with `bountylab submit couponkart <flag>`.

## Bug classes

| CWE | Where to think |
|---|---|
| CWE-840 (business logic) | cart quantities |
| CWE-602 (client-side enforcement) | checkout |
| CWE-362 (race condition) | coupons |

## Stack

| Service | Port | Image |
|---|---|---|
| `web` | `127.0.0.1:18093` | Node.js + Express (single container, in-memory data) |
