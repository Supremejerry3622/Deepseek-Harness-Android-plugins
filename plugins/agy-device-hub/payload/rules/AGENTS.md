# AGY Device Hub (Rescue Bridge) Rules — Android ARM64

When the `agy-device-hub` plugin is enabled on Antigravity for Android:

1. **Prefer Native `agy-device-hub` Rust MCP Tools for External Device Diagnostics & Repair:**
   - Use `agy-device-hub` (`hub_discover`, `hub_bootstrap_script`, `hub_profile_manage`, `pc_diagnose`, `pc_exec`, `pc_file_transfer`, `otg_usb_list`, `otg_usb_connect`, `otg_serial_exec`, `remote_android_connect`, `remote_android_diagnose`, `remote_android_exec`) whenever inspecting or repairing **other devices** (Windows, macOS, Ubuntu/Linux PCs, other Android phones, or USB-Serial consoles).
   - Keep `agy-adb-bridge` strictly for local host `uid=2000(shell)` (`127.0.0.1:5555` / `rish`) operations on this phone; never disconnect `127.0.0.1:5555` when managing external Android devices.

2. **Triage First, Repair With Consent:**
   - Start every cross-device diagnosis with read-only inspection (`pc_diagnose` or `remote_android_diagnose`) before changing system services, deleting files, installing packages, or rebooting a target machine.
   - Never pass `allow_destructive: true` to `pc_exec` or trigger `remote_android_exec(action: "reboot")` without explicit user confirmation.

3. **Zero-Friction Transports (Wi-Fi, USB Tethering, and USB-C OTG):**
   - For PCs without Wi-Fi/router access, guide the user to plug in a USB cable and enable **USB Tethering** on Android, then run `hub_discover` to auto-detect the PC IP over `rndis0`/`usb0`.
   - For external Android phones over **USB-C OTG**, call `otg_usb_list` and `otg_usb_connect` (which talk to Antigravity APK's `UsbManager` bridge at `127.0.0.1:45159` or `$HOME/.gemini/runtime/usb-otg-bridge.json`). If the APK bridge is offline, inform the user cleanly and offer Wireless Debugging (LAN or Hotspot) via `remote_android_connect` as an immediate fallback.

4. **Android Sandbox Safety:**
   - Never modify, overwrite, or delete anything inside `/data/user/0/com.agy/files/runtime/bin/`; CLI wrappers live exclusively in `$PREFIX/bin/{agy-hub,agy-hub-setup}` and keys in `$HOME/.ssh/agy_device_hub_ed25519` (`0600`).
