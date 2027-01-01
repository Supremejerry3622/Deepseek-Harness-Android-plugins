# ARTEX Audit Core & Dual-Graph (`v1.0.0`) — Authorized Audit Engine in Rust ARM64 + SQLite WAL

Native **ARM64 (`aarch64` + `LSE`)** plugin for **Antigravity for Android** that ports the core architecture of [`jiwoochris/artex-global`](https://github.com/jiwoochris/artex-global) (`AGPL-3.0`) into an ultra-fast binary in **pure Rust (`559 KB`, `<10 MB` RAM)** on **SQLite 3.54+ WAL (`~/.gemini/artex/artex.db`)** — **zero Docker and zero PostgreSQL**.

> [!IMPORTANT]
> **Authorized Use Only (`artex-guard` Active):**
> Strictly designed to audit your own applications, local servers (`localhost` / `127.0.0.1`), isolated labs (OWASP Juice Shop, DVWA) or environments with explicit written authorization recorded in `artex_scope_configure`. Includes the `PreToolUse` hook (`artex-guard`), active by default, to block destructive commands and control scope.

---

## Architecture on Antigravity Android

1. **Anchored Dual Graph (`Asset Graph` ⇄ `Exploration Graph`):**
   - **Asset Graph (Global):** hierarchically deduplicates `root_domain → subdomain → ip → service → app → endpoint` and supports DSL search (`type=endpoint status=200 value~/api/`).
   - **Exploration Graph (Per Task):** records the `goal → intent → fact → finding` chain connected to real assets via `exploration_anchors`.
2. **Trace Sharing Between Subagents + Planner Todolist:**
   - Lets multiple subagents (`/teamwork` / `swarm`) share process observations (`artex_worker_trace`) and advance in dependency order without repeating tests.
3. **Local Mini-Dashboard Web UI (`http://127.0.0.1:8787`):**
   - Native HTTP server embedded in the Rust binary itself, with a bilingual dark interface (**ES / EN**), an interactive SVG Dual Graph diagram, severity filtering, `PreToolUse` auditing and one-click download of **CSV** and **Markdown** reports.

---

## The 12 Native Rust MCP Tools

| Tool | Category | Native ARM64 Function |
| :--- | :--- | :--- |
| `artex_audit_status` | Diagnostics | Rust engine status, SQLite WAL version, Dual Graph counts and `:8787` Dashboard status. |
| `artex_scope_configure` | Scope & Guard | Configures authorized domains/IPs and custom `PreToolUse` interception rules. |
| `artex_task_manage` | Orchestration | Creates/lists audit tasks and manages the shared Planner todolist with dependencies. |
| `artex_asset_upsert` | Asset Graph | Inserts and deduplicates nodes in the global asset graph with parent-child links. |
| `artex_asset_dsl_search` | Asset Graph | Fast DSL query (`type=endpoint`, `host~api`, `tech~next`, `status=200`). |
| `artex_graph_record` | Exploration Graph | Records `goal`, `intent`, `fact`, `hint`, lineage edges and anchors to `asset_ids` (`prove_goal`). |
| `artex_graph_overview` | Dual Graph | Full snapshot of goals, intents, facts, findings and the surface pending audit. |
| `artex_worker_trace` | Multi-Agent | Shares and searches execution traces between workers (`record`, `search`, `get`). |
| `artex_finding_manage` | Vulnerabilities | Registers, updates or re-verifies (`retested_fixed`) findings with **CVSS v3.1**, **CWE** and mitigation. |
| `artex_evidence_archive` | Evidence | Archives sanitized HTTP requests/responses with an integrity fingerprint linked to each finding. |
| `artex_report_export` | Deliverables | Exports executive and technical reports as **Markdown (`.md`)** or **CSV (`.csv`)** in Spanish or English. |
| `artex_dashboard_server` | Web Console | Starts, stops or opens (`xdg-open`) the local Mini-Dashboard at `http://127.0.0.1:8787`. |

---

## Terminal CLI (`$PREFIX/bin/artex-audit`)

```bash
artex-audit status
artex-audit dashboard open      # Starts http://127.0.0.1:8787 and opens it in the Android browser
artex-audit report markdown     # Exports the full report as Markdown
artex-audit report csv          # Exports the findings table as CSV
```
