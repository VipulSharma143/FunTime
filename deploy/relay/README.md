# Funtime Cross-Network Relay Server (Zero Persistence)

Players on the **same Wi-Fi/LAN** connect with just the 4-letter Room Code out of the box.

To let friends on **any network worldwide** (different home Wi-Fi, 4G/5G phones, and the Web edition) connect using **only a 4-letter Room Code** with zero IP addresses or technical setup, deploy the lightweight RAM-only Relay Server once and set `FUNTIME_RELAY_URL`:

## Option A — Fly.io or VPS (All Platforms: Web + Desktop + Android)
Fly.io ([`fly.toml`](./fly.toml)) exposes both:
- **`wss://<your-app>.fly.dev`** (port `443` TLS) for **Web Browsers** (`https://` GitHub Pages).
- **`ws://<your-app>.fly.dev:7788`** (raw TCP port `7788`) for **Windows, macOS, Linux, and Android** (note: Fly requires a card on file; dedicated IPv4 may be required for non-HTTP port `7788`).

```bash
fly launch --config deploy/relay/fly.toml --dockerfile deploy/relay/Dockerfile --copy-config --no-deploy
fly deploy --config deploy/relay/fly.toml --dockerfile deploy/relay/Dockerfile
```

On any Ubuntu/Debian VPS, you can instead run:
```bash
funtime relay --port 7788
```
(Open TCP `7788` for Desktop/Android `ws://your-domain:7788`, and terminate TLS `443 -> 7788` with Caddy/Nginx for Web `wss://your-domain`.)

## Option B — Render Free Tier (No Credit Card, Web Browser Edition)
Deploy [`render.yaml`](./render.yaml) as a **Blueprint** in Render:
- Gives **`wss://<your-app>.onrender.com`** free with no credit card (sleeps after ~15 min idle, ~30–50s cold wake).
- Works immediately with the **Web Browser Edition** (`wss://`). Native Desktop/Android builds require plain `ws://` TCP unless TLS is enabled in `ws_rfc6455.rs`.

## Wire the URL Once into GitHub Actions
In GitHub: **Settings → Secrets and variables → Actions → Variables → New repository variable**:
- **Name:** `FUNTIME_RELAY_URL`
- **Value:** `wss://<your-relay-domain>`

Every release build and GitHub Pages deploy automatically bakes this server in invisibly — players simply open **MULTIPLAYER**, click **CREATE ROOM**, and share the 4-letter Room Code.
