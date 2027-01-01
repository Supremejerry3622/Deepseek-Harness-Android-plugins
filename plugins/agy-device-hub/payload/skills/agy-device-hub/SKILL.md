---
name: agy-device-hub
description: Native Android ARM64 portable IT diagnostic and rescue hub for inspecting and repairing external PCs (Windows, macOS, Ubuntu/Linux over LAN, Tailscale, or USB Tethering) and external Android phones (over Wireless Debugging Wi-Fi/Hotspot or direct USB-C OTG cable via Antigravity's APK UsbManager bridge, plus USB-Serial UART consoles). Use whenever discovering, onboarding, diagnosing, transferring logs, or repairing other devices from Android.
---

# AGY Device Hub (Rescue Bridge — Native Rust ARM64)

`agy-device-hub` turns Antigravity on Android into a plug-and-play portable diagnostic center for **other** devices — **Windows, macOS, Ubuntu/Linux PCs**, **other Android phones**, and **USB-Serial consoles** — while keeping `agy-adb-bridge`'s local loopback (`127.0.0.1:5555`) untouched.

## First-Time Setup

1. Call `hub_status` to check `openssh`, `adb`, the dedicated Ed25519 key (`~/.ssh/agy_device_hub_ed25519`), active network/USB Tethering interfaces, and the Antigravity APK USB OTG Bridge (`127.0.0.1:45159`).
2. If `ssh_installed`, `adb_installed`, or `ssh_key_present` is `false`, call `hub_setup` (or run `agy-hub-setup`). It installs missing packages via `pkg`, generates the Ed25519 rescue key (`0600`), and installs `$PREFIX/bin/{agy-hub,agy-hub-setup}` without touching `$HOME/runtime/bin/`.

---

## Workflow 1: Diagnosing PCs (Windows, macOS, Ubuntu/Linux)

### Zero-Wi-Fi Option: USB Tethering Cable
Plug your Android phone into any Windows, macOS, or Linux PC with a USB cable and turn on **USB Tethering** in Android Settings. Android creates a private point-to-point network (`rndis0` / `usb0`) with no Wi-Fi or router needed.

### Step-by-Step
1. **Discover (`hub_discover`):** Automatically detects active `usb_tethering` PCs, LAN/Hotspot neighbors (probing SSH:22, WinRM:5985, RDP:3389), mDNS `_ssh._tcp` hosts, and Tailscale peers.
2. **1-Line Onboarding (`hub_bootstrap_script`):** If the PC doesn't have SSH enabled or this phone's key authorized yet, call `hub_bootstrap_script(target_os: "windows" | "macos" | "ubuntu")` and give the user the generated 1-liner containing `~/.ssh/agy_device_hub_ed25519.pub`.
3. **Save Profile (`hub_profile_manage`):** Store recurring targets (`action: "add"`, `name`, `kind: "pc"`, `os`, `host`, `user`, `port`).
4. **Read-Only Triage First (`pc_diagnose`):** Run one-call cross-OS diagnostics (auto-detects Windows PowerShell vs macOS vs Linux and collects OS/uptime, CPU/RAM, disks, top processes, stopped/failed services, Event Viewer / `journalctl` / macOS error logs, network IPs, and battery/thermals).
5. **Targeted Fix (`pc_exec` / `pc_file_transfer`):** Run Bash/sh or PowerShell commands (Windows commands are automatically UTF-16LE Base64 `-EncodedCommand` encoded so quotes and Unicode never break) and pull crash dumps/logs with `pc_file_transfer`.

---

## Workflow 2: Diagnosing Other Android Phones (USB-C OTG OR Wireless)

### Option A — Direct USB-C OTG Cable (via Antigravity APK `UsbManager` Bridge)
1. Enable **USB Debugging** on the target Android phone and connect both phones with a USB-C OTG data cable.
2. Call `otg_usb_list` to see attached OTG devices from the APK bridge (`127.0.0.1:45159` or `$HOME/.gemini/runtime/usb-otg-bridge.json`) and direct USB ADB devices.
3. Call `otg_usb_connect` (or `remote_android_connect(mode: "otg")`):
   - Automatically triggers the Android USB permission dialog (`POST /v1/usb/request-permission`) if needed.
   - Opens the local TCP <-> USB Bulk tunnel (`127.0.0.1:<port>`) and runs `adb connect 127.0.0.1:<port>`.
   - If the returned state is `unauthorized`, instruct the user to unlock the **target** phone and tap **Allow USB debugging**.
   - Optionally pass `promote_tcpip: true` to enable `adb tcpip 5555` on the target phone so the cable can be unplugged afterward.
4. Run `remote_android_diagnose` and `remote_android_exec` (`shell`, `logcat`, `screenshot`, `pull`, `push`, `install_apk`, `packages`, `reboot`).

### Option B — Wireless Debugging (Wi-Fi LAN or Phone Hotspot, Zero Cables)
1. Connect the target Android phone to the same Wi-Fi network (or enable your phone's **Hotspot** and connect the target phone to it).
2. On the target phone: **Developer Options -> Wireless debugging -> Pair device with pairing code**.
3. Call `remote_android_connect(mode: "wireless_pair", endpoint: "<ip>:<pair_port>", pairing_code: "<6-digits>")` (or omit `endpoint` to auto-discover remote mDNS targets excluding this host phone).
4. Once paired, reconnect later with `remote_android_connect(mode: "wireless_connect", endpoint: "<ip>:<port>")`.

### Option C — USB-Serial OTG Consoles (Routers, Raspberry Pi, ESP32, Linux UART)
Call `otg_serial_exec(baud_rate: 115200, command: "...")` to send commands and capture UART output through the APK USB OTG serial bridge.

---

## Quick Reference (14 Native MCP Tools & CLI)

| Capability | MCP Tool | CLI Equivalent |
| :--- | :--- | :--- |
| Check SSH, ADB, Ed25519 key, USB Tethering & APK OTG Bridge | `hub_status` | `agy-hub status [--json]` |
| Install `openssh` + `android-tools`, generate key, heal wrappers | `hub_setup` | `agy-hub setup` |
| Scan USB Tethering, LAN/Hotspot, mDNS, Tailscale & USB OTG | `hub_discover` | `agy-hub discover [--ms 1200]` |
| Manage saved PC/Android/Serial device profiles | `hub_profile_manage` | `agy-hub profiles` |
| Generate 1-line onboarding command (Win/macOS/Linux/Android) | `hub_bootstrap_script` | `agy-hub bootstrap <os>` |
| One-call cross-OS PC health & error log triage | `pc_diagnose` | `agy-hub pc diag <target>` |
| Run Bash/PowerShell/cmd command on target PC | `pc_exec` | `agy-hub pc exec <target> "<cmd>"` |
| Pull logs / push fix scripts over SCP | `pc_file_transfer` | — |
| List USB OTG devices (ADB / Fastboot / Serial) | `otg_usb_list` | `agy-hub otg list` |
| Connect / disconnect Android phone over USB-C OTG cable | `otg_usb_connect` | `agy-hub otg connect [--tcpip]` |
| Communicate over USB-Serial OTG UART console | `otg_serial_exec` | — |
| Pair / connect / disconnect external Android phone | `remote_android_connect` | `agy-hub android pair/connect` |
| One-call health, battery, storage & crash triage on target Android | `remote_android_diagnose` | `agy-hub android diag [serial]` |
| Run shell, logcat, screenshot, pull/push, APK install, reboot | `remote_android_exec` | `agy-hub android list` |

## Safety Guardrails
- Always start with read-only triage (`pc_diagnose` or `remote_android_diagnose`) before modifying services, files, or packages on a target device.
- `remote_android_*` tools refuse targeting local `127.0.0.1:5555` by default (`allow_local: false`) so host `agy-adb-bridge` sessions are never disrupted.
- `pc_exec` blocks destructive wipe/format commands unless the user explicitly approves and `allow_destructive: true` is passed.
- APK USB OTG integration contract is documented in `docs/OTG_BRIDGE_SPEC.md`.
