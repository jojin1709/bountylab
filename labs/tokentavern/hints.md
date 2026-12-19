# Hints — TokenTavern

Hints are also declared in `lab.yml` and revealed with `bountylab hint tokentavern`.

## 1. `alg-none`

> Decode your token (base64url). What happens if you change `alg` to
> `none` and drop the signature?

## 2. `kid-traversal`

> `kid` names a file that becomes the HMAC secret. Is it confined to
> `keys/`? What file do you know the content of?

## 3. `jku-trust`

> The billing panel fetches whatever `jku` URL the token names. You can
> upload JSON at `/api/uploads` - host your own JWKS there.
