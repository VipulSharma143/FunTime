# Funtime Cross-Network Connectivity & Room Relay Guide (Zero Persistence)

Players connect via Room Cards across three automatic layers (implemented inside `Funtime/Engine/networking/`):

1. **Same Wi-Fi / LAN:** Zero-config `DirectHostHandle` with multi-interface UDP Room Card beacons (`7789`) + localhost HTTP probing.
2. **Direct Internet P2P (UPnP + STUN, Zero Relay Needed):** On Desktop and Android, `DirectHostHandle` automatically probes router **UPnP IGD** (`AddPortMapping`) and **STUN** to generate a shareable **`CODE@IP:PORT`** Room Card (`COPY CARD` / `PASTE`). Friends anywhere can paste the Room Card and drop in anytime!
3. **Global Online WebSocket Relay (Any Network + Web Browser):** Works seamlessly across firewalls, 4G/5G CGNAT, and the WebAssembly browser edition using only a 4-letter Room Code — either baked into builds via `FUNTIME_RELAY_URL` or entered directly in the in-game **`RELAY:`** field (or `?relay=wss://...` in browser URL).

---

## Option A — Fly.io or VPS (All Platforms: Web + Desktop + Android + Terminal)
Fly.io ([`fly.toml`](./fly.toml)) exposes both:
- **`wss://<your-app>.fly.dev`** (port `443` TLS) for **Web Browsers** (`https://` GitHub Pages).
- **`ws://<your-app>.fly.dev:7788`** (raw TCP port `7788`) for **Windows, macOS, Linux, Android, and Terminal**.

```bash
fly launch --config deploy/relay/fly.toml --dockerfile deploy/relay/Dockerfile --copy-config --no-deploy
fly deploy --config deploy/relay/fly.toml --dockerfile deploy/relay/Dockerfile
```

On any Ubuntu/Debian VPS (or home PC with port `7788` forwarded):
```bash
funtime relay --port 7788
```
(Open TCP `7788` for Desktop/Android `ws://your-domain:7788`, and terminate TLS `443 -> 7788` with Caddy/Nginx for Web `wss://your-domain`.)

## Option B — Render Free Tier (No Credit Card, Web Browser Edition)
Deploy [`render.yaml`](./render.yaml) as a **Blueprint** in Render:
- Gives **`wss://<your-app>.onrender.com`** free with no credit card (sleeps after ~15 min idle, ~30–50s cold wake).
- Works immediately with the **Web Browser Edition** (`wss://`). Native Desktop/Android builds require a `ws://` TCP endpoint (Fly.io, VPS, `funtime relay`, or automatic UPnP Direct Hosting).

## Wire the Default Relay URL Once into GitHub Actions
In GitHub: **Settings → Secrets and variables → Actions → Variables → New repository variable**:
- **Name:** `FUNTIME_RELAY_URL`
- **Value:** `wss://<your-relay-domain>`

*(Optionally set `FUNTIME_WS_RELAY_URL` if your native `ws://host:port` differs from the Web `wss://` domain.)*
