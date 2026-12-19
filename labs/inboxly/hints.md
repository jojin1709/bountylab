# Hints — Inboxly

Hints are also declared in `lab.yml` and revealed with `bountylab hint inboxly`.

## 1. `host-header-reset-poisoning`

> The reset mail says `Click here: http://<host>/reset?token=…`. Who
> decides `<host>`? Try sending `X-Forwarded-Host` with a path.
