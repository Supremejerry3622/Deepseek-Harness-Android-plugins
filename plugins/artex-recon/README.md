# ARTEX API & Surface Recon (`v1.0.0`) — Non-Destructive API and Web Surface Recon in Rust ARM64

Native **ARM64 (`aarch64` + `LSE`)** plugin for **Antigravity for Android** that ports the `skills/api-recon`, `skills/scopesentry` and `enrich/` modules of [`jiwoochris/artex-global`](https://github.com/jiwoochris/artex-global) (`AGPL-3.0`), automatically syncing every discovered route and service with ARTEX's shared SQLite database (`~/.gemini/artex/artex.db`).

> [!TIP]
> **Zero Context Bloat on Minified Bundles:**
> Instead of reading multi-megabyte `index-*.js` files into the prompt, `artex_harvest_static` and `artex_route_perm_map` recursively expand **Webpack (`__webpack_require__.u`)** and **Vite (`__vite__mapDeps`)** chunk manifests out of context, returning clean lists of endpoints, SPA routes and RBAC permission trees.

---

## The 6 Native Rust MCP Tools

| Tool | Category | Native ARM64 Function |
| :--- | :--- | :--- |
| `artex_recon_status` | Diagnostics | Verifies Python 3, Node.js, ARM64 Headless Chromium (`runtime/bin/chrome`) and the connection to `artex.db`. |
| `artex_harvest_static` | SPA / JS Bundles | Recursive harvesting of static JS chunks (authorized URL or local `dist/`/`out/` folder) and sync to the Asset Graph. |
| `artex_route_perm_map` | Routes & RBAC | Rebuilds `route_map.json` and permission code trees (`role_permissions_stub.json`) from frontend modules. |
| `artex_source_api_scan` | Source Code | Native Rust scanner for **Next.js App Router, Express, Fastify, FastAPI, Flask, Go and Spring**, detecting endpoints with no authentication references. |
| `artex_enrich_target` | HTTP/TLS Posture | Passive 1-request probe of in-scope targets: `<title>`, technology stack, `CORS` and missing headers (`CSP`, `HSTS`, `X-Frame-Options`). |
| `artex_openapi_diff` | Shadow APIs | Compares your `openapi.json` / `swagger.json` against the real endpoints in the Asset Graph to discover undocumented ghost routes. |

---

## Included Skills

- **`artex-api-recon`:** structured static and dynamic API surface discovery flow compatible with `chrome-devtools-plugin` on Android.
- **`artex-surface-sync`:** inventory and hierarchical sync of domains, services and endpoints into ARTEX's Dual Graph.
