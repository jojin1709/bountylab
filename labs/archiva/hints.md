# Hints — Archiva

Hints are also declared in `lab.yml` and revealed with `bountylab hint archiva`.

## 1. `zip-slip-rce`

> The importer joins `entry.entryName` onto `/app/docs/<batch>/` with no
> containment check. Where does `../../jobs/evil.js` land? The preview
> worker `require()`s every `.js` in `jobs/`.
