use crate::config::{
    adb_bin_path, ensure_pkg_installed, ensure_wrappers_installed, hub_ssh_key_path,
    hub_ssh_pub_path, is_cli_wrapper_healthy, now_unix, scp_bin_path, ssh_bin_path, DeviceProfile,
    HubConfig, VERSION,
};
use crate::net_discover::{discover_all, list_local_interfaces, tcp_probe, LocalInterface};
use crate::otg_bridge::{
    check_otg_bridge_health, list_otg_devices, otg_connect_adb, otg_disconnect,
    otg_serial_exchange, OtgBridgeStatus,
};
use crate::remote_adb::{
    list_adb_devices, remote_android_connect, remote_android_diagnose, remote_android_exec,
    AdbDeviceEntry,
};
use crate::ssh_pc::{
    detect_remote_os, ensure_ssh_ready, generate_bootstrap, pc_diagnose, pc_exec, pc_transfer,
    read_hub_public_key, resolve_ssh_target,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, BufWriter, Write};

const SERVER_NAME: &str = "agy-device-hub";

#[derive(Debug, Serialize)]
pub struct HubStatus {
    pub version: &'static str,
    pub ssh_installed: bool,
    pub ssh_path: Option<String>,
    pub scp_installed: bool,
    pub adb_installed: bool,
    pub adb_path: Option<String>,
    pub ssh_key_present: bool,
    pub ssh_key_path: String,
    pub ssh_public_key: Option<String>,
    pub cli_wrapper_healthy: bool,
    pub profiles_count: usize,
    pub local_interfaces: Vec<LocalInterface>,
    pub usb_tethering_active: bool,
    pub adb_devices: Vec<AdbDeviceEntry>,
    pub otg_bridge: OtgBridgeStatus,
}

pub fn collect_status() -> HubStatus {
    let cfg = HubConfig::load();
    let ssh = ssh_bin_path();
    let scp = scp_bin_path();
    let adb = adb_bin_path();
    let key_path = hub_ssh_key_path();
    let pub_key = read_hub_public_key();
    let ifaces = list_local_interfaces();
    let usb_tether = ifaces.iter().any(|i| i.kind == "usb_tethering");
    let adb_devices = list_adb_devices(&cfg);
    let otg = check_otg_bridge_health(&cfg, 500);

    HubStatus {
        version: VERSION,
        ssh_installed: ssh.is_some(),
        ssh_path: ssh.map(|p| p.display().to_string()),
        scp_installed: scp.is_some(),
        adb_installed: adb.is_some(),
        adb_path: adb.map(|p| p.display().to_string()),
        ssh_key_present: key_path.is_file() && hub_ssh_pub_path().is_file(),
        ssh_key_path: key_path.display().to_string(),
        ssh_public_key: pub_key,
        cli_wrapper_healthy: is_cli_wrapper_healthy(),
        profiles_count: cfg.profiles.len(),
        local_interfaces: ifaces,
        usb_tethering_active: usb_tether,
        adb_devices,
        otg_bridge: otg,
    }
}

pub fn run_hub_setup() -> Result<Value, String> {
    ensure_wrappers_installed()?;
    let adb_res = ensure_pkg_installed("android-tools", "adb")
        .unwrap_or_else(|e| format!("warning: {e}"));
    let (ssh_res, pub_key) = match ensure_ssh_ready() {
        Ok((m, k)) => (m, k),
        Err(e) => (format!("warning: {e}"), None),
    };
    let status = collect_status();
    Ok(json!({
        "ok": status.ssh_installed && status.adb_installed,
        "adb_setup": adb_res,
        "ssh_setup": ssh_res,
        "ssh_public_key": pub_key,
        "status": status
    }))
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "hub_status",
            "description": "Inspect AGY Device Hub readiness: OpenSSH, ADB, Ed25519 rescue key, active USB Tethering/Wi-Fi/Tailscale interfaces, saved device profiles, connected ADB targets, and Antigravity APK USB OTG Bridge health (127.0.0.1:45159).",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "hub_setup",
            "description": "One-time setup: installs `openssh` and `android-tools` via `pkg` if missing, generates the dedicated `~/.ssh/agy_device_hub_ed25519` keypair, and installs/repairs `$PREFIX/bin/agy-hub` and `$PREFIX/bin/agy-hub-setup` wrappers without touching `runtime/bin`.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "hub_discover",
            "description": "Zero-config cross-device discovery across USB Tethering (`rndis0`/`usb0` PCs), LAN/Hotspot neighbors (probing SSH:22, WinRM:5985, RDP:3389, ADB:5555), zero-polling mDNS (`_ssh._tcp`, `_adb-tls-connect._tcp`, `_adb-tls-pairing._tcp`), Tailscale peers, and USB OTG devices via the Antigravity APK bridge.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scan_ms": { "type": "integer", "description": "mDNS scan duration in ms (default 1200, range 200-5000)" }
                }
            }
        },
        {
            "name": "hub_profile_manage",
            "description": "Manage saved target device profiles (`list`, `add`, `update`, `remove`, `test`) for Windows, macOS, Ubuntu/Linux PCs and remote Android/serial targets in `~/.gemini/config/agy-device-hub.json`.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["list", "add", "update", "remove", "test"] },
                    "name": { "type": "string", "description": "Profile alias/name (e.g. 'office-win11', 'ubuntu-rig', 'pixel-client')" },
                    "kind": { "type": "string", "enum": ["pc", "android", "serial"], "description": "Device category (default 'pc')" },
                    "os": { "type": "string", "enum": ["windows", "macos", "linux", "android", "unknown"] },
                    "transport": { "type": "string", "enum": ["ssh", "adb_wifi", "adb_otg", "serial_otg"] },
                    "host": { "type": "string", "description": "IP address or hostname" },
                    "port": { "type": "integer", "description": "SSH or ADB TCP port (default 22 for SSH, 5555 for ADB)" },
                    "user": { "type": "string", "description": "SSH username on target PC" },
                    "identity_file": { "type": "string", "description": "Optional custom SSH private key path" },
                    "serial": { "type": "string", "description": "Optional ADB serial or OTG endpoint" },
                    "notes": { "type": "string", "description": "Optional device notes" }
                },
                "required": ["action"]
            }
        },
        {
            "name": "hub_bootstrap_script",
            "description": "Generate a plug-and-play copy-paste 1-line setup command containing this phone's Ed25519 SSH public key to enable SSH and authorize Antigravity on a target Windows (PowerShell), macOS, Ubuntu/Linux PC, or Android guide.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_os": { "type": "string", "enum": ["windows", "macos", "ubuntu", "linux", "android"] }
                },
                "required": ["target_os"]
            }
        },
        {
            "name": "pc_diagnose",
            "description": "Run a single-call, read-only cross-OS health & triage report on a Windows, macOS, or Ubuntu/Linux PC over SSH (LAN, Tailscale, or USB Tethering). Auto-detects the OS and collects CPU/RAM/disk, top processes, failed services, recent Event Log / journalctl / macOS errors, network IPs, and battery/thermals.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": { "type": "string", "description": "Saved profile name OR raw `user@host[:port]`" },
                    "user": { "type": "string", "description": "Optional SSH username override" },
                    "port": { "type": "integer", "description": "Optional SSH port override (default 22)" },
                    "os": { "type": "string", "enum": ["auto", "windows", "macos", "linux"], "description": "Optional OS hint (default 'auto')" },
                    "identity_file": { "type": "string", "description": "Optional SSH key path override" },
                    "timeout_ms": { "type": "integer", "description": "Max diagnostic time in ms (default 30000)" }
                },
                "required": ["target"]
            }
        },
        {
            "name": "pc_exec",
            "description": "Execute a Bash/sh or PowerShell/cmd command on a target Windows, macOS, or Linux PC over multiplexed SSH. On Windows, automatically uses UTF-16LE Base64 `-EncodedCommand` so quotes and Unicode never break.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": { "type": "string", "description": "Saved profile name OR raw `user@host[:port]`" },
                    "command": { "type": "string", "description": "Command or script to run on the target PC" },
                    "shell": { "type": "string", "enum": ["auto", "bash", "powershell", "cmd"], "description": "Shell wrapper (default 'auto' -> PowerShell on Windows, sh on Linux/macOS)" },
                    "user": { "type": "string" },
                    "port": { "type": "integer" },
                    "os": { "type": "string", "enum": ["auto", "windows", "macos", "linux"] },
                    "identity_file": { "type": "string" },
                    "timeout_ms": { "type": "integer", "description": "Timeout in ms (default 25000)" },
                    "allow_destructive": { "type": "boolean", "description": "Explicitly allow destructive disk/wipe commands (default false)" }
                },
                "required": ["target", "command"]
            }
        },
        {
            "name": "pc_file_transfer",
            "description": "Pull crash dumps/logs from a target PC to Android or push repair scripts to the PC over SCP.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": { "type": "string", "description": "Saved profile name OR raw `user@host[:port]`" },
                    "direction": { "type": "string", "enum": ["pull", "push"] },
                    "remote_path": { "type": "string" },
                    "local_path": { "type": "string" },
                    "recursive": { "type": "boolean", "description": "Copy directories recursively (default false)" },
                    "user": { "type": "string" },
                    "port": { "type": "integer" },
                    "identity_file": { "type": "string" },
                    "timeout_ms": { "type": "integer", "description": "Timeout in ms (default 60000)" }
                },
                "required": ["target", "direction", "remote_path", "local_path"]
            }
        },
        {
            "name": "otg_usb_list",
            "description": "List physical USB OTG devices (other Android phones in ADB/Fastboot mode and USB-Serial adapters) exposed by the Antigravity APK `UsbManager` bridge (`127.0.0.1:45159` or `AGY_USB_BRIDGE_URL`) plus any direct USB ADB devices.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "otg_usb_connect",
            "description": "Connect or disconnect another Android phone plugged in via a USB-C OTG cable using the Antigravity APK `UsbManager` bridge: requests Android USB permission if needed, opens the local TCP<->USB Bulk tunnel, runs `adb connect 127.0.0.1:<port>`, and optionally promotes `adb tcpip 5555`.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["connect", "disconnect"], "description": "Default 'connect'" },
                    "device_id": { "type": "integer", "description": "Optional USB device_id from `otg_usb_list`; auto-selects first ADB OTG phone if omitted" },
                    "bridge_port": { "type": "integer", "description": "Optional bridge port when action='disconnect'" },
                    "auto_request_permission": { "type": "boolean", "description": "Prompt Android UsbManager permission dialog if not granted (default true)" },
                    "promote_tcpip": { "type": "boolean", "description": "Also enable `adb tcpip 5555` on the target phone so you can unplug the cable afterwards (default false)" }
                }
            }
        },
        {
            "name": "otg_serial_exec",
            "description": "Send a command and read console output from a USB-Serial OTG adapter (CH340, FTDI, CP210x, CDC-ACM — routers, Raspberry Pi, ESP32, Linux UART) tunneled via the Antigravity APK USB OTG Bridge.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "device_id": { "type": "integer", "description": "Optional USB device_id from `otg_usb_list`" },
                    "command": { "type": "string", "description": "Optional text command to write before reading" },
                    "baud_rate": { "type": "integer", "description": "Serial baud rate (default 115200)" },
                    "read_ms": { "type": "integer", "description": "Read window in milliseconds (default 1500)" },
                    "append_newline": { "type": "boolean", "description": "Append CRLF after command (default true)" }
                }
            }
        },
        {
            "name": "remote_android_connect",
            "description": "Connect to another Android phone via Wireless Debugging (`wireless_pair` with 6-digit code over Wi-Fi/Hotspot, or `wireless_connect` with saved RSA key), via USB OTG (`otg`), or `disconnect` without touching local `127.0.0.1:5555`.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mode": { "type": "string", "enum": ["wireless_pair", "wireless_connect", "otg", "disconnect"] },
                    "endpoint": { "type": "string", "description": "Target `<ip>:<port>` (or pairing endpoint for `wireless_pair`, or serial for `disconnect`). Auto-discovered via mDNS for remote phones if omitted." },
                    "pairing_code": { "type": "string", "description": "6-digit Wireless Debugging pairing code (for mode='wireless_pair')" },
                    "connect_endpoint": { "type": "string", "description": "Optional main Wireless Debugging connect port or `<ip>:<port>` after pairing" },
                    "device_id": { "type": "integer", "description": "Optional USB OTG device_id when mode='otg'" },
                    "promote_tcpip": { "type": "boolean", "description": "For mode='otg', also enable tcpip 5555 on target phone (default false)" },
                    "allow_local": { "type": "boolean", "description": "Allow disconnecting local 127.0.0.1:5555 (default false)" }
                },
                "required": ["mode"]
            }
        },
        {
            "name": "remote_android_diagnose",
            "description": "Run a comprehensive read-only health & crash triage on an external Android phone connected over USB OTG or Wireless ADB: model/OS, battery health & temp, storage/RAM pressure, top CPU apps, thermals, network IPs, and recent crash logcat.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "serial": { "type": "string", "description": "Target ADB serial or saved profile name; auto-selects first connected external Android phone if omitted" },
                    "include_packages": { "type": "boolean", "description": "Include list of installed 3rd-party packages (default false)" },
                    "allow_local": { "type": "boolean", "description": "Allow diagnosing host phone 127.0.0.1:5555 (default false)" }
                }
            }
        },
        {
            "name": "remote_android_exec",
            "description": "Execute targeted diagnostics or repairs on an external Android phone (USB OTG or Wireless ADB): `shell`, `logcat`, `screenshot` (saved PNG for visual inspection), `pull`, `push`, `install_apk`, `packages`, or `reboot`.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["shell", "logcat", "screenshot", "pull", "push", "install_apk", "packages", "reboot"] },
                    "serial": { "type": "string", "description": "Target ADB serial or saved profile name (auto-selects external phone if omitted)" },
                    "command": { "type": "string", "description": "Shell command (for action='shell')" },
                    "remote_path": { "type": "string", "description": "Path on remote Android (for pull/push)" },
                    "local_path": { "type": "string", "description": "Local path on host Android (for pull/push/install_apk/screenshot)" },
                    "lines": { "type": "integer", "description": "Number of logcat lines (default 120)" },
                    "tag": { "type": "string", "description": "Optional logcat tag filter" },
                    "reboot_mode": { "type": "string", "enum": ["normal", "recovery", "bootloader"] },
                    "allow_local": { "type": "boolean", "description": "Default false" },
                    "timeout_ms": { "type": "integer", "description": "Timeout in ms (default 20000)" }
                },
                "required": ["action"]
            }
        }
    ])
}

fn handle_profile_manage(args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing required 'action' parameter".to_string())?;
    let mut cfg = HubConfig::load();

    match action {
        "list" => Ok(json!({
            "count": cfg.profiles.len(),
            "profiles": cfg.profiles
        })),
        "add" | "update" => {
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "Missing required 'name' parameter".to_string())?;
            let id: String = name
                .to_ascii_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
                .collect();

            let existing_idx = cfg
                .profiles
                .iter()
                .position(|p| p.id == id || p.name.eq_ignore_ascii_case(name));

            if action == "update" && existing_idx.is_none() {
                return Err(format!("Profile '{name}' not found"));
            }

            let base = existing_idx.map(|i| cfg.profiles[i].clone());
            let kind = args
                .get("kind")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .or_else(|| base.as_ref().map(|b| b.kind.clone()))
                .unwrap_or_else(|| "pc".to_string());
            let default_transport = match kind.as_str() {
                "android" => "adb_wifi",
                "serial" => "serial_otg",
                _ => "ssh",
            };
            let transport = args
                .get("transport")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .or_else(|| base.as_ref().map(|b| b.transport.clone()))
                .unwrap_or_else(|| default_transport.to_string());
            let os = args
                .get("os")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .or_else(|| base.as_ref().map(|b| b.os.clone()))
                .unwrap_or_else(|| if kind == "android" { "android".to_string() } else { "unknown".to_string() });

            let profile = DeviceProfile {
                id: id.clone(),
                name: name.to_string(),
                kind,
                os,
                transport,
                host: args
                    .get("host")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .or_else(|| base.as_ref().and_then(|b| b.host.clone())),
                port: args
                    .get("port")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as u16)
                    .or_else(|| base.as_ref().and_then(|b| b.port)),
                user: args
                    .get("user")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .or_else(|| base.as_ref().and_then(|b| b.user.clone())),
                identity_file: args
                    .get("identity_file")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .or_else(|| base.as_ref().and_then(|b| b.identity_file.clone())),
                serial: args
                    .get("serial")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .or_else(|| base.as_ref().and_then(|b| b.serial.clone())),
                notes: args
                    .get("notes")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .or_else(|| base.as_ref().and_then(|b| b.notes.clone())),
                last_seen_unix: Some(now_unix()),
            };

            if let Some(i) = existing_idx {
                cfg.profiles[i] = profile.clone();
            } else {
                cfg.profiles.push(profile.clone());
            }
            cfg.save()?;
            Ok(json!({ "ok": true, "saved": profile }))
        }
        "remove" => {
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing 'name' to remove".to_string())?;
            let before = cfg.profiles.len();
            cfg.profiles
                .retain(|p| !p.name.eq_ignore_ascii_case(name) && !p.id.eq_ignore_ascii_case(name));
            if cfg.profiles.len() == before {
                return Err(format!("Profile '{name}' not found"));
            }
            cfg.save()?;
            Ok(json!({ "ok": true, "removed": name, "remaining": cfg.profiles.len() }))
        }
        "test" => {
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing 'name' to test".to_string())?;
            let p = cfg
                .find_profile(name)
                .cloned()
                .ok_or_else(|| format!("Profile '{name}' not found"))?;
            if p.transport == "ssh" {
                let target = resolve_ssh_target(&cfg, name, None, None, None, None)?;
                let port_open = tcp_probe(&target.host, target.port, 1_000);
                let detected_os = if port_open {
                    detect_remote_os(&target).ok()
                } else {
                    None
                };
                Ok(json!({
                    "ok": port_open && detected_os.is_some(),
                    "profile": p.name,
                    "host": target.host,
                    "port": target.port,
                    "tcp_reachable": port_open,
                    "ssh_authenticated_os": detected_os
                }))
            } else {
                let devs = list_adb_devices(&cfg);
                let matched = devs.into_iter().find(|d| {
                    p.serial.as_deref() == Some(d.serial.as_str())
                        || p.host
                            .as_deref()
                            .map(|h| d.serial.starts_with(h))
                            .unwrap_or(false)
                });
                Ok(json!({
                    "ok": matched.as_ref().map(|d| d.state == "device").unwrap_or(false),
                    "profile": p.name,
                    "matched_adb_device": matched
                }))
            }
        }
        other => Err(format!("Unknown profile action: {other}")),
    }
}

pub fn handle_tool_call(name: &str, args: &Value) -> Result<Value, String> {
    let cfg = HubConfig::load();
    match name {
        "hub_status" => serde_json::to_value(collect_status()).map_err(|e| e.to_string()),
        "hub_setup" => run_hub_setup(),
        "hub_discover" => {
            let scan_ms = args
                .get("scan_ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(1_200)
                .clamp(200, 5_000);
            serde_json::to_value(discover_all(&cfg, scan_ms)).map_err(|e| e.to_string())
        }
        "hub_profile_manage" => handle_profile_manage(args),
        "hub_bootstrap_script" => {
            let target_os = args
                .get("target_os")
                .and_then(|v| v.as_str())
                .unwrap_or("windows");
            serde_json::to_value(generate_bootstrap(target_os)).map_err(|e| e.to_string())
        }
        "pc_diagnose" => {
            let target_s = args
                .get("target")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'target' parameter".to_string())?;
            let target = resolve_ssh_target(
                &cfg,
                target_s,
                args.get("user").and_then(|v| v.as_str()),
                args.get("port").and_then(|v| v.as_u64()).map(|n| n as u16),
                args.get("os").and_then(|v| v.as_str()),
                args.get("identity_file").and_then(|v| v.as_str()),
            )?;
            let timeout_ms = args
                .get("timeout_ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(30_000)
                .clamp(5_000, 120_000);
            pc_diagnose(&target, timeout_ms)
        }
        "pc_exec" => {
            let target_s = args
                .get("target")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'target' parameter".to_string())?;
            let command = args
                .get("command")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'command' parameter".to_string())?;
            let target = resolve_ssh_target(
                &cfg,
                target_s,
                args.get("user").and_then(|v| v.as_str()),
                args.get("port").and_then(|v| v.as_u64()).map(|n| n as u16),
                args.get("os").and_then(|v| v.as_str()),
                args.get("identity_file").and_then(|v| v.as_str()),
            )?;
            let shell = args.get("shell").and_then(|v| v.as_str()).unwrap_or("auto");
            let timeout_ms = args
                .get("timeout_ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(cfg.default_ssh_timeout_ms)
                .clamp(2_000, 180_000);
            let allow_destr = args
                .get("allow_destructive")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let res = pc_exec(&target, command, shell, timeout_ms, allow_destr)?;
            serde_json::to_value(res).map_err(|e| e.to_string())
        }
        "pc_file_transfer" => {
            let target_s = args
                .get("target")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'target' parameter".to_string())?;
            let direction = args
                .get("direction")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'direction' parameter".to_string())?;
            let remote_path = args
                .get("remote_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'remote_path' parameter".to_string())?;
            let local_path = args
                .get("local_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'local_path' parameter".to_string())?;
            let recursive = args
                .get("recursive")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let timeout_ms = args
                .get("timeout_ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(60_000)
                .clamp(5_000, 300_000);
            let target = resolve_ssh_target(
                &cfg,
                target_s,
                args.get("user").and_then(|v| v.as_str()),
                args.get("port").and_then(|v| v.as_u64()).map(|n| n as u16),
                None,
                args.get("identity_file").and_then(|v| v.as_str()),
            )?;
            pc_transfer(&target, direction, remote_path, local_path, recursive, timeout_ms)
        }
        "otg_usb_list" => serde_json::to_value(list_otg_devices(&cfg)).map_err(|e| e.to_string()),
        "otg_usb_connect" => {
            let action = args
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("connect");
            let device_id = args.get("device_id").and_then(|v| v.as_i64());
            let bridge_port = args
                .get("bridge_port")
                .and_then(|v| v.as_u64())
                .map(|n| n as u16);
            if action.eq_ignore_ascii_case("disconnect") {
                otg_disconnect(&cfg, device_id, bridge_port)
            } else {
                let auto_perm = args
                    .get("auto_request_permission")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                let promote = args
                    .get("promote_tcpip")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let res = otg_connect_adb(&cfg, device_id, auto_perm, promote)?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
        }
        "otg_serial_exec" => {
            let device_id = args.get("device_id").and_then(|v| v.as_i64());
            let command = args.get("command").and_then(|v| v.as_str());
            let baud_rate = args
                .get("baud_rate")
                .and_then(|v| v.as_u64())
                .unwrap_or(115_200) as u32;
            let read_ms = args
                .get("read_ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(1_500);
            let append_nl = args
                .get("append_newline")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let res = otg_serial_exchange(&cfg, device_id, command, baud_rate, read_ms, append_nl)?;
            serde_json::to_value(res).map_err(|e| e.to_string())
        }
        "remote_android_connect" => {
            let mode = args
                .get("mode")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'mode' parameter".to_string())?;
            let endpoint = args.get("endpoint").and_then(|v| v.as_str());
            let pairing_code = args.get("pairing_code").and_then(|v| v.as_str());
            let connect_ep = args.get("connect_endpoint").and_then(|v| v.as_str());
            let device_id = args.get("device_id").and_then(|v| v.as_i64());
            let promote = args
                .get("promote_tcpip")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let allow_local = args
                .get("allow_local")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            remote_android_connect(
                &cfg,
                mode,
                endpoint,
                pairing_code,
                connect_ep,
                device_id,
                promote,
                allow_local,
            )
        }
        "remote_android_diagnose" => {
            let serial = args.get("serial").and_then(|v| v.as_str());
            let include_pkgs = args
                .get("include_packages")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let allow_local = args
                .get("allow_local")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            remote_android_diagnose(&cfg, serial, allow_local, include_pkgs)
        }
        "remote_android_exec" => {
            let action = args
                .get("action")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required 'action' parameter".to_string())?;
            let serial = args.get("serial").and_then(|v| v.as_str());
            let command = args.get("command").and_then(|v| v.as_str());
            let remote_path = args.get("remote_path").and_then(|v| v.as_str());
            let local_path = args.get("local_path").and_then(|v| v.as_str());
            let lines = args
                .get("lines")
                .and_then(|v| v.as_u64())
                .unwrap_or(120) as u32;
            let tag = args.get("tag").and_then(|v| v.as_str());
            let reboot_mode = args.get("reboot_mode").and_then(|v| v.as_str());
            let allow_local = args
                .get("allow_local")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let timeout_ms = args
                .get("timeout_ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(20_000)
                .clamp(2_000, 120_000);
            remote_android_exec(
                &cfg,
                serial,
                action,
                command,
                remote_path,
                local_path,
                lines,
                tag,
                reboot_mode,
                allow_local,
                timeout_ms,
            )
        }
        _ => Err(format!("Unknown tool: {name}")),
    }
}

fn send_json(out: &mut impl Write, use_content_length: bool, val: &Value) {
    if let Ok(bytes) = serde_json::to_vec(val) {
        if use_content_length {
            let _ = write!(out, "Content-Length: {}\r\n\r\n", bytes.len());
            let _ = out.write_all(&bytes);
        } else {
            let _ = out.write_all(&bytes);
            let _ = out.write_all(b"\n");
        }
        let _ = out.flush();
    }
}

fn read_next_message<R: BufRead>(
    reader: &mut R,
    use_content_length: &mut bool,
) -> io::Result<Option<String>> {
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if t.len() >= 15 && t[..15].eq_ignore_ascii_case("content-length:") {
            *use_content_length = true;
            let len: usize = t[15..].trim().parse().unwrap_or(0);
            loop {
                let mut hdr = String::new();
                if reader.read_line(&mut hdr)? == 0 || hdr.trim().is_empty() {
                    break;
                }
            }
            let mut body = vec![0u8; len];
            reader.read_exact(&mut body)?;
            return Ok(Some(String::from_utf8_lossy(&body).to_string()));
        }
        return Ok(Some(t.to_string()));
    }
}

pub fn run_mcp_server() -> i32 {
    let _ = ensure_wrappers_installed();

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut out = BufWriter::new(stdout.lock());
    let mut use_content_length = false;

    loop {
        let payload = match read_next_message(&mut reader, &mut use_content_length) {
            Ok(Some(msg)) => msg,
            Ok(None) | Err(_) => break,
        };
        let trimmed = payload.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(_) => {
                send_json(
                    &mut out,
                    use_content_length,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32700, "message": "Parse error" }
                    }),
                );
                continue;
            }
        };

        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let msg_id = req.get("id").cloned();

        if method == "notifications/initialized" || msg_id.is_none() {
            continue;
        }
        let id = msg_id.unwrap();

        match method {
            "initialize" => {
                let proto = req
                    .get("params")
                    .and_then(|p| p.get("protocolVersion"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("2024-11-05");
                send_json(
                    &mut out,
                    use_content_length,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "protocolVersion": proto,
                            "capabilities": { "tools": {} },
                            "serverInfo": {
                                "name": SERVER_NAME,
                                "version": VERSION
                            }
                        }
                    }),
                );
            }
            "tools/list" => {
                send_json(
                    &mut out,
                    use_content_length,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "tools": tool_definitions() }
                    }),
                );
            }
            "resources/list" => {
                send_json(
                    &mut out,
                    use_content_length,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "resources": [] }
                    }),
                );
            }
            "prompts/list" => {
                send_json(
                    &mut out,
                    use_content_length,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "prompts": [] }
                    }),
                );
            }
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
                let t_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let t_args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                match handle_tool_call(t_name, &t_args) {
                    Ok(res) => {
                        let text = serde_json::to_string_pretty(&res).unwrap_or_default();
                        send_json(
                            &mut out,
                            use_content_length,
                            &json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "result": {
                                    "content": [{ "type": "text", "text": text }]
                                }
                            }),
                        );
                    }
                    Err(err) => {
                        send_json(
                            &mut out,
                            use_content_length,
                            &json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "result": {
                                    "isError": true,
                                    "content": [{ "type": "text", "text": format!("Error: {err}") }]
                                }
                            }),
                        );
                    }
                }
            }
            "ping" => {
                send_json(
                    &mut out,
                    use_content_length,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {}
                    }),
                );
            }
            _ => {
                send_json(
                    &mut out,
                    use_content_length,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32601, "message": format!("Method not found: {method}") }
                    }),
                );
            }
        }
    }

    0
}
