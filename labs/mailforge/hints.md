# Hints — MailForge

Hints are also declared in `lab.yml` and revealed with `bountylab hint mailforge`.

## 1. `ejs-ssti`

> EJS runs `<%= anything %>` as JavaScript. What global objects can you
> reach from there?

## 2. `node-serialize-cookie`

> The `prefs` cookie is a serialized object. `node-serialize` has a known
> trick: a value like `_$$ND_FUNC$$_function(){...}()` gets executed.

## 3. `template-idor`

> You own templates 1 and 3. What is template 2?
