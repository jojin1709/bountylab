# Hints — CloudCorp

Hints are also declared in `lab.yml` and revealed with `bountylab hint cloudcorp`.

## 1. `redirect-uri-prefix`

> The check is `startsWith('.../callback')`. What does a URL like
> `.../callback/../attacker.html` resolve to in a browser? Report the
> authorize URL to the admin bot.

## 2. `scope-escalation`

> `scope` is a query parameter and nobody validates it. Ask for
> `scope=admin`, then exchange the code and use the token.

## 3. `invoice-idor`

> Your invoice is id 1. Try id 2 with your own token.
