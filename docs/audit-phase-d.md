# Phase D test report (lab hardening)

Per-lab results of the Phase D hardening (non-root, read-only filesystem).
Each lab is started, its published port curled, then stopped.
A lab that breaks is fixed, not skipped.

Environment: Windows 11, Docker Desktop 29.x, BountyLab CLI from `audit-fixes`.

## Legend

- **start**: `bountylab start <id>` reported the lab running.
- **HTTP**: `curl` of the lab's published loopback port.
- **non-root**: the container runs as `node` (Node labs) or the image's user.
- **read-only**: `read_only: true` with tmpfs for every writable directory.

## Batch 1 - in-memory Node labs + hello

| Lab | Port | start | HTTP | non-root | read-only | Notes |
|---|---|---|---|---|---|---|
| hello | 18080 | ✅ | 200 | n/a (http-echo image) | ✅ tmpfs /tmp | image-based lab |
| chatterbox | 18088 | ✅ | 200 | ✅ `USER node` | ✅ tmpfs /tmp | node:22-alpine |
| userfirst | 18091 | ✅ | 200 | ✅ `USER node` | ✅ tmpfs /tmp | node:22-alpine |
| couponkart | 18093 | ✅ | 200 | ✅ `USER node` | ✅ tmpfs /tmp | node:22-alpine |
| inboxly | 18095 | ✅ | 200 | ✅ `USER node` | ✅ tmpfs /tmp | node:22-alpine |
| newsbyte | 18097 | ✅ | 200 | ✅ `USER node` | ✅ tmpfs /tmp | node:22-alpine |

Result: 6/6 labs pass. Their intentional vulnerabilities are untouched (the
application code was not modified, only the runtime configuration).

## Batch 2 - labs that write files

(pending)

## Batch 3 - database-backed labs (paynest, booknest, mongonest)

(pending)

## Batch 4 - nginx / PHP / multi-container labs

(pending)

## Proxy (`labs/_proxy`)

(pending)

## Summary

- Tested: 6 of 25
- Failing: 0
