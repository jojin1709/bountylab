# Hints — NoteLocker

Hints are also declared in `lab.yml` and revealed with `bountylab hint notelocker`.

## 1. `ssti-greeting`

> Your greeting is rendered server-side. What is `{{ 7*7 }}`? Then look at
> what Jinja exposes in `{{ ''.__class__ }}`.

## 2. `xxe-import`

> The XML importer accepts a DOCTYPE. Can you define an entity that points
> at a file?

## 3. `ssrf-preview`

> The preview fetches any http URL. What else listens on localhost inside
> the container?
