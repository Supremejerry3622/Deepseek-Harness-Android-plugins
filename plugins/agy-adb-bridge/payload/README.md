# AGY ADB Bridge v1.0.1 — Native `uid=2000(shell)` Bridge in Rust ARM64

**`agy-adb-bridge` (`v1.0.1`)** is an MCP + CLI plugin compiled in **native ARM64 Rust (`aarch64`)** for **Antigravity for Android** that removes the dependency on an external background Shizuku app, avoiding disconnections and battery-killing issues on Xiaomi MIUI / HyperOS.

---

## What it solves

1. **Persistent RSA key (`$HOME/.android/adbkey`) + `adb tcpip 5555`:**
   * You pair **just once** with the 6-digit code from *Wireless debugging*.
   * The bridge enables local `127.0.0.1:5555` so `uid=2000(shell)` keeps working **even if you turn Wi-Fi off or switch to mobile data** (until the next device reboot).
2. **Self-healing smart wrapper in `$PREFIX/bin/rish`:**
   * Does not touch `/data/user/0/com.agy/files/runtime/bin/rish`.
   * Repairs itself instantly if an update or restart of `com.agy` overwrites `$PREFIX/bin/rish`.
   * If `adb` is not paired yet, it falls back cleanly to Shizuku with a **strict 2-second watchdog** so it never hangs.
3. **On-demand mDNS auto-discovery (`224.0.0.251:5353`):**
   * 0% battery usage at rest (zero background processes or polling).
   * Automatically detects the dynamic `_adb-tls-pairing._tcp` and `_adb-tls-connect._tcp` ports.

---

## The 7 Included MCP Tools

1. `adb_bridge_status`: Full diagnostics (`127.0.0.1:5555`, RSA key, active backend, mDNS, `$PREFIX/bin/rish` health and Shizuku fallback).
2. `adb_bridge_discover`: On-demand mDNS scan for active Wireless debugging ports.
3. `adb_bridge_pair`: One-time pairing with a 6-digit code (`adb pair`), TLS connection, automatic promotion to `tcpip 5555` and `uid=2000(shell)` verification.
4. `adb_bridge_connect`: Fast reconnect after a reboot using your `$HOME/.android/adbkey` key without pairing again.
5. `adb_bridge_shell`: Run any command as `uid=2000(shell)`.
6. `adb_bridge_configure`: Switch between `tcpip`, `tls_only` or `shizuku_only` mode, local port or quick disconnect.
7. `adb_bridge_setup`: Installs `android-tools` (`adb`) via `pkg` and repairs wrappers in `$PREFIX/bin`.

---

## Quick Start

```sh
# 1. Check bridge status:
agy-adb status

# 2. Pair once (with Wireless debugging -> 6-digit code open):
agy-adb pair 123456

# 3. Run any elevated command with rish or agy-adb:
rish -c "id"
agy-adb exec "pm list packages -3"
```
