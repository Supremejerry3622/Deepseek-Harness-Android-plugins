# ARTEX Blue-Team Defense & Triage (`v1.0.0`) — Sigma/Suricata Detection, MITRE ATT&CK v16 and Forensic Triage in Rust ARM64

Native **ARM64 (`aarch64` + `LSE`)** plugin for **Antigravity for Android** that ports the full `detections/` directory and defensive guide of [`jiwoochris/artex-global`](https://github.com/jiwoochris/artex-global) (`AGPL-3.0`) into an incident response and threat hunting engine in **pure Rust (`451 KB`)**.

> [!NOTE]
> **Defensive and Forensic Approach (Read-Only):**
> Helps Blue-Team teams and developers understand, detect and block AI-agent automated attacks through signatures verified in source code, behavioral correlations (velocity and *fan-out*) and local triage without modifying the system.

---

## The 6 Native Rust MCP Tools

| Tool | Category | Native ARM64 Function |
| :--- | :--- | :--- |
| `artex_defense_status` | Diagnostics | Inventory of atomic/correlation Sigma rules, Suricata SIDs, MISP attributes, ATT&CK techniques and Shizuku `rish`. |
| `artex_host_triage` | Host Forensics | Read-only triage (ports `8787`/`8788`, MITM CA `_ca/mitmproxy-ca-cert.pem`, `HTTP_PROXY` + `SSL_CERT_FILE`/`NODE_EXTRA_CA_CERTS` injection in `/proc` and log markers; supports `use_rish: true`). |
| `artex_sigma_scan` | Sigma Engine | Evaluates ARTEX's **9 Sigma rules** (5 atomic + 4 correlations: *Scan Velocity*, *Distinct-Host Fan-Out*, *Guard Burst* and *Destructive Co-occurrence*) over logs or JSONL. |
| `artex_suricata_inspect` | Network / IDS | Inspects/exports `artex.rules` (SIDs `1000001`–`1000003`) and audits HTTP access logs for `artex-enrich/` and `norma/` agents. |
| `artex_ioc_lookup` | Threat Intel | Queries or exports verified indicators in **MISP (`artex_indicators.misp.json`)** or **CSV (`artex_indicators.csv`)** format for SIEM. |
| `artex_attack_coverage` | MITRE ATT&CK | Returns the **ATT&CK Navigator v16** layer (`T1595`, `T1592`, `T1105`, `T1059`, `T1485`, `T1561.002`, `T1489`, `T1557`) and generates an anti-IDOR and rate-limiting hardening checklist. |

---

## Terminal CLI (`$PREFIX/bin/artex-defense`)

```bash
artex-defense status
artex-defense triage
```
