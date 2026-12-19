# Hints — NewsByte

Hints are also declared in `lab.yml` and revealed with `bountylab hint newsbyte`.

## 1. `cache-poisoning-host`

> The page is cached by path only (`X-Cache: HIT` tells you). Which header
> ends up in the cached HTML? Send `X-Forwarded-Host` with a path and check
> `/debug/cache`.
