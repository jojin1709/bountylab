# Hints — TaskHive

Hints are also declared in `lab.yml` and revealed with `bountylab hint taskhive`.

## 1. `introspection-debug-field`

> Introspection lists every field, including ones the frontend never uses.
> Look for a diagnostics query.

## 2. `task-idor`

> `tasks(token)` filters by owner. Does `task(id)` even ask who you are?

## 3. `batched-pin-bruteforce`

> The admin PIN is 4 digits and there is no rate limit. What if you send
> thousands of operations in ONE HTTP request (the API accepts an array)?
