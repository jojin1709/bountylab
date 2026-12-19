# Hints — EdgeFiles

Hints are also declared in `lab.yml` and revealed with `bountylab hint edgefiles`.

## 1. `nginx-alias-traversal`

> `location /files { alias /app/files/; }` - the location has no trailing
> slash. What does `/files../private/foo.txt` resolve to?

## 2. `backup-autoindex`

> Try `/backup/` - `autoindex on` means you get a directory listing.

## 3. `x-accel-internal-bypass`

> The `/private/` location is internal, but `/api/fetch` sets
> `X-Accel-Redirect` from your input. What file can you ask it for?
