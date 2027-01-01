# AGY Device Hub (Rescue Bridge) v1.0.0 — Portable Diagnostics Hub in Rust ARM64

**`agy-device-hub` (`v1.0.0`)** turns **Antigravity for Android** into a plug-and-play portable station to discover, diagnose and repair **other devices** (**Windows, macOS, Ubuntu/Linux, other Android phones and USB-Serial UART consoles**) directly from your phone with as little manual setup as possible.

---

## What it solves

1. **PC diagnostics (Windows, macOS and Ubuntu/Linux) over Wi-Fi, Tailscale or USB cable:**
   - **No Wi-Fi or router (USB tethering):** connect the phone by USB cable to any PC, enable *USB tethering* on Android and run `hub_discover`: it automatically detects the `rndis0`/`usb0` interface, the PC's IP and its active ports (`SSH:22`, `WinRM:5985`, `RDP:3389`).
   - **1-line onboarding (`hub_bootstrap_script`):** generates a copy-paste-ready command (Admin PowerShell on Windows, Bash/Zsh on macOS and Ubuntu) using your phone's dedicated Ed25519 key (`~/.ssh/agy_device_hub_ed25519`).
   - **Cross-OS triage in 1 call (`pc_diagnose`):** detects the operating system automatically and collects CPU/RAM, disks, heavy processes, failed services, recent errors (*Event Viewer* / `journalctl` / `log show`), network and battery/temperature.
   - **Safe execution (`pc_exec` + `pc_file_transfer`):** on Windows it automatically encodes PowerShell as UTF-16LE Base64 (`-EncodedCommand`) to avoid quote/Unicode errors, blocks destructive commands without explicit confirmation and transfers logs/scripts over SCP.

2. **Diagnostics for other Android phones (USB-C OTG cable or Wireless debugging):**
   - **Direct USB-C OTG cable (`otg_usb_list`, `otg_usb_connect`):** integrates with the `UsbManager` bridge of the Antigravity APK (`127.0.0.1:45159` or `~/.gemini/runtime/usb-otg-bridge.json`), requests the native USB permission, opens the local TCP↔USB Bulk tunnel and runs `adb connect` automatically (with a `--tcpip` option to unplug the cable afterwards).
   - **Cable-free over Wi-Fi or Hotspot (`remote_android_connect`):** zero-battery mDNS discovery and wireless ADB pairing/reconnection fully isolating your local loopback (`127.0.0.1:5555` / `emulator-5554`).
   - **Full remote triage (`remote_android_diagnose`, `remote_android_exec`):** battery/temperature, storage, RAM, processes, crash buffer (`logcat -b crash`), PNG screenshots for visual inspection, APK installation and file transfer.

3. **USB-Serial UART consoles over OTG (`otg_serial_exec`):**
   - Communicate with routers, Raspberry Pi, Linux boards or ESP32 microcontrollers through `CH340`, `FTDI`, `CP210x` or `CDC-ACM` adapters via the OTG bridge's serial tunnel.

---

## 14 Native MCP Tools

| Category | Tools |
| :--- | :--- |
| **Hub & Discovery** | `hub_status`, `hub_setup`, `hub_discover`, `hub_profile_manage`, `hub_bootstrap_script` |
| **PCs (SSH / PowerShell / Bash)** | `pc_diagnose`, `pc_exec`, `pc_file_transfer` |
| **USB OTG Bridge (APK)** | `otg_usb_list`, `otg_usb_connect`, `otg_serial_exec` |
| **Remote Android (OTG / Wi-Fi)** | `remote_android_connect`, `remote_android_diagnose`, `remote_android_exec` |

## Quick Start

```bash
agy-hub-setup                  # Installs openssh + android-tools and creates an Ed25519 key
agy-hub discover               # Scans USB tethering, LAN mDNS, Tailscale and USB OTG
agy-hub bootstrap windows      # Generates a PowerShell 1-liner to pair a Windows PC
agy-hub otg list               # Lists USB OTG devices exposed by the APK
agy-hub android diag           # Quick diagnostics of the connected remote/OTG Android
```
