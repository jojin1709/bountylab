# Security policy

## Supported versions

The latest release of the BountyLab launcher (CLI and desktop app) is supported.

## The labs are intentionally vulnerable

Every lab contains deliberate security bugs. **That is the product** — a
found SQL injection, IDOR or leaked token inside a lab is not a
vulnerability report. Please don't open security advisories for those; use
the lab's hints or `bountylab solution <lab>` instead.

## Reporting a launcher vulnerability

If you find a problem with the **launcher** (not a lab), please report it
privately via GitHub Security Advisories:

https://github.com/jojin1709/bountylab/security/advisories/new

Examples of what counts:

- a lab file escaping its sandbox (mount, network, capability or host access)
- a bypass of the minisign index verification or the archive sha256 check
- path traversal during lab downloads/extraction
- command injection through lab ids, paths or hosts entries
- the hosts-file helper editing anything outside the managed block
- the WebView UI reaching Rust commands it shouldn't

Please include a proof of concept and the affected version. You'll get a
best-effort response; there is no bug bounty program. Credit is given in the
release notes unless you prefer to stay anonymous.

## Safety reminder

Labs must only be exposed on loopback (`127.0.0.1`). Never run them on a
public network.
