# Hints — DevWiki

Hints are also declared in `lab.yml` and revealed with `bountylab hint devwiki`.

## 1. `lfi-pages`

> `?page=home.php` loads `pages/home.php`. What does
> `?page=../../secret/flag1.txt` load?

## 2. `php-object-injection`

> The `prefs` cookie is `base64(serialize(...))`. Which class gets cleaned
> up in `__destruct`, and what can it write?

## 3. `shell-command-injection`

> The search runs `grep` with your text inside quotes. Close the quote and
> add another command.
