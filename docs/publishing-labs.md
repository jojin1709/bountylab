# Publishing labs & updating

`bountylab update` downloads new or changed labs from a **signed index**.
This page explains the format, the signing key, and the publish workflow.

## The index (`index.json`)

Published as a release asset together with its detached signature
`index.json.minisig`:

```json
{
  "version": 1,
  "generated_at": "2026-12-18T14:20:00Z",
  "labs": [
    {
      "id": "paynest",
      "name": "PayNest",
      "version": 1,
      "archive_url": "https://github.com/jojin1709/bountylab/releases/download/labs-latest/paynest-1.tar.gz",
      "archive_sha256": "<sha256 of the archive>",
      "images": {
        "web": "ghcr.io/jojin1709/bountylab-paynest-web@sha256:...",
        "api": "ghcr.io/jojin1709/bountylab-paynest-api@sha256:..."
      }
    }
  ]
}
```

- `version` comes from the lab's `lab.yml`; a bigger number replaces the
  local copy (an unchanged version is skipped unless `--force`).
- `archive_sha256` is checked against the downloaded archive.
- `images` records the GHCR digests of the built service images.

## Trust chain

1. The CLI embeds BountyLab's minisign **public key** (compiled in).
2. `index.json.minisig` must verify over the exact index bytes before the
   index is even parsed.
3. Each archive must match the index's sha256.
4. Extraction refuses absolute paths, `..`, and links/devices, and only
   extracts regular files and directories inside the lab folder.

A tampered index, archive, or signature is rejected.

## Publishing (maintainers)

The GitHub Actions workflow `.github/workflows/labs.yml` runs on every push
that touches `labs/**`:

1. builds each lab's compose services and pushes them to GHCR,
2. packages every lab as `<id>-<version>.tar.gz`,
3. generates `index.json` from the archives and image digests,
4. signs it with minisign (secret key in the repo secret
   `MINISIGN_SECRET_KEY`),
5. updates the rolling `labs-latest` release with all of it.

The signing key pair:

- public key: [`labs/_template`](../labs/_template) is not it — the public
  key is embedded in `launcher/core/src/index.rs` (`PUBLIC_KEY`).
- secret key: **never in this repo**. It lives in the maintainer's
  `~/.bountylab/bountylab.key` and in the GitHub secret.

Generate a matching pair (once):

```powershell
minisign -G -E -W -p bountylab.pub -s bountylab.key
```

## Updating on a player machine

```powershell
bountylab update              # fetch + verify + download changed labs
bountylab update --force      # re-download everything
bountylab update --index-url <url>
```

Release assets in a **private** repository need a token. Set
`BOUNTYLAB_UPDATE_TOKEN` to a GitHub token with `repo` scope; the CLI sends
it only to `https://github.com/` URLs:

```powershell
$env:BOUNTYLAB_UPDATE_TOKEN = gh auth token
bountylab update
```
