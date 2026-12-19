# Hints — ShopKart

Hints are also declared in `lab.yml` and revealed with `bountylab hint shopkart`.

## 1. `idor-orders`

> Your own orders come back from /api/orders. What happens if you ask the
> detail endpoint for the next id?

## 2. `ssrf-image-proxy`

> The proxy only checks that the URL starts with http(s). What else is
> listening inside the container? Try common localhost ports.

## 3. `path-traversal-files`

> The name parameter is joined onto a base folder. Can you climb out of it
> with ../ ?

## 4. `prototype-pollution-admin`

> The profile merge recurses into objects. What is the special key every
> JavaScript object inherits from?

## Writing guidelines (for lab authors)

- One hint per bug at most, ordered from gentle nudge to near-solution.
- Teach the *pattern*, don't paste the exploit.
