# Hints — ChatterBox

Hints are also declared in `lab.yml` and revealed with `bountylab hint chatterbox`.

## 1. `stored-xss-admin-bot`

> The feed renders comments as HTML. What executes when the admin opens
> the feed? The admin bot's `fetch` carries its cookie.

## 2. `csrf-get-promote`

> Promotion happens over a GET with the admin's cookie. What tag makes a
> browser request any URL when a page loads?
