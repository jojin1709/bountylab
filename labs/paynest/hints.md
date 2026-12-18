# Hints — PayNest

Hints are also declared in `lab.yml` (the `hints` array) and revealed one at a
time with `bountylab hint paynest`. This file is the human-readable copy.

## 1. `idor-invoice-notes`

> Invoice ids are sequential — does the detail endpoint care whose invoice you
> ask for?

## 2. `jwt-algorithm-confusion`

> The API accepts both RS256 and HS256. Which key does it verify HS256 with?

## 3. `transfer-race-overdraft`

> What happens when two transfers pass the balance check at exactly the same
> time?

## 4. `reset-request-idor`

> Reset request ids look very small. Does the status endpoint check that you
> own the request?

## Writing guidelines (for lab authors)

- One hint per bug at most, ordered from gentle nudge to near-solution.
- Teach the *pattern* (e.g. "how are ids generated?"), don't paste the exploit.
- Keep each hint under two sentences.
