# Hints — AuthGate

Hints are also declared in `lab.yml` and revealed with `bountylab hint authgate`.

## 1. `pkce-downgrade`

> The callback page loads `/ads/track.js?ref=<code>`. Who else can read that
> URL? And does `/oauth/token` ever compare `code_verifier` with the stored
> challenge?
