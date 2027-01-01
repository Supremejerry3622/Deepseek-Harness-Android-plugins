use crate::config::{
    adb_bin_path, otg_runtime_json_path, otg_spec_path, prefix_command, run_command_timeout,
    HubConfig,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Deserialize)]
struct RuntimeBridgeDescriptor {
    url: Option<String>,
    token: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BridgeEndpoint {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub has_token: bool,
    pub source: String,
    #[serde(skip_serializing)]
    pub token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OtgUsbDevice {
    pub device_id: i64,
    #[serde(default)]
    pub device_name: Option<String>,
    #[serde(default)]
    pub vendor_id: Option<String>,
    #[serde(default)]
    pub product_id: Option<String>,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    /// "adb" | "fastboot" | "serial" | "other"
    #[serde(default = "default_other")]
    pub protocol: String,
    #[serde(default)]
    pub interface_id: Option<i64>,
    #[serde(default)]
    pub has_permission: bool,
    #[serde(default)]
    pub bridge_active: bool,
    #[serde(default)]
    pub bridge_port: Option<u16>,
    #[serde(default)]
    pub adb_endpoint: Option<String>,
}

fn default_other() -> String {
    "other".to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct DirectUsbAdbDevice {
    pub serial: String,
    pub state: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OtgBridgeStatus {
    pub bridge_online: bool,
    pub bridge_url: String,
    pub bridge_source: String,
    pub service_version: Option<String>,
    pub usb_host_supported: Option<bool>,
    pub active_bridges: Option<u64>,
    pub error: Option<String>,
    pub apk_spec_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OtgListResult {
    pub bridge: OtgBridgeStatus,
    pub otg_devices: Vec<OtgUsbDevice>,
    pub direct_adb_usb_devices: Vec<DirectUsbAdbDevice>,
    pub guidance: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OtgConnectResult {
    pub ok: bool,
    pub mode: String,
    pub device_id: Option<i64>,
    pub adb_serial: Option<String>,
    pub adb_state: Option<String>,
    pub bridge_port: Option<u16>,
    pub permission_requested: bool,
    pub promoted_tcpip: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OtgSerialResult {
    pub ok: bool,
    pub device_id: i64,
    pub bridge_port: u16,
    pub baud_rate: u32,
    pub sent_bytes: usize,
    pub received_bytes: usize,
    pub output: String,
}

fn parse_http_url(url: &str) -> Option<(String, u16)> {
    let trimmed = url.trim().trim_end_matches('/');
    let rest = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .unwrap_or(trimmed);
    let authority = rest.split('/').next()?;
    if let Some((h, p)) = authority.rsplit_once(':') {
        let port = p.parse::<u16>().ok()?;
        Some((h.to_string(), port))
    } else {
        Some((authority.to_string(), 80))
    }
}

/// Resolve the active APK USB OTG Bridge URL and optional Bearer token.
pub fn resolve_bridge_endpoint(cfg: &HubConfig) -> BridgeEndpoint {
    if let Ok(env_url) = env::var("AGY_USB_BRIDGE_URL") {
        let env_url = env_url.trim().to_string();
        if !env_url.is_empty() {
            let (host, port) = parse_http_url(&env_url).unwrap_or(("127.0.0.1".to_string(), 45159));
            let token = env::var("AGY_USB_BRIDGE_TOKEN")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            return BridgeEndpoint {
                url: env_url,
                host,
                port,
                has_token: token.is_some(),
                source: "env:AGY_USB_BRIDGE_URL".to_string(),
                token,
            };
        }
    }

    let rt_path = otg_runtime_json_path();
    if let Ok(raw) = fs::read_to_string(&rt_path) {
        if let Ok(desc) = serde_json::from_str::<RuntimeBridgeDescriptor>(&raw) {
            if let Some(u) = desc.url.filter(|s| !s.trim().is_empty()) {
                let (host, port) = parse_http_url(&u).unwrap_or(("127.0.0.1".to_string(), 45159));
                let token = desc.token.filter(|s| !s.trim().is_empty());
                return BridgeEndpoint {
                    url: u,
                    host,
                    port,
                    has_token: token.is_some(),
                    source: format!("runtime:{}", rt_path.display()),
                    token,
                };
            }
        }
    }

    let url = cfg.otg_bridge_url.clone();
    let (host, port) = parse_http_url(&url).unwrap_or(("127.0.0.1".to_string(), 45159));
    BridgeEndpoint {
        url,
        host,
        port,
        has_token: false,
        source: "default-config".to_string(),
        token: None,
    }
}

fn decode_chunked(mut input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let Some(pos) = input.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_line = String::from_utf8_lossy(&input[..pos]);
        let hex = size_line.split(';').next().unwrap_or("").trim();
        let Ok(chunk_len) = usize::from_str_radix(hex, 16) else {
            break;
        };
        input = &input[pos + 2..];
        if chunk_len == 0 || chunk_len > input.len() {
            break;
        }
        out.extend_from_slice(&input[..chunk_len]);
        input = &input[chunk_len..];
        if input.starts_with(b"\r\n") {
            input = &input[2..];
        }
    }
    out
}

/// Minimal, zero-dependency loopback HTTP/1.1 JSON client for the Antigravity APK USB OTG Bridge.
pub fn http_json_request(
    ep: &BridgeEndpoint,
    method: &str,
    path: &str,
    body: Option<&Value>,
    timeout_ms: u64,
) -> Result<(u16, Value), String> {
    let addr_str = format!("{}:{}", ep.host, ep.port);
    let addr: SocketAddr = addr_str
        .to_socket_addrs()
        .map_err(|e| format!("Invalid bridge address {addr_str}: {e}"))?
        .next()
        .ok_or_else(|| format!("Cannot resolve {addr_str}"))?;

    let connect_timeout = Duration::from_millis(timeout_ms.min(2500).max(200));
    let mut stream = TcpStream::connect_timeout(&addr, connect_timeout)
        .map_err(|e| format!("USB OTG bridge unreachable at {}: {e}", ep.url))?;

    let rw_timeout = Duration::from_millis(timeout_ms.max(400));
    let _ = stream.set_read_timeout(Some(rw_timeout));
    let _ = stream.set_write_timeout(Some(rw_timeout));

    let payload = match body {
        Some(v) => serde_json::to_vec(v).unwrap_or_default(),
        None => Vec::new(),
    };

    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {}:{}\r\nAccept: application/json\r\nConnection: close\r\n",
        ep.host, ep.port
    );
    if let Some(ref tok) = ep.token {
        req.push_str(&format!("Authorization: Bearer {tok}\r\n"));
    }
    if !payload.is_empty() || method == "POST" {
        req.push_str("Content-Type: application/json\r\n");
        req.push_str(&format!("Content-Length: {}\r\n", payload.len()));
    }
    req.push_str("\r\n");

    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("Bridge write header error: {e}"))?;
    if !payload.is_empty() {
        stream
            .write_all(&payload)
            .map_err(|e| format!("Bridge write body error: {e}"))?;
    }
    let _ = stream.flush();

    let mut raw = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let started = Instant::now();
    loop {
        if started.elapsed() > rw_timeout + Duration::from_millis(500) {
            break;
        }
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&chunk[..n]);
                if raw.len() > 2 * 1024 * 1024 {
                    break;
                }
            }
            Err(ref e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                if !raw.is_empty() {
                    break;
                }
                return Err(format!("Bridge read timeout on {method} {path}"));
            }
            Err(e) => {
                if !raw.is_empty() {
                    break;
                }
                return Err(format!("Bridge read error: {e}"));
            }
        }
    }

    let Some(split) = raw.windows(4).position(|w| w == b"\r\n\r\n") else {
        return Err("Malformed HTTP response from USB OTG bridge".to_string());
    };
    let header_text = String::from_utf8_lossy(&raw[..split]);
    let status_code = header_text
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);

    let is_chunked = header_text
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    let body_raw = &raw[split + 4..];
    let body_bytes = if is_chunked {
        decode_chunked(body_raw)
    } else {
        body_raw.to_vec()
    };

    let body_str = String::from_utf8_lossy(&body_bytes);
    let parsed: Value = serde_json::from_str(body_str.trim())
        .unwrap_or_else(|_| json!({ "raw": body_str.trim() }));
    Ok((status_code, parsed))
}

/// Probe direct USB ADB devices already visible to `$PREFIX/bin/adb devices -l` (non-TCP serials).
pub fn list_direct_adb_usb_devices() -> Vec<DirectUsbAdbDevice> {
    let Some(adb) = adb_bin_path() else {
        return Vec::new();
    };
    let mut cmd = prefix_command(&adb);
    cmd.args(["devices", "-l"]);
    let Ok(res) = run_command_timeout(cmd, 4_000) else {
        return Vec::new();
    };
    if res.exit_code != 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for line in res.stdout.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("List of") || t.starts_with('*') {
            continue;
        }
        let mut parts = t.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        let Some(state) = parts.next() else { continue };
        // Skip TCP/IP endpoints (`ip:port`), mDNS TLS endpoints (`adb-...`), and local loopback alias (`emulator-5554`)
        if serial.contains(':') || serial.starts_with("adb-") || serial.starts_with("emulator-") {
            continue;
        }
        let details = parts.collect::<Vec<_>>().join(" ");
        out.push(DirectUsbAdbDevice {
            serial: serial.to_string(),
            state: state.to_string(),
            details,
        });
    }
    out
}

pub fn check_otg_bridge_health(cfg: &HubConfig, timeout_ms: u64) -> OtgBridgeStatus {
    let ep = resolve_bridge_endpoint(cfg);
    let spec = otg_spec_path().display().to_string();
    match http_json_request(&ep, "GET", "/v1/health", None, timeout_ms) {
        Ok((code, val)) if (200..300).contains(&code) => OtgBridgeStatus {
            bridge_online: true,
            bridge_url: ep.url,
            bridge_source: ep.source,
            service_version: val
                .get("version")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            usb_host_supported: val.get("usb_host_supported").and_then(|v| v.as_bool()),
            active_bridges: val.get("active_bridges").and_then(|v| v.as_u64()),
            error: None,
            apk_spec_path: spec,
        },
        Ok((code, val)) => OtgBridgeStatus {
            bridge_online: false,
            bridge_url: ep.url,
            bridge_source: ep.source,
            service_version: None,
            usb_host_supported: None,
            active_bridges: None,
            error: Some(format!("HTTP {code}: {val}")),
            apk_spec_path: spec,
        },
        Err(e) => OtgBridgeStatus {
            bridge_online: false,
            bridge_url: ep.url,
            bridge_source: ep.source,
            service_version: None,
            usb_host_supported: None,
            active_bridges: None,
            error: Some(e),
            apk_spec_path: spec,
        },
    }
}

pub fn list_otg_devices(cfg: &HubConfig) -> OtgListResult {
    let ep = resolve_bridge_endpoint(cfg);
    let health = check_otg_bridge_health(cfg, 800);
    let direct_usb = list_direct_adb_usb_devices();

    if !health.bridge_online {
        return OtgListResult {
            guidance: Some(format!(
                "APK USB OTG Bridge is not responding at {}. Once you update Antigravity Android with UsbOtgBridgeServer (see {}), USB-C OTG devices will appear automatically here. Meanwhile, Wireless Debugging (LAN/Hotspot) and PC USB Tethering work immediately.",
                health.bridge_url, health.apk_spec_path
            )),
            bridge: health,
            otg_devices: Vec::new(),
            direct_adb_usb_devices: direct_usb,
        };
    }

    let mut otg_devices = Vec::new();
    if let Ok((code, val)) = http_json_request(&ep, "GET", "/v1/usb/devices", None, 3_000) {
        if (200..300).contains(&code) {
            if let Some(arr) = val.get("devices").and_then(|v| v.as_array()) {
                for item in arr {
                    if let Ok(dev) = serde_json::from_value::<OtgUsbDevice>(item.clone()) {
                        otg_devices.push(dev);
                    }
                }
            }
        }
    }

    let guidance = if otg_devices.is_empty() && direct_usb.is_empty() {
        Some("USB OTG Bridge is online, but no USB devices are currently attached. Plug in a USB-C OTG cable to the target phone (with USB Debugging enabled) or USB-Serial adapter.".to_string())
    } else {
        None
    };

    OtgListResult {
        bridge: health,
        otg_devices,
        direct_adb_usb_devices: direct_usb,
        guidance,
    }
}

fn query_adb_state(adb: &std::path::Path, serial: &str) -> Option<String> {
    let mut cmd = prefix_command(adb);
    cmd.args(["devices"]);
    let res = run_command_timeout(cmd, 4_000).ok()?;
    for line in res.stdout.lines() {
        let mut parts = line.trim().split_whitespace();
        if let (Some(s), Some(st)) = (parts.next(), parts.next()) {
            if s == serial {
                return Some(st.to_string());
            }
        }
    }
    None
}

/// Connect (or disconnect) an Android phone over USB OTG via the Antigravity APK UsbManager bridge.
pub fn otg_connect_adb(
    cfg: &HubConfig,
    device_id: Option<i64>,
    auto_request_permission: bool,
    promote_tcpip: bool,
) -> Result<OtgConnectResult, String> {
    let listed = list_otg_devices(cfg);

    // Fallback: if bridge is offline but `adb` already sees a direct USB serial (e.g. rooted / Linux host)
    if !listed.bridge.bridge_online {
        if let Some(d) = listed.direct_adb_usb_devices.first() {
            return Ok(OtgConnectResult {
                ok: d.state == "device",
                mode: "direct_usb_adb".to_string(),
                device_id: None,
                adb_serial: Some(d.serial.clone()),
                adb_state: Some(d.state.clone()),
                bridge_port: None,
                permission_requested: false,
                promoted_tcpip: None,
                message: if d.state == "device" {
                    format!("Direct USB ADB device ready: {}", d.serial)
                } else {
                    format!(
                        "Direct USB ADB device {} is in state '{}'. Unlock the target phone and tap 'Allow USB debugging'.",
                        d.serial, d.state
                    )
                },
            });
        }
        return Err(format!(
            "Antigravity APK USB OTG Bridge is offline at {} (and no direct USB ADB device detected). Implement UsbOtgBridgeServer per {} or use Wireless Debugging via remote_android_connect.",
            listed.bridge.bridge_url, listed.bridge.apk_spec_path
        ));
    }

    let target = if let Some(id) = device_id {
        listed
            .otg_devices
            .iter()
            .find(|d| d.device_id == id)
            .cloned()
            .ok_or_else(|| format!("USB OTG device_id={id} not found"))?
    } else {
        listed
            .otg_devices
            .iter()
            .find(|d| d.protocol.eq_ignore_ascii_case("adb"))
            .cloned()
            .ok_or_else(|| {
                "No USB OTG device with ADB interface (0xFF/0x42/0x01) found. Ensure USB Debugging is enabled on the target Android phone and the OTG cable supports data.".to_string()
            })?
    };

    let ep = resolve_bridge_endpoint(cfg);
    let mut permission_requested = false;

    if !target.has_permission {
        if !auto_request_permission {
            return Err(format!(
                "USB permission not granted for device_id={} ({}). Re-run with auto_request_permission=true.",
                target.device_id,
                target.product_name.as_deref().unwrap_or("unknown")
            ));
        }
        permission_requested = true;
        let (code, val) = http_json_request(
            &ep,
            "POST",
            "/v1/usb/request-permission",
            Some(&json!({ "device_id": target.device_id })),
            25_000,
        )?;
        let granted = val.get("granted").and_then(|v| v.as_bool()).unwrap_or(false);
        if !(200..300).contains(&code) || !granted {
            return Err(format!(
                "USB permission was not granted for device_id={} (HTTP {code}): {val}. Accept the Android USB permission dialog and retry.",
                target.device_id
            ));
        }
    }

    // Open or reuse local TCP <-> USB Bulk ADB tunnel
    let (bridge_port, endpoint_addr) = if target.bridge_active && target.bridge_port.is_some() {
        let p = target.bridge_port.unwrap();
        let addr = target
            .adb_endpoint
            .clone()
            .unwrap_or_else(|| format!("127.0.0.1:{p}"));
        (p, addr)
    } else {
        let (code, val) = http_json_request(
            &ep,
            "POST",
            "/v1/usb/bridge",
            Some(&json!({
                "device_id": target.device_id,
                "protocol": "adb"
            })),
            10_000,
        )?;
        if !(200..300).contains(&code) || !val.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
            return Err(format!("Failed to open USB OTG ADB tunnel (HTTP {code}): {val}"));
        }
        let port = val
            .get("port")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| format!("Bridge response missing 'port': {val}"))? as u16;
        let host = val
            .get("host")
            .and_then(|v| v.as_str())
            .unwrap_or("127.0.0.1");
        let addr = val
            .get("adb_endpoint")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("{host}:{port}"));
        (port, addr)
    };

    let adb = adb_bin_path()
        .ok_or_else(|| "adb not installed. Run `hub_setup` (`agy-hub-setup`) first.".to_string())?;

    // Connect standard adb client to the APK's local TCP<->USB bridge
    let mut ccmd = prefix_command(&adb);
    ccmd.args(["connect", &endpoint_addr]);
    let cres = run_command_timeout(ccmd, 10_000)?;
    std::thread::sleep(Duration::from_millis(250));
    let state = query_adb_state(&adb, &endpoint_addr).unwrap_or_else(|| "unknown".to_string());

    let mut promoted_tcpip = None;
    if promote_tcpip && state == "device" {
        let mut tcmd = prefix_command(&adb);
        tcmd.args(["-s", &endpoint_addr, "tcpip", "5555"]);
        if let Ok(tres) = run_command_timeout(tcmd, 8_000) {
            if tres.exit_code == 0 {
                promoted_tcpip = Some(tres.stdout.trim().to_string());
            }
        }
    }

    let message = match state.as_str() {
        "device" => format!(
            "USB OTG Android device connected and authorized at {endpoint_addr} (device_id={}). Ready for remote_android_diagnose / remote_android_exec.",
            target.device_id
        ),
        "unauthorized" => format!(
            "USB OTG tunnel is active at {endpoint_addr}, waiting for RSA authorization. Unlock the TARGET Android phone and tap 'Allow USB debugging' on its screen."
        ),
        _ => format!(
            "adb connect {endpoint_addr} returned state='{state}' (stdout: '{}', stderr: '{}').",
            cres.stdout.trim(),
            cres.stderr.trim()
        ),
    };

    Ok(OtgConnectResult {
        ok: state == "device",
        mode: "apk_usb_otg_bridge".to_string(),
        device_id: Some(target.device_id),
        adb_serial: Some(endpoint_addr),
        adb_state: Some(state),
        bridge_port: Some(bridge_port),
        permission_requested,
        promoted_tcpip,
        message,
    })
}

pub fn otg_disconnect(
    cfg: &HubConfig,
    device_id: Option<i64>,
    bridge_port: Option<u16>,
) -> Result<Value, String> {
    if let (Some(adb), Some(port)) = (adb_bin_path(), bridge_port) {
        let mut cmd = prefix_command(&adb);
        cmd.args(["disconnect", &format!("127.0.0.1:{port}")]);
        let _ = run_command_timeout(cmd, 4_000);
    }

    let ep = resolve_bridge_endpoint(cfg);
    let mut payload = serde_json::Map::new();
    if let Some(id) = device_id {
        payload.insert("device_id".to_string(), json!(id));
    }
    if let Some(port) = bridge_port {
        payload.insert("port".to_string(), json!(port));
    }
    let (code, val) = http_json_request(
        &ep,
        "POST",
        "/v1/usb/close",
        Some(&Value::Object(payload)),
        5_000,
    )?;
    if !(200..300).contains(&code) {
        return Err(format!("Bridge close failed (HTTP {code}): {val}"));
    }
    Ok(val)
}

/// Communicate with a USB-Serial OTG adapter (UART / router / Raspberry Pi / ESP32 / Linux console)
/// tunneled over localhost TCP by the Antigravity APK USB OTG Bridge.
pub fn otg_serial_exchange(
    cfg: &HubConfig,
    device_id: Option<i64>,
    command: Option<&str>,
    baud_rate: u32,
    read_ms: u64,
    append_newline: bool,
) -> Result<OtgSerialResult, String> {
    let listed = list_otg_devices(cfg);
    if !listed.bridge.bridge_online {
        return Err(format!(
            "Antigravity APK USB OTG Bridge is offline at {}. See {}.",
            listed.bridge.bridge_url, listed.bridge.apk_spec_path
        ));
    }
    let target = if let Some(id) = device_id {
        listed
            .otg_devices
            .iter()
            .find(|d| d.device_id == id)
            .cloned()
            .ok_or_else(|| format!("USB OTG device_id={id} not found"))?
    } else {
        listed
            .otg_devices
            .iter()
            .find(|d| d.protocol.eq_ignore_ascii_case("serial"))
            .cloned()
            .ok_or_else(|| "No USB-Serial OTG device attached".to_string())?
    };

    let ep = resolve_bridge_endpoint(cfg);
    if !target.has_permission {
        let (code, val) = http_json_request(
            &ep,
            "POST",
            "/v1/usb/request-permission",
            Some(&json!({ "device_id": target.device_id })),
            25_000,
        )?;
        if !(200..300).contains(&code) || !val.get("granted").and_then(|v| v.as_bool()).unwrap_or(false) {
            return Err(format!("USB serial permission denied (HTTP {code}): {val}"));
        }
    }

    let port = if target.bridge_active && target.bridge_port.is_some() {
        target.bridge_port.unwrap()
    } else {
        let (code, val) = http_json_request(
            &ep,
            "POST",
            "/v1/usb/bridge",
            Some(&json!({
                "device_id": target.device_id,
                "protocol": "serial",
                "baud_rate": baud_rate
            })),
            8_000,
        )?;
        if !(200..300).contains(&code) {
            return Err(format!("Failed to open USB serial tunnel (HTTP {code}): {val}"));
        }
        val.get("port")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| format!("Bridge response missing 'port': {val}"))? as u16
    };

    let addr: SocketAddr = format!("127.0.0.1:{port}")
        .parse()
        .map_err(|e| format!("Invalid serial bridge port: {e}"))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(2000))
        .map_err(|e| format!("Cannot connect to USB serial tunnel 127.0.0.1:{port}: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(120)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(2000)));

    let mut sent_bytes = 0usize;
    if let Some(cmd_str) = command {
        let mut data = cmd_str.as_bytes().to_vec();
        if append_newline && !data.ends_with(b"\n") {
            data.extend_from_slice(b"\r\n");
        }
        stream
            .write_all(&data)
            .map_err(|e| format!("Serial write error: {e}"))?;
        let _ = stream.flush();
        sent_bytes = data.len();
    }

    let deadline = Instant::now() + Duration::from_millis(read_ms.clamp(150, 15_000));
    let mut received = Vec::new();
    let mut buf = [0u8; 2048];
    while Instant::now() < deadline && received.len() < 128 * 1024 {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => received.extend_from_slice(&buf[..n]),
            Err(ref e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(_) => break,
        }
    }

    Ok(OtgSerialResult {
        ok: true,
        device_id: target.device_id,
        bridge_port: port,
        baud_rate,
        sent_bytes,
        received_bytes: received.len(),
        output: String::from_utf8_lossy(&received).into_owned(),
    })
}
