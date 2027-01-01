use crate::config::{
    adb_bin_path, captures_dir, now_unix, prefix_command, run_command_timeout, HubConfig,
};
use crate::net_discover::{list_local_interfaces, scan_mdns_services};
use crate::otg_bridge::{list_otg_devices, otg_connect_adb, otg_disconnect};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize)]
pub struct AdbDeviceEntry {
    pub serial: String,
    pub state: String,
    /// "local_self" | "otg_bridge" | "usb_direct" | "wifi_remote"
    pub transport: String,
    pub model: Option<String>,
    pub device: Option<String>,
    pub details: String,
}

fn is_local_self_serial(serial: &str, otg_ports: &BTreeSet<u16>) -> bool {
    if serial == "127.0.0.1:5555" || serial == "localhost:5555" || serial == "emulator-5554" {
        return true;
    }
    if let Some((host, port_s)) = serial.rsplit_once(':') {
        if (host == "127.0.0.1" || host == "localhost") && !port_s.is_empty() {
            if let Ok(port) = port_s.parse::<u16>() {
                if otg_ports.contains(&port) || (45160..=45199).contains(&port) {
                    return false;
                }
                return port == 5555;
            }
        }
    }
    false
}

fn classify_adb_transport(serial: &str, otg_ports: &BTreeSet<u16>) -> &'static str {
    if is_local_self_serial(serial, otg_ports) {
        return "local_self";
    }
    if let Some((host, port_s)) = serial.rsplit_once(':') {
        if let Ok(port) = port_s.parse::<u16>() {
            if (host == "127.0.0.1" || host == "localhost")
                && (otg_ports.contains(&port) || (45160..=45199).contains(&port))
            {
                return "otg_bridge";
            }
        }
        return "wifi_remote";
    }
    if serial.starts_with("adb-") {
        return "wifi_remote";
    }
    "usb_direct"
}

fn extract_kv(details: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    for tok in details.split_whitespace() {
        if let Some(val) = tok.strip_prefix(&prefix) {
            return Some(val.to_string());
        }
    }
    None
}

pub fn list_adb_devices(cfg: &HubConfig) -> Vec<AdbDeviceEntry> {
    let Some(adb) = adb_bin_path() else {
        return Vec::new();
    };
    let otg = list_otg_devices(cfg);
    let otg_ports: BTreeSet<u16> = otg
        .otg_devices
        .iter()
        .filter_map(|d| d.bridge_port)
        .collect();

    let mut cmd = prefix_command(&adb);
    cmd.args(["devices", "-l"]);
    let Ok(res) = run_command_timeout(cmd, 5_000) else {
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
        let details = parts.collect::<Vec<_>>().join(" ");
        let transport = classify_adb_transport(serial, &otg_ports).to_string();
        out.push(AdbDeviceEntry {
            serial: serial.to_string(),
            state: state.to_string(),
            transport,
            model: extract_kv(&details, "model"),
            device: extract_kv(&details, "device"),
            details,
        });
    }
    out
}

/// Resolve a remote Android ADB serial, protecting `127.0.0.1:5555` unless `allow_local` is true.
pub fn resolve_remote_serial(
    cfg: &HubConfig,
    serial_opt: Option<&str>,
    allow_local: bool,
) -> Result<String, String> {
    let devices = list_adb_devices(cfg);
    if let Some(raw) = serial_opt.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        // Check if it's a saved profile name
        let resolved = cfg
            .find_profile(raw)
            .and_then(|p| {
                p.serial.clone().or_else(|| {
                    p.host
                        .as_ref()
                        .map(|h| format!("{h}:{}", p.port.unwrap_or(5555)))
                })
            })
            .unwrap_or_else(|| raw.to_string());

        let otg_ports: BTreeSet<u16> = devices
            .iter()
            .filter(|d| d.transport == "otg_bridge")
            .filter_map(|d| d.serial.rsplit_once(':').and_then(|(_, p)| p.parse().ok()))
            .collect();
        if !allow_local && is_local_self_serial(&resolved, &otg_ports) {
            return Err(format!(
                "Refusing to target local self-bridge '{resolved}' in remote Android tool (pass allow_local=true if you genuinely want to inspect this host phone)."
            ));
        }
        return Ok(resolved);
    }

    // Auto-pick the first authorized non-local Android device (preferring USB OTG / direct USB, then Wi-Fi remote)
    for pref in ["otg_bridge", "usb_direct", "wifi_remote"] {
        if let Some(d) = devices
            .iter()
            .find(|d| d.transport == pref && d.state == "device")
        {
            return Ok(d.serial.clone());
        }
    }
    if let Some(d) = devices.iter().find(|d| d.transport != "local_self") {
        return Err(format!(
            "Remote Android device '{}' is in state '{}'. Unlock target phone and authorize USB/Wireless debugging.",
            d.serial, d.state
        ));
    }
    Err("No remote Android device connected. Connect one via `otg_usb_connect` (USB-C OTG cable) or `remote_android_connect` (Wireless Debugging over Wi-Fi/Hotspot).".to_string())
}

pub fn remote_android_connect(
    cfg: &HubConfig,
    mode: &str,
    endpoint: Option<&str>,
    pairing_code: Option<&str>,
    connect_endpoint: Option<&str>,
    device_id: Option<i64>,
    promote_tcpip: bool,
    allow_local: bool,
) -> Result<Value, String> {
    let adb = adb_bin_path()
        .ok_or_else(|| "adb not installed. Run `hub_setup` (`agy-hub-setup`) first.".to_string())?;

    match mode.to_ascii_lowercase().as_str() {
        "otg" | "usb_otg" | "usb" => {
            let res = otg_connect_adb(cfg, device_id, true, promote_tcpip)?;
            serde_json::to_value(res).map_err(|e| e.to_string())
        }
        "wireless_pair" | "pair" => {
            let code = pairing_code
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "Missing 'pairing_code' (6-digit Wireless Debugging code)".to_string())?;

            let local_ips: BTreeSet<String> = list_local_interfaces()
                .into_iter()
                .map(|i| i.ipv4)
                .collect();

            let pair_target = if let Some(ep) = endpoint.map(|s| s.trim()).filter(|s| !s.is_empty())
            {
                ep.to_string()
            } else {
                let (_, _, pairing_eps) = scan_mdns_services(&local_ips, Some(&adb), 1_500);
                pairing_eps
                    .into_iter()
                    .find(|e| !e.is_self)
                    .map(|e| format!("{}:{}", e.ip, e.port))
                    .ok_or_else(|| "No remote Android Wireless Debugging pairing service found via mDNS. Provide 'endpoint' as '<ip>:<pairing_port>'.".to_string())?
            };

            let mut pcmd = prefix_command(&adb);
            pcmd.args(["pair", &pair_target, code]);
            let pres = run_command_timeout(pcmd, 15_000)?;
            let pair_ok = pres.exit_code == 0
                && !pres.stdout.to_ascii_lowercase().contains("failed");

            // Now resolve connect endpoint on the same remote IP
            let target_ip = pair_target.rsplit_once(':').map(|(ip, _)| ip.to_string());
            let conn_target = if let Some(ce) = connect_endpoint
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                if ce.contains(':') {
                    Some(ce.to_string())
                } else {
                    target_ip.as_ref().map(|ip| format!("{ip}:{ce}"))
                }
            } else {
                let (_, conn_eps, _) = scan_mdns_services(&local_ips, Some(&adb), 1_500);
                conn_eps
                    .into_iter()
                    .find(|e| {
                        !e.is_self
                            && target_ip
                                .as_deref()
                                .map(|tip| tip == e.ip)
                                .unwrap_or(true)
                    })
                    .map(|e| format!("{}:{}", e.ip, e.port))
            };

            let mut conn_out = None;
            let mut connected_serial = None;
            if pair_ok {
                if let Some(ct) = conn_target {
                    let mut ccmd = prefix_command(&adb);
                    ccmd.args(["connect", &ct]);
                    let cres = run_command_timeout(ccmd, 10_000)?;
                    conn_out = Some(format!(
                        "{} {}",
                        cres.stdout.trim(),
                        cres.stderr.trim()
                    ));
                    if cres.exit_code == 0
                        && cres.stdout.to_ascii_lowercase().contains("connected to")
                    {
                        connected_serial = Some(ct);
                    }
                }
            }

            Ok(json!({
                "ok": pair_ok && connected_serial.is_some(),
                "mode": "wireless_pair",
                "pair_endpoint": pair_target,
                "pair_exit_code": pres.exit_code,
                "pair_output": format!("{} {}", pres.stdout.trim(), pres.stderr.trim()).trim().to_string(),
                "connected_serial": connected_serial,
                "connect_output": conn_out
            }))
        }
        "wireless_connect" | "connect" => {
            let local_ips: BTreeSet<String> = list_local_interfaces()
                .into_iter()
                .map(|i| i.ipv4)
                .collect();
            let target = if let Some(ep) = endpoint.map(|s| s.trim()).filter(|s| !s.is_empty()) {
                if ep.contains(':') {
                    ep.to_string()
                } else {
                    format!("{ep}:5555")
                }
            } else {
                let (_, conn_eps, _) = scan_mdns_services(&local_ips, Some(&adb), 1_400);
                conn_eps
                    .into_iter()
                    .find(|e| !e.is_self)
                    .map(|e| format!("{}:{}", e.ip, e.port))
                    .ok_or_else(|| "No remote Android Wireless Debugging connect service found via mDNS. Provide 'endpoint' as '<ip>:<port>'.".to_string())?
            };

            let mut ccmd = prefix_command(&adb);
            ccmd.args(["connect", &target]);
            let cres = run_command_timeout(ccmd, 10_000)?;
            let devices = list_adb_devices(cfg);
            let dev = devices.into_iter().find(|d| d.serial == target);

            Ok(json!({
                "ok": dev.as_ref().map(|d| d.state == "device").unwrap_or(false),
                "mode": "wireless_connect",
                "endpoint": target,
                "connect_output": format!("{} {}", cres.stdout.trim(), cres.stderr.trim()).trim().to_string(),
                "device": dev
            }))
        }
        "disconnect" => {
            let target = endpoint
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "Provide 'endpoint' (serial) to disconnect".to_string())?;
            if !allow_local && (target == "127.0.0.1:5555" || target == "localhost:5555") {
                return Err("Refusing to disconnect local agy-adb-bridge loopback 127.0.0.1:5555 unless allow_local=true.".to_string());
            }
            let mut dcmd = prefix_command(&adb);
            dcmd.args(["disconnect", target]);
            let dres = run_command_timeout(dcmd, 5_000)?;

            // If this looks like a local OTG bridge port, also notify the APK bridge to release USB
            let mut bridge_closed = None;
            if let Some((h, p)) = target.rsplit_once(':') {
                if h == "127.0.0.1" || h == "localhost" {
                    if let Ok(port) = p.parse::<u16>() {
                        if (45160..=45199).contains(&port) || device_id.is_some() {
                            bridge_closed = otg_disconnect(cfg, device_id, Some(port)).ok();
                        }
                    }
                }
            }

            Ok(json!({
                "ok": dres.exit_code == 0,
                "mode": "disconnect",
                "endpoint": target,
                "output": format!("{} {}", dres.stdout.trim(), dres.stderr.trim()).trim().to_string(),
                "otg_bridge_closed": bridge_closed
            }))
        }
        other => Err(format!(
            "Invalid mode '{other}'. Use 'wireless_pair', 'wireless_connect', 'otg', or 'disconnect'."
        )),
    }
}

fn parse_sections(raw: &str) -> serde_json::Map<String, Value> {
    let mut map = serde_json::Map::new();
    let mut cur: Option<String> = None;
    let mut buf = String::new();
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("===AGY_ASEC:") {
            if let Some(k) = cur.take() {
                map.insert(k, Value::String(buf.trim().to_string()));
                buf.clear();
            }
            cur = Some(rest.trim_end_matches("===").trim().to_string());
        } else {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    if let Some(k) = cur {
        map.insert(k, Value::String(buf.trim().to_string()));
    }
    map
}

fn parse_battery_warnings(battery_text: &str, warnings: &mut Vec<String>) -> Value {
    let mut level: Option<i64> = None;
    let mut temp_tenths: Option<i64> = None;
    let mut health: Option<String> = None;
    let mut status: Option<String> = None;
    let mut voltage: Option<i64> = None;

    for line in battery_text.lines() {
        let t = line.trim();
        if let Some((k, v)) = t.split_once(':') {
            let v = v.trim();
            match k.trim() {
                "level" => level = v.parse().ok(),
                "temperature" => temp_tenths = v.parse().ok(),
                "health" => health = Some(v.to_string()),
                "status" => status = Some(v.to_string()),
                "voltage" => voltage = v.parse().ok(),
                _ => {}
            }
        }
    }
    let temp_c = temp_tenths.map(|t| (t as f64) / 10.0);
    if let Some(l) = level {
        if l <= 15 {
            warnings.push(format!("Low battery on target Android device ({l}%)"));
        }
    }
    if let Some(tc) = temp_c {
        if tc >= 42.0 {
            warnings.push(format!("High battery temperature ({tc:.1} C)"));
        }
    }
    json!({
        "level_pct": level,
        "temperature_c": temp_c,
        "voltage_mv": voltage,
        "health_code": health,
        "status_code": status
    })
}

/// Comprehensive read-only diagnostic snapshot of an external Android phone (USB OTG or Wireless).
pub fn remote_android_diagnose(
    cfg: &HubConfig,
    serial_opt: Option<&str>,
    allow_local: bool,
    include_packages: bool,
) -> Result<Value, String> {
    let adb = adb_bin_path()
        .ok_or_else(|| "adb not installed. Run `hub_setup` first.".to_string())?;
    let serial = resolve_remote_serial(cfg, serial_opt, allow_local)?;

    let pkg_part = if include_packages {
        r#"echo "===AGY_ASEC:third_party_packages==="
pm list packages -3 2>/dev/null | head -n 80"#
    } else {
        r#"echo "===AGY_ASEC:third_party_packages_count==="
pm list packages -3 2>/dev/null | wc -l"#
    };

    let diag_sh = format!(
        r#"
echo "===AGY_ASEC:device==="
echo "manufacturer=$(getprop ro.product.manufacturer)"
echo "model=$(getprop ro.product.model)"
echo "device=$(getprop ro.product.device)"
echo "android=$(getprop ro.build.version.release)"
echo "sdk=$(getprop ro.build.version.sdk)"
echo "abi=$(getprop ro.product.cpu.abi)"
echo "fingerprint=$(getprop ro.build.fingerprint)"
echo "selinux=$(getenforce 2>/dev/null || echo unknown)"
echo "uptime=$(uptime)"
echo "===AGY_ASEC:battery==="
dumpsys battery 2>/dev/null | head -n 30
echo "===AGY_ASEC:storage==="
df -h /data /storage/emulated 2>/dev/null || df -h 2>/dev/null | head -n 15
echo "===AGY_ASEC:memory==="
head -n 8 /proc/meminfo 2>/dev/null
echo "===AGY_ASEC:top_processes==="
(top -b -n 1 -m 10 2>/dev/null || ps -A -o PID,USER,RSS,NAME 2>/dev/null) | head -n 20
echo "===AGY_ASEC:network==="
ip -4 -brief addr 2>/dev/null || ip -4 addr show wlan0 2>/dev/null | head -n 10
echo "===AGY_ASEC:thermal==="
for z in /sys/class/thermal/thermal_zone*; do [ -r "$z/temp" ] && echo "$(cat "$z/type" 2>/dev/null): $(cat "$z/temp" 2>/dev/null)"; done 2>/dev/null | head -n 8
echo "===AGY_ASEC:recent_crashes==="
logcat -d -b crash -t 35 2>/dev/null | tail -n 35
{pkg_part}
"#
    );

    let mut cmd = prefix_command(&adb);
    cmd.args(["-s", &serial, "shell", &diag_sh]);
    let res = run_command_timeout(cmd, cfg.default_adb_timeout_ms.max(20_000))?;
    if res.timed_out {
        return Err(format!("Remote Android diagnostic timed out on {serial}"));
    }

    let sections = parse_sections(&res.stdout);
    let mut warnings: Vec<String> = Vec::new();
    let battery_summary = sections
        .get("battery")
        .and_then(|v| v.as_str())
        .map(|s| parse_battery_warnings(s, &mut warnings))
        .unwrap_or_else(|| json!({}));

    if let Some(st) = sections.get("storage").and_then(|v| v.as_str()) {
        for line in st.lines() {
            for tok in line.split_whitespace() {
                if let Some(pct_s) = tok.strip_suffix('%') {
                    if let Ok(pct) = pct_s.parse::<u32>() {
                        if pct >= 90 && (line.contains("/data") || line.contains("/storage")) {
                            warnings.push(format!("Storage critically full ({pct}%): {line}"));
                        }
                    }
                }
            }
        }
    }
    if let Some(cr) = sections.get("recent_crashes").and_then(|v| v.as_str()) {
        if cr.contains("FATAL EXCEPTION") || cr.contains("SIGSEGV") || cr.contains("SIGABRT") {
            warnings.push("Recent native or Java crashes detected in crash logcat buffer".to_string());
        }
    }

    Ok(json!({
        "ok": res.exit_code == 0,
        "serial": serial,
        "duration_ms": res.duration_ms,
        "warnings": warnings,
        "battery_summary": battery_summary,
        "sections": sections,
        "stderr": res.stderr.trim()
    }))
}

fn sanitize_filename(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// Run targeted diagnostic or repair operations on a connected external Android phone.
pub fn remote_android_exec(
    cfg: &HubConfig,
    serial_opt: Option<&str>,
    action: &str,
    command: Option<&str>,
    remote_path: Option<&str>,
    local_path: Option<&str>,
    lines: u32,
    tag: Option<&str>,
    reboot_mode: Option<&str>,
    allow_local: bool,
    timeout_ms: u64,
) -> Result<Value, String> {
    let adb = adb_bin_path()
        .ok_or_else(|| "adb not installed. Run `hub_setup` first.".to_string())?;
    let serial = resolve_remote_serial(cfg, serial_opt, allow_local)?;

    match action.to_ascii_lowercase().as_str() {
        "shell" => {
            let sh = command
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "Missing 'command' for action='shell'".to_string())?;
            let mut cmd = prefix_command(&adb);
            cmd.args(["-s", &serial, "shell", sh]);
            let res = run_command_timeout(cmd, timeout_ms)?;
            Ok(json!({
                "ok": res.exit_code == 0 && !res.timed_out,
                "serial": serial,
                "action": "shell",
                "exit_code": res.exit_code,
                "timed_out": res.timed_out,
                "duration_ms": res.duration_ms,
                "stdout": res.stdout,
                "stderr": res.stderr
            }))
        }
        "logcat" => {
            let mut cmd = prefix_command(&adb);
            cmd.args(["-s", &serial, "logcat", "-d", "-t", &lines.clamp(10, 500).to_string()]);
            if let Some(t) = tag.map(|s| s.trim()).filter(|s| !s.is_empty()) {
                cmd.args(["-s", t]);
            }
            let res = run_command_timeout(cmd, timeout_ms)?;
            Ok(json!({
                "ok": res.exit_code == 0 && !res.timed_out,
                "serial": serial,
                "action": "logcat",
                "stdout": res.stdout,
                "stderr": res.stderr
            }))
        }
        "screenshot" => {
            let dir = captures_dir();
            fs::create_dir_all(&dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
            let out_file = if let Some(lp) = local_path.filter(|s| !s.trim().is_empty()) {
                std::path::PathBuf::from(lp)
            } else {
                dir.join(format!(
                    "android_{}_{}.png",
                    sanitize_filename(&serial),
                    now_unix()
                ))
            };
            let mut cmd = prefix_command(&adb);
            cmd.args(["-s", &serial, "exec-out", "screencap", "-p"])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            let mut child = cmd.spawn().map_err(|e| format!("spawn adb screencap: {e}"))?;
            let mut out_pipe = child.stdout.take();
            let read_handle = std::thread::spawn(move || {
                let mut buf = Vec::new();
                if let Some(ref mut p) = out_pipe {
                    let _ = p.read_to_end(&mut buf);
                }
                buf
            });
            let started = Instant::now();
            let limit = Duration::from_millis(timeout_ms.clamp(3_000, 30_000));
            let status = loop {
                match child.try_wait() {
                    Ok(Some(st)) => break st.code().unwrap_or(-1),
                    Ok(None) if started.elapsed() >= limit => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err("Remote screenshot timed out".to_string());
                    }
                    Ok(None) => std::thread::sleep(Duration::from_millis(25)),
                    Err(e) => return Err(format!("screencap wait error: {e}")),
                }
            };
            let png = read_handle.join().unwrap_or_default();
            if status != 0 || png.len() < 8 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
                return Err(format!(
                    "Screenshot failed or invalid PNG on {serial} (exit={status}, bytes={})",
                    png.len()
                ));
            }
            fs::write(&out_file, &png).map_err(|e| format!("write png: {e}"))?;
            Ok(json!({
                "ok": true,
                "serial": serial,
                "action": "screenshot",
                "path": out_file.display().to_string(),
                "bytes": png.len()
            }))
        }
        "pull" => {
            let rp = remote_path
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "Missing 'remote_path' for action='pull'".to_string())?;
            let lp = local_path
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "Missing 'local_path' for action='pull'".to_string())?;
            let mut cmd = prefix_command(&adb);
            cmd.args(["-s", &serial, "pull", rp, lp]);
            let res = run_command_timeout(cmd, timeout_ms)?;
            Ok(json!({
                "ok": res.exit_code == 0 && !res.timed_out,
                "serial": serial,
                "action": "pull",
                "stdout": res.stdout.trim(),
                "stderr": res.stderr.trim()
            }))
        }
        "push" => {
            let lp = local_path
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "Missing 'local_path' for action='push'".to_string())?;
            let rp = remote_path
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "Missing 'remote_path' for action='push'".to_string())?;
            let mut cmd = prefix_command(&adb);
            cmd.args(["-s", &serial, "push", lp, rp]);
            let res = run_command_timeout(cmd, timeout_ms)?;
            Ok(json!({
                "ok": res.exit_code == 0 && !res.timed_out,
                "serial": serial,
                "action": "push",
                "stdout": res.stdout.trim(),
                "stderr": res.stderr.trim()
            }))
        }
        "install_apk" => {
            let lp = local_path
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "Missing 'local_path' (APK file) for action='install_apk'".to_string())?;
            let mut cmd = prefix_command(&adb);
            cmd.args(["-s", &serial, "install", "-r", lp]);
            let res = run_command_timeout(cmd, timeout_ms.max(60_000))?;
            Ok(json!({
                "ok": res.exit_code == 0 && !res.timed_out,
                "serial": serial,
                "action": "install_apk",
                "stdout": res.stdout.trim(),
                "stderr": res.stderr.trim()
            }))
        }
        "packages" => {
            let mut cmd = prefix_command(&adb);
            cmd.args(["-s", &serial, "shell", "pm", "list", "packages", "-3"]);
            let res = run_command_timeout(cmd, timeout_ms)?;
            let pkgs: Vec<String> = res
                .stdout
                .lines()
                .filter_map(|l| l.trim().strip_prefix("package:").map(|s| s.to_string()))
                .collect();
            Ok(json!({
                "ok": res.exit_code == 0,
                "serial": serial,
                "action": "packages",
                "count": pkgs.len(),
                "packages": pkgs
            }))
        }
        "reboot" => {
            let mut cmd = prefix_command(&adb);
            cmd.args(["-s", &serial, "reboot"]);
            if let Some(m) = reboot_mode.map(|s| s.trim()).filter(|s| !s.is_empty() && *s != "normal") {
                cmd.arg(m);
            }
            let res = run_command_timeout(cmd, 10_000)?;
            Ok(json!({
                "ok": res.exit_code == 0,
                "serial": serial,
                "action": "reboot",
                "mode": reboot_mode.unwrap_or("normal"),
                "stdout": res.stdout.trim(),
                "stderr": res.stderr.trim()
            }))
        }
        other => Err(format!(
            "Unknown action '{other}'. Use: shell, logcat, screenshot, pull, push, install_apk, packages, reboot."
        )),
    }
}
