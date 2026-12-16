# Gyroxide 🌀

**Gyroxide** is a high-performance auto-rotating proxy gateway built with async Rust (`Tokio` + `Hyper`). It acts as a single entry point (1 URL endpoint) that distributes incoming requests across bulk upstream proxies (HTTP, HTTPS, SOCKS5) using **Smart Round Robin**, dead proxy auto-skipping, background health-checking, a **Mini Web Dashboard UI**, and native **Prometheus & Grafana** metrics monitoring.

---

## Key Features

- **Single Gateway Endpoint**: Route all client traffic through a single entry point (`http://localhost:8080`).
- **Multi-Protocol Upstream**: Supports **HTTP**, **HTTPS**, and **SOCKS5** proxies (with or without username/password authentication).
- **Auto-Parsing Format**: Seamlessly supports standard proxy provider formats like `ip:port:user:pass` without manual conversion.
- **Smart Round Robin**: Intelligently rotates proxies per request and skips dead/unreachable proxies.
- **Unlimited Failover Retry**: Automatically tries the next proxy in the list upon failure or timeout until a working proxy is found.
- **Background Health Check & Auto Recovery**: Continuously probes ALL proxies by fetching `HEALTH_CHECK_URL` through each one; dead proxies are marked dead, revived ones rejoin rotation automatically.
- **HTTPS Tunneling (CONNECT)**: Full transparent HTTP `CONNECT` method support for TLS/SSL HTTPS traffic.
- **Web Dashboard (Astro)**: A Monitoring page with an embedded Grafana dashboard, and a Proxy list page with add / edit / delete, bulk upload, and per-proxy or test-all checks (`/admin`), behind a login session.
- **Prometheus & Grafana Ready**: Built-in `/metrics` endpoint to monitor traffic, response status codes, latencies, and proxy health in real-time.
- **Hardened Security**: Features Proxy Authentication, Dashboard Auth, and Anti-SSRF protection (blocks requests targeting private/internal network IPs).

---

## Project Structure

```text
Gyroxide/
├── src/
│   ├── main.rs           # Server entry point & connection listener
│   ├── config.rs         # Environment configuration parser
│   ├── proxy_manager.rs  # Rotation logic, health-check, & proxy list manager
│   ├── handler.rs        # HTTP reverse forwarding & CONNECT tunneling
│   ├── db.rs             # SQLite storage (proxies, health state, settings)
│   ├── metrics.rs        # Prometheus exporter, dashboard login & JSON API
│   ├── web.rs            # Serves the built dashboard (embedded into the binary)
│   └── logger.rs         # Tracing subscriber & daily rolling file logger
├── web/                  # Dashboard front end (Astro)
│   ├── src/pages/        # login, admin (Monitoring), admin/proxies (Proxy list)
│   └── src/lib/          # API client, i18n (ID/EN), UI helpers
├── build.rs              # Creates web/dist if missing so cargo build always works
├── Dockerfile            # Multi-stage production Dockerfile
├── docker-compose.yml    # Docker service definitions
├── grafana/
│   └── gyroxide-dashboard.json # Ready-to-import Grafana dashboard template
├── data/gyroxide.db      # SQLite database: proxies + settings (native & Docker)
├── data/proxies.txt      # Legacy list, imported once on first start (optional)
├── .env                  # Environment configuration
├── .env.example          # Environment template
└── Cargo.toml            # Rust manifest and dependencies
```

---

## Proxy List Format

> **Storage:** the list lives in the SQLite database (`DATABASE_PATH`, default
> `data/gyroxide.db`; with Docker Compose that is `./data/gyroxide.db` on the host). Manage it
> from the dashboard (*Proxy list* page) — there is no `proxies.txt` to edit by hand any more.
> On the very first start with an empty database, a legacy `proxies.txt` (and the rotation
> mode from `settings.json`) is imported once if found next to the database or at
> `PROXY_FILE`; after that the files are ignored, and an intentionally emptied list stays empty.

Place one proxy per line. Lines starting with `#` or empty lines are ignored automatically.
The dashboard accepts the same formats when you add or bulk-upload proxies.

```text
# Standard provider format:
45.38.107.97:6014:piholwfu:9bjw4d9t5t6e

# HTTP without auth:
1.2.3.4:8080
http://1.2.3.4:8080

# HTTP with auth:
http://username:password@1.2.3.4:8080

# HTTPS Proxy:
https://1.2.3.4:8443

# SOCKS5 without auth:
socks5://5.6.7.8:1080

# SOCKS5 with auth:
socks5://username:password@5.6.7.8:1080
```

---

## Configuration (`.env`)

Copy from `.env.example`:

```bash
cp .env.example .env
```

Configuration parameters:
```env
# Gateway proxy port
PORT=8080

# Metrics exporter & Web Dashboard port
METRICS_PORT=49152

# SQLite database path (proxies + dashboard settings)
DATABASE_PATH=data/gyroxide.db

# Log file path
LOG_FILE=logs/proxy.log

# Authentication credentials (Recommended for VPS deployment!)
# Protects both the proxy gateway and the Web Dashboard
AUTH_USERNAME=admin
AUTH_PASSWORD=your_secure_password

# Request timeout in seconds
REQUEST_TIMEOUT_SECS=3

# Background health-check interval in seconds
HEALTH_CHECK_INTERVAL_SECS=60

# Number of consecutive failures before marking a proxy dead
MAX_FAILURES=3

# Block requests targeting private/internal IP addresses (Anti-SSRF)
BLOCK_PRIVATE_IPS=true

# Starting rotation mode: round_robin or fallback
# (a mode picked in the dashboard is saved to the database and wins over this)
ROTATION_MODE=round_robin

# Fallback mode: how long (ms) a proxy gets to connect/handshake
# before the request moves on to the next proxy
FALLBACK_TIMEOUT_MS=1000
```

### Rotation Modes

Pick the mode in the dashboard (**Rotation mode** bar above the proxy list). It applies immediately, no restart needed, and is saved to the SQLite database (`./data/gyroxide.db` with Docker Compose).

| Mode | How a request picks its proxy |
|------|-------------------------------|
| **Round robin** (default) | Each request takes the next alive proxy in turn. A failed attempt retries on the next proxy, each with the full `REQUEST_TIMEOUT_SECS`. |
| **Fallback** | Each request starts at the **first alive proxy in list order**. If that proxy does not connect/handshake within `FALLBACK_TIMEOUT_MS` (default 1 s), the request moves on to the next proxy in the list. Order the proxy list by priority (the dashboard shows the stored order). |

The fallback timeout covers reaching the proxy and its handshake (TCP connect, the HTTP `CONNECT` reply, SOCKS5 negotiation), not the whole request, so a slow target site behind a healthy proxy is not mistaken for a dead proxy. For HTTPS traffic (tunnelled with `CONNECT`) that includes the proxy's answer; for plain-HTTP forwarding through an HTTP proxy it covers the TCP connect to the proxy. Proxies that keep failing are marked dead as usual and skipped.

---

## 🖥️ Web Dashboard (`/admin`)

The dashboard is an [Astro](https://astro.build) site in `web/`. Its build output (`web/dist`) is embedded into the Gyroxide binary, so the server still ships as one file.

- **URL (Docker Compose)**: `http://localhost:49153/admin` (or `http://YOUR_VPS_IP:49153/admin`)
- **URL (Native / Binary)**: `http://localhost:49152/admin`
- Sign in with the `AUTH_USERNAME` / `AUTH_PASSWORD` from your `.env` (no login when both are empty).

**Page 1 — Monitoring (`/admin`)**
- Stat cards: total, alive, dead, availability, active rotation mode (refreshes every 10 s).
- The Grafana dashboard from `GRAFANA_URL`, embedded in the page (kiosk mode, follows the dashboard theme), plus an *Open in Grafana* button. The URL can be overridden per browser with *Change URL*.
- Health-check settings and the list of dead proxies.

> Grafana refuses to be shown inside another page unless embedding is allowed. Set
> `GF_SECURITY_ALLOW_EMBEDDING=true` on the Grafana server (and anonymous access or a login
> cookie that works from the dashboard's origin). Otherwise use *Open in Grafana*.

**Page 2 — Proxy list (`/admin/proxies`)**
- Table with search, protocol/status filters, pagination and page size.
- **CRUD**: *Add* one proxy, *Edit* (pencil icon) a line in place, *Delete* one or a selection. Edits and deletes keep the alive/dead state of the other proxies.
- **Bulk upload**: paste or pick a `.txt` file. *Append* adds new proxies (host:port already listed is skipped); *Replace whole list* opens the current list for editing and saves it (blank lines and `#` comments are dropped). *Test this list* checks the pasted proxies first, and *Keep passed only* drops the failures before saving.
- **Testing**: ⚡ on a row tests one proxy; *Test all* tests the whole list (batches of 10, 5 at a time, with progress and *Cancel*); a selection can be tested too. Results show latency and exit IP, or the error. A proxy that does not answer within `TEST_TIMEOUT_SECS` (default 5 s) fails, and its alive/dead status is updated.
- **Rotation mode** switch (see [Rotation Modes](#rotation-modes)).
- Selection actions: copy, export to `.txt`, delete.
- Indonesian / English and light / dark theme.

**Page 3 — Quickstart (`/admin/quickstart`)**
- The gateway address to call after deployment, with auth state.
- Copy-ready examples: cURL test, Python (requests), Node.js (axios), and `HTTP_PROXY`/`HTTPS_PROXY` for Linux/macOS and Windows.
- Notes for the usual answers: `407` (bad credentials), `403` (private target blocked), `502` (all upstream proxies failed).

### JSON API

The dashboard uses these endpoints; with auth enabled they need the session cookie from `POST /admin/login` (`401` otherwise).

| Method & path | Body | Does |
|---|---|---|
| `GET /api/state` | — | Stats, settings, proxy rows, raw list text |
| `POST /api/proxies` | `{"text": "...", "mode": "append"\|"replace"}` (form `proxies=&mode=` or plain text also accepted) | Append (deduplicated) or replace the list |
| `PUT /api/proxies` | `{"old": "<line>", "new": "<line>"}` | Edit one line |
| `DELETE /api/proxies` | `{"lines": ["<line>", ...]}` | Delete lines |
| `POST /api/test` | `{"text": "<one per line>"}` | Test up to 500 proxies |
| `POST /api/settings` | `{"mode": "round_robin"\|"fallback"}` | Set rotation mode |

### Developing the dashboard

```bash
cd web
npm install
npm run dev      # http://localhost:4321/admin — API calls go to http://localhost:49152
                 # (another backend: GYROXIDE_URL=http://localhost:19153 npm run dev)
npm run build    # writes web/dist; rebuild the binary afterwards to embed it
```

---

## 📈 Monitoring (Prometheus & Grafana)

Prometheus metrics endpoint is available at:
- **Docker Compose**: `http://localhost:49153/metrics`
- **Native / Binary**: `http://localhost:49152/metrics`

### 1. Prometheus Scrape Configuration (`prometheus.yml`):
```yaml
scrape_configs:
  - job_name: 'gyroxide'
    scrape_interval: 5s
    static_configs:
      - targets: ['localhost:49153'] # or localhost:49152 if run natively
```

### 2. Available Metrics & PromQL Examples:

| Metric | PromQL Query | Visualization |
| :--- | :--- | :--- |
| **Total Proxies** | `gyroxide_proxies_total` | Stat Card |
| **Active Proxies** | `gyroxide_proxies_alive` | Stat Card (Green) |
| **Dead Proxies** | `gyroxide_proxies_dead` | Stat Card (Red) |
| **Request Rate (RPS)** | `sum(rate(gyroxide_requests_total[1m]))` | Time-series Graph |
| **Status Codes** | `sum by (status) (rate(gyroxide_requests_total[5m]))` | Pie / Bar Chart |
| **Average Latency** | `rate(gyroxide_request_duration_seconds_sum[1m]) / rate(gyroxide_request_duration_seconds_count[1m])` | Time-series (seconds) |
| **Top Failed Proxies** | `topk(5, gyroxide_proxy_failures_total)` | Bar Gauge / Table |

### 3. Grafana Dashboard Template:

A ready-made dashboard template is bundled in the repo at **`grafana/gyroxide-dashboard.json`**. It includes 19 panels: proxy alive/dead/total stats, alive-ratio gauge, uptime, active rotation mode, fallbacks (requests moved to the next proxy, by mode and reason), traffic per proxy, request rate, per-proxy status timeline & table (with a `$proxy` filter variable), latency percentiles (p50/p95/p99), and process CPU / memory / FDs / threads.

**Option A — Manual import (easiest):**
1. Open Grafana → **Dashboards → Import**.
2. Upload `grafana/gyroxide-dashboard.json` (or paste its contents).
3. Select your Prometheus datasource when prompted.

**Option B — Automatic provisioning:**
Mount the folder into your Grafana container and let it load the dashboard on startup:

```yaml
# grafana-compose.yml (or merged into your existing Grafana service)
services:
  grafana:
    image: grafana/grafana:latest
    ports:
      - "3000:3000"
    volumes:
      - ./grafana/gyroxide-dashboard.json:/etc/grafana/provisioning/dashboards/gyroxide-dashboard.json:ro
```

> **Note**: This template uses the Grafana dashboard schema v2 (`dashboard.grafana.app/v2`), which requires **Grafana 12+**. On older Grafana versions, import the dashboard and re-export it in the legacy schema.

---

## 🛡️ VPS Security & Hardening

When deploying Gyroxide to a public VPS:

1. **Always Set Credentials**:
   Always set strong `AUTH_USERNAME` and `AUTH_PASSWORD` values in `.env`. Unauthenticated proxy requests are rejected with `407 Proxy Authentication Required`, and dashboard requests require `401 Unauthorized` Basic Auth.
2. **Change Default Ports**:
   Change default ports (`PORT=8080`, `METRICS_PORT=49152`, host port `49153`) in `.env` and `docker-compose.yml` to minimize exposure to public port scanners.
3. **Anti-SSRF Protection**:
   Keep `BLOCK_PRIVATE_IPS=true` enabled to prevent attackers from using the proxy to scan internal server services (`127.0.0.1`, `localhost`, cloud metadata `169.254.169.254`).

---

## Deployment & Running

### Native (cargo)

Build the dashboard first, then the binary (the dashboard is embedded at compile time):
```bash
cd web && npm install && npm run build && cd ..
cargo build --release
./target/release/gyroxide
```
Without the `npm run build` step the binary still builds, but `/admin` answers "dashboard is not built".

### Using Docker Compose (Recommended):

The Docker image builds the dashboard itself (Node stage), no local Node needed.

The database is created on first start at `./data/gyroxide.db`. Add proxies from the dashboard
(*Proxy list* page). To seed it from an old `proxies.txt`, put the file in `./data/` before
the first start — it is imported once, then ignored:
```bash
mkdir -p data && cp proxies.txt data/proxies.txt   # one-time seed only
```

> **Upgrading from the file-based version:** put your old list at `./data/proxies.txt` (and keep
> `data/settings.json` if you had one) before starting the new version; both are imported once
> into `./data/gyroxide.db` and can be deleted afterwards. If `./proxies.txt` on the host turned
> into a directory, move the real list out of it first:
> ```bash
> mkdir -p data
> if [ -d proxies.txt ]; then cp proxies.txt/proxies.txt data/proxies.txt; else cp proxies.txt data/proxies.txt; fi
> docker compose up -d --force-recreate
> ```

Build the image:
```bash
docker compose build
```

Run in the background:
```bash
docker compose up -d
```

> **Windows:** if `docker compose up` fails with `ports are not available ... 127.0.0.1:49153 ... forbidden by its access permissions`, Windows has reserved that port (Hyper-V/WSL often reserves 49152-49251; check with `netsh interface ipv4 show excludedportrange protocol=tcp`). Set another host port in `.env`, e.g. `DASHBOARD_HOST_PORT=19153`, and open the dashboard at `http://localhost:19153/admin`.

View real-time logs:
```bash
docker compose logs -f
```

Stop the service:
```bash
docker compose down
```

---

## Usage Examples

Configure your tools or scripts to use Gyroxide as an HTTP/HTTPS proxy:

### 1. cURL (Terminal)
```bash
# Without authentication:
curl.exe -x http://localhost:8080 https://httpbin.org/ip

# With authentication:
curl.exe -x http://admin:your_secure_password@localhost:8080 https://httpbin.org/ip
```

### 2. Python (Requests)
```python
import requests

proxies = {
    "http": "http://admin:your_secure_password@localhost:8080",
    "https": "http://admin:your_secure_password@localhost:8080",
}

response = requests.get("https://httpbin.org/ip", proxies=proxies)
print(response.json())
```

### 3. Node.js (Axios)
```javascript
const axios = require('axios');

axios.get('https://httpbin.org/ip', {
    proxy: {
        protocol: 'http',
        host: 'localhost',
        port: 8080,
        auth: {
            username: 'admin',
            password: 'your_secure_password'
        }
    }
}).then(res => console.log(res.data));
```

---

## License

This project is licensed under the **[PolyForm Noncommercial License 1.0.0](LICENSE)**.

- **Permitted**: Use for personal, educational, research, or hobby purposes. Forking and modifying the code is fully allowed under noncommercial terms.
- **Prohibited**: Commercial use, monetization, paid services, or revenue-generating business operations.

For official terms and details, visit [polyformproject.org](https://polyformproject.org/licenses/noncommercial/1.0.0).
