# Hints — DirVault

Hints are also declared in `lab.yml` and revealed with `bountylab hint dirvault`.

## 1. `ldap-login-bypass`

> The filter is `(&(uid=USER)(userPassword=PASS))`. What if `USER` is `*`?

## 2. `ldap-search-injection`

> The search wraps your text in stars: `(uid=*INPUT*)`. What does an extra
> star or a parentheses group match?
