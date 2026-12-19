# Deploy the Sky Ticker edge Worker

Publish the Sky Wasm Worker and `sky-ticker.mzworthington.co.uk`. Thameslink stays on `thameslink-ticker.mzworthington.co.uk`.

Cloudflare creates the proxied hostname when Pulumi attaches the Worker custom domain. Product DNS for this Worker lives in this repo, not in `edge-dns`.

## Prerequisites

- Wasm build outputs under `crates/sky-worker/build/` (`worker-build --release`)
- Env (or GitHub Actions secrets): `CLOUDFLARE_API_TOKEN`, `PULUMI_ACCESS_TOKEN`, `SKY_TICKER_API_KEY`
- Optional: `ADSBLOL_API_KEY` for the adsb.lol fallback quota
- Account, zone, and hostname live in `infra/sky/Pulumi.prod.yaml`

## Steps

1. Build the Worker:

   ```bash
   cd crates/sky-worker && worker-build --release
   ```

2. Install Sky Pulumi deps and preview from `infra/sky/`:

   ```bash
   cd infra/sky && pnpm install
   pulumi preview --stack prod
   ```

3. Apply:

   ```bash
   pulumi up --stack prod
   ```

## Check

```bash
curl -sS -o /dev/null -w '%{http_code}\n' https://sky-ticker.mzworthington.co.uk/
# expect 401

curl -sS -A sky-ticker-esp/0.1 -H "Authorization: Bearer ${SKY_TICKER_API_KEY}" \
  "https://sky-ticker.mzworthington.co.uk/"
# expect JSON SkyPayload with Cache-Control max-age=5
```

CI: `.github/workflows/ci.yml` (`deploy-sky-edge`) on `main`. The job uses the `pulumi-prod` environment and repository secrets `CLOUDFLARE_API_TOKEN`, `PULUMI_ACCESS_TOKEN`, and `SKY_TICKER_API_KEY`.
