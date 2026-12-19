# Privacy policy

BountyLab is local-first: **it collects nothing about you.**

## What we do not collect

- No accounts, sign-ups or logins
- No telemetry, analytics, crash reports or usage tracking
- No advertising, no tracking cookies
- Your progress is never uploaded anywhere

## What stays on your machine

- `~/.bountylab/progress.json` — found bugs, revealed hints and points
- The `labs/` folder (downloaded or cloned labs)
- App preferences (theme, labs folder) in the app's local storage
- Lab container data in Docker volumes

Deleting those files removes everything BountyLab knows about you.
`bountylab hosts remove` restores your hosts file.

## Network requests

BountyLab only talks to the network when you ask it to:

| When | Where | Why |
|---|---|---|
| `bountylab update` / app update check | `github.com`, `api.github.com` | download the signed lab index and releases |
| `docker compose` / image pulls | Docker Hub / GHCR | fetch base images for labs |
| Website (jojin1709.github.io/bountylab) | GitHub Pages, Google Fonts | the site itself |

No request contains personal data beyond the standard HTTP headers.

## The hosts file

`bountylab hosts add` edits `C:\Windows\System32\drivers\etc\hosts` (with your
approval, through UAC) to add `127.0.0.1` entries for `*.bountylab.local`.
It only touches a clearly marked block and `bountylab hosts remove` undoes it.

## Third-party services

- **GitHub** hosts the code and releases (see GitHub's own privacy policy)
- **Docker Hub / GHCR** provide container images
- **Google Fonts** is only used by the website

## Contact

Questions or requests: open an issue, email
[jojinn1709@gmail.com](mailto:jojinn1709@gmail.com) or connect with
[JOJIN JOHN on LinkedIn](https://www.linkedin.com/in/jojin-john/).

This policy may change with the software; the repository's history is the
record of every version. See also [TERMS.md](TERMS.md).
