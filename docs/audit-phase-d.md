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

| Lab | Port | start | HTTP | stop | non-root | read-only | tmpfs | Intentional bug still reproducible |
|---|---|---|---|---|---|---|---|---|
| docdrop | 18086 | ✅ | 200 | ✅ | ✅ `USER node` | ✅ | `/app/uploads`, `/app/plugins` (mode 1777) | ✅ upload → plugin RCE → flag |
| archiva | 18102 | ✅ | 200 | ✅ | ✅ `USER node` | ✅ | `/app/docs`, `/app/jobs`, `/app/tmp` (1777) | ✅ zip-slip → job RCE → flag |
| tokentavern | 18090 | ✅ | 200 | ✅ | ✅ `USER node` | ✅ | `/app/uploads` (1777) | ✅ alg=none admin flag; uploads still work |
| shopkart | 18083 | ✅ | 200 | ✅ | ✅ `USER node` | ✅ | `/tmp` | ✅ order IDOR → flag |
| devwiki | 18089 | ✅ | 200 | ✅ | n/a (Apache root master, standard image) | ✅ | `/var/www/html` (seeded from `/opt/devwiki-template`, 1777), `/var/run/apache2`, `/var/lock/apache2`, `/var/log/apache2`, `/tmp` | ✅ LFI, webshell (object injection), command injection |

Notes:
- docdrop/archiva keep their upload folders on tmpfs: uploaded files are
  ephemeral by design (a restart resets the lab).
- devwiki's document root is a tmpfs seeded at startup, so the webshell bug
  still works while the rest of the filesystem stays read-only. `cp -a` was
  replaced with `cp -r` (ownership preservation needs capabilities we drop).

## Batch 3 - database-backed labs (paynest, booknest, mongonest)

| Lab | Ports | start | HTTP | DB check | exploit | stop | volume after stop | read-only | tmpfs |
|---|---|---|---|---|---|---|---|---|---|
| paynest | 18081 (web), 18082 (api) | ✅ | web 200, `/health` ok | ✅ postgres healthy | ✅ invoice IDOR → flag | ✅ | ✅ `bountylab-paynest_paynest-db` | ✅ web, api, db | web: `/var/cache/nginx`, `/var/run`, `/tmp`; api: `/tmp`; db: `/var/run/postgresql`, `/tmp` |
| booknest | 18084 | ✅ | 200 | ✅ postgres healthy | ✅ UNION SQLi → flag | ✅ | ✅ `bountylab-booknest_booknest-db` | ✅ web, db | web: `/tmp`; db: `/var/run/postgresql`, `/tmp` |
| mongonest | 18094 | ✅ | 200 | ✅ mongo healthy | ✅ NoSQL login bypass → flag | ✅ | ✅ `bountylab-mongonest_mongonest-db` | ✅ web, db | web: `/tmp`; db: `/tmp` |

Notes:
- Database data directories stay **named volumes** (`/var/lib/postgresql/data`,
  `/data/db`); only sockets and `/tmp` are tmpfs.
- The Node apps run as `USER node` on `node:22-alpine`.
- The web apps are read-only; the database containers were also made
  read-only where they start cleanly (postgres and mongo both did).
- One false failure during testing: piping `bountylab start` into
  `Select-Object -First 1` killed the CLI mid-start. Re-running without
  truncating the output passed.

## Batch 4 - nginx / PHP / multi-container labs

(pending)

## Batch 4 - remaining labs

| Lab | Port | start | HTTP | non-root | read-only | tmpfs | Exploit reproduced |
|---|---|---|---|---|---|---|---|
| authgate | 18101 | ✅ | 200 | ✅ node | ✅ | `/tmp`, `/app/uploads` (1777) | ✅ PKCE downgrade → admin flag |
| cloudcorp | 18092 | ✅ | 200 | ✅ node | ✅ | `/tmp` | ✅ scope escalation → flag |
| dirvault | 18100 | ✅ | 200 | ✅ node | ✅ | `/tmp` | ✅ LDAP login bypass → flag |
| edgefiles | 18106 | ✅ | 200 | n/a nginx / ✅ node app | ✅ web + app | web: `/var/cache/nginx`, `/var/run`, `/tmp`; app: `/tmp` | ✅ alias traversal → flag |
| mailforge | 18099 | ✅ | 200 | ✅ node | ✅ | `/tmp`, `/app/uploads` (1777) | ✅ EJS SSTI (`7*7` = 49) |
| notelocker | 18087 | ✅ | 200 | ✅ app (uid 10001) | ✅ | `/tmp` | ✅ Jinja SSTI (`7*7` = 49) |
| proxyhop | 18103 | ✅ | 200 | ✅ node | ✅ | `/tmp` | ✅ CL.TE smuggling → flag |
| snippetly | 18096 | ✅ | 200 | ✅ node | ✅ | `/tmp` | ✅ admin key in the JS bundle |
| socketchat | 18098 | ✅ | 200 | ✅ node | ✅ | `/tmp` | ✅ staff channel history over WS |
| takedown | 18104 | ✅ | 200 | ✅ node | ✅ | `/tmp` | ✅ takeover → session theft → flag |
| taskhive | 18085 | ✅ | 200 | ✅ node | ✅ | `/tmp` | ✅ introspection `debugDump` → flag |

All 11 labs started, answered HTTP 200, reproduced an intended vulnerability and stopped.

## Proxy (`labs/_proxy`)

(pending)

## Summary

- Tested: 25 of 25 labs (batches 1-4)
- Failing: 0
- `_proxy` hardening: pending
- `bountylab doctor` on the repo labs: all 25 labs valid
- `cargo test --workspace`: 92 tests pass (the policy test renders every lab)
