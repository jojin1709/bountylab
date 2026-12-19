# Hints — ProxyHop

Hints are also declared in `lab.yml` and revealed with `bountylab hint proxyhop`.

## 1. `cl-te-smuggling`

> The proxy blocks `/admin` by looking at the first line only. Send both
> `Content-Length` and `Transfer-Encoding: chunked` - the backend prefers
> chunked, so the rest of your body becomes a second request.
