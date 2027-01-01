use crate::config::{
    ensure_pkg_installed, hub_ssh_key_path, hub_ssh_pub_path, mux_dir, prefix_command,
    run_command_timeout, scp_bin_path, ssh_bin_path, ssh_dir, ssh_keygen_bin_path, CmdResult,
    HubConfig,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ResolvedSshTarget {
    pub label: String,
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub os_hint: String,
    pub identity_file: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
pub struct BootstrapResult {
    pub target_os: String,
    pub ssh_public_key: Option<String>,
    pub key_path: String,
    pub one_liner: String,
    pub instructions: Vec<String>,
    pub usb_tethering_tip: String,
}

#[derive(Debug, Serialize)]
pub struct PcExecResult {
    pub target: String,
    pub host: String,
    pub port: u16,
    pub detected_os: String,
    pub shell_used: String,
    pub exit_code: i32,
    pub timed_out: bool,
    pub duration_ms: u64,
    pub stdout: String,
    pub stderr: String,
}

/// Pure-Rust Base64 encoder (used for Windows PowerShell `-EncodedCommand` UTF-16LE).
fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((bytes.len() + 2) / 3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub fn encode_powershell_command(script: &str) -> String {
    let mut utf16 = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        utf16.extend_from_slice(&unit.to_le_bytes());
    }
    format!(
        "powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -EncodedCommand {}",
        base64_encode(&utf16)
    )
}

/// Ensure OpenSSH is installed and dedicated Ed25519 keypair exists (`~/.ssh/agy_device_hub_ed25519`).
pub fn ensure_ssh_ready() -> Result<(String, Option<String>), String> {
    let pkg_msg = ensure_pkg_installed("openssh", "ssh")?;
    let sdir = ssh_dir();
    fs::create_dir_all(&sdir).map_err(|e| format!("mkdir {}: {e}", sdir.display()))?;
    let _ = fs::set_permissions(&sdir, fs::Permissions::from_mode(0o700));

    let key = hub_ssh_key_path();
    let pub_key = hub_ssh_pub_path();

    if !key.is_file() || !pub_key.is_file() {
        let keygen = ssh_keygen_bin_path()
            .ok_or_else(|| "ssh-keygen not found after installing openssh".to_string())?;
        let mut cmd = prefix_command(&keygen);
        cmd.args([
            "-t",
            "ed25519",
            "-N",
            "",
            "-C",
            "agy-device-hub@android",
            "-f",
            &key.to_string_lossy(),
        ]);
        let res = run_command_timeout(cmd, 15_000)?;
        if res.exit_code != 0 {
            return Err(format!(
                "ssh-keygen failed (code {}): {}",
                res.exit_code,
                res.stderr.trim()
            ));
        }
        let _ = fs::set_permissions(&key, fs::Permissions::from_mode(0o600));
        let _ = fs::set_permissions(&pub_key, fs::Permissions::from_mode(0o644));
    }

    let pub_str = fs::read_to_string(&pub_key)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    Ok((pkg_msg, pub_str))
}

pub fn read_hub_public_key() -> Option<String> {
    let pub_key = hub_ssh_pub_path();
    if let Ok(s) = fs::read_to_string(&pub_key) {
        let trimmed = s.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    None
}

/// Generate a copy-paste 1-line setup command for Windows, macOS, Ubuntu/Linux, or Android.
pub fn generate_bootstrap(target_os: &str) -> BootstrapResult {
    let pub_key = read_hub_public_key().or_else(|| ensure_ssh_ready().ok().and_then(|(_, k)| k));
    let key_placeholder = pub_key
        .as_deref()
        .unwrap_or("<RUN_agy-hub-setup_FIRST_TO_GENERATE_KEY>");
    let lower = target_os.trim().to_ascii_lowercase();
    let key_path = hub_ssh_pub_path().display().to_string();
    let usb_tip = "Sin Wi-Fi? Conecta tu Android a la PC por cable USB, activa 'Anclaje de red por USB' en Ajustes de Android y ejecuta `hub_discover`: detectara la IP privada de la PC automaticamente.".to_string();

    match lower.as_str() {
        "windows" | "win" | "win11" | "win10" => {
            let one_liner = format!(
                "Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0; Start-Service sshd; Set-Service -Name sshd -StartupType Automatic; if (!(Get-NetFirewallRule -Name 'OpenSSH-Server-In-TCP' -ErrorAction SilentlyContinue)) {{ New-NetFirewallRule -Name 'OpenSSH-Server-In-TCP' -DisplayName 'OpenSSH Server (sshd)' -Enabled True -Direction Inbound -Protocol TCP -Action Allow -LocalPort 22 | Out-Null }}; $k='{key}'; New-Item -ItemType Directory -Force \"$env:USERPROFILE\\.ssh\" | Out-Null; Add-Content -Path \"$env:USERPROFILE\\.ssh\\authorized_keys\" -Value $k; $ak=\"$env:ProgramData\\ssh\\administrators_authorized_keys\"; Add-Content -Path $ak -Value $k; icacls $ak /inheritance:r /grant \"Administrators:F\" /grant \"SYSTEM:F\" | Out-Null; Write-Host \"USER: $env:USERNAME\"; Get-NetIPAddress -AddressFamily IPv4 | Where-Object {{ $_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*' }} | Select-Object InterfaceAlias,IPAddress",
                key = key_placeholder
            );
            BootstrapResult {
                target_os: "windows".to_string(),
                ssh_public_key: pub_key,
                key_path,
                one_liner,
                instructions: vec![
                    "1) Abre PowerShell como Administrador en el PC Windows.".to_string(),
                    "2) Pega y ejecuta el comando de una linea de arriba.".to_string(),
                    "3) Toma nota de `USER:` y la IP (LAN o USB Tethering) que imprime al final.".to_string(),
                    "4) En Antigravity, guarda el perfil con `hub_profile_manage` o diagnostica directo con `pc_diagnose`.".to_string(),
                ],
                usb_tethering_tip: usb_tip,
            }
        }
        "macos" | "mac" | "darwin" | "osx" => {
            let one_liner = format!(
                "sudo systemsetup -setremotelogin on 2>/dev/null || true; mkdir -p ~/.ssh && chmod 700 ~/.ssh && grep -qxF '{key}' ~/.ssh/authorized_keys 2>/dev/null || echo '{key}' >> ~/.ssh/authorized_keys; chmod 600 ~/.ssh/authorized_keys; echo \"USER: $(whoami)\"; ifconfig | awk '/inet / && $2 !~ /^127\\./ {{print $2}}'",
                key = key_placeholder
            );
            BootstrapResult {
                target_os: "macos".to_string(),
                ssh_public_key: pub_key,
                key_path,
                one_liner,
                instructions: vec![
                    "1) Abre Terminal en macOS (o activa Ajustes del Sistema -> General -> Compartir -> Sesion remota).".to_string(),
                    "2) Pega y ejecuta el comando de arriba.".to_string(),
                    "3) Usa el usuario e IP mostrados en `pc_diagnose` o `hub_profile_manage`.".to_string(),
                ],
                usb_tethering_tip: usb_tip,
            }
        }
        "ubuntu" | "linux" | "debian" | "arch" | "fedora" => {
            let one_liner = format!(
                "(command -v sshd >/dev/null || (sudo apt-get update -qq && sudo apt-get install -y openssh-server)); sudo systemctl enable --now ssh 2>/dev/null || sudo systemctl enable --now sshd 2>/dev/null || true; sudo ufw allow 22/tcp 2>/dev/null || true; mkdir -p ~/.ssh && chmod 700 ~/.ssh && grep -qxF '{key}' ~/.ssh/authorized_keys 2>/dev/null || echo '{key}' >> ~/.ssh/authorized_keys; chmod 600 ~/.ssh/authorized_keys; echo \"USER: $(whoami)\"; hostname -I",
                key = key_placeholder
            );
            BootstrapResult {
                target_os: "linux".to_string(),
                ssh_public_key: pub_key,
                key_path,
                one_liner,
                instructions: vec![
                    "1) Abre una terminal en el PC Ubuntu / Linux.".to_string(),
                    "2) Pega y ejecuta el comando de arriba.".to_string(),
                    "3) En Antigravity ejecuta `hub_discover` o `pc_diagnose` con el usuario e IP mostrados.".to_string(),
                ],
                usb_tethering_tip: usb_tip,
            }
        }
        _ => BootstrapResult {
            target_os: "android".to_string(),
            ssh_public_key: pub_key,
            key_path,
            one_liner: "agy-hub otg connect   # o: agy-hub android pair <ip:puerto> <codigo-6-digitos>".to_string(),
            instructions: vec![
                "Opcion A (Cable USB OTG directo): Conecta ambos Android con cable USB-C OTG (con Depuracion USB activada en el telefono destino) y ejecuta `otg_usb_connect`.".to_string(),
                "Opcion B (Sin cable por Wi-Fi o Hotspot): Activa Depuracion Inalambrica en el telefono destino (conectado a la misma LAN o al Hotspot de este telefono) y usa `remote_android_connect` con el codigo de 6 digitos.".to_string(),
            ],
            usb_tethering_tip: usb_tip,
        },
    }
}

/// Resolve a target profile name/id OR raw `user@host[:port]` string.
pub fn resolve_ssh_target(
    cfg: &HubConfig,
    target_str: &str,
    user_override: Option<&str>,
    port_override: Option<u16>,
    os_override: Option<&str>,
    identity_override: Option<&str>,
) -> Result<ResolvedSshTarget, String> {
    let raw = target_str.trim();
    if raw.is_empty() {
        return Err("Missing 'target' (profile name/id or user@host)".to_string());
    }

    if let Some(p) = cfg.find_profile(raw) {
        let host = p
            .host
            .clone()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| format!("Profile '{}' has no host configured", p.name))?;
        let user = user_override
            .map(|s| s.to_string())
            .or_else(|| p.user.clone());
        let port = port_override.or(p.port).unwrap_or(22);
        let os_hint = os_override
            .filter(|s| !s.is_empty() && *s != "auto")
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_else(|| p.os.to_ascii_lowercase());
        let identity_file = identity_override
            .map(PathBuf::from)
            .or_else(|| p.identity_file.as_ref().map(PathBuf::from))
            .or_else(|| {
                let def = hub_ssh_key_path();
                if def.is_file() { Some(def) } else { None }
            });
        return Ok(ResolvedSshTarget {
            label: p.name.clone(),
            host,
            port,
            user,
            os_hint,
            identity_file,
        });
    }

    // Parse raw `[user@]host[:port]`
    let (parsed_user, host_port) = match raw.split_once('@') {
        Some((u, hp)) => (Some(u.to_string()), hp),
        None => (None, raw),
    };
    let (host, parsed_port) = if let Some((h, p)) = host_port.rsplit_once(':') {
        if let Ok(pn) = p.parse::<u16>() {
            (h.to_string(), Some(pn))
        } else {
            (host_port.to_string(), None)
        }
    } else {
        (host_port.to_string(), None)
    };

    let identity_file = identity_override.map(PathBuf::from).or_else(|| {
        let def = hub_ssh_key_path();
        if def.is_file() { Some(def) } else { None }
    });

    Ok(ResolvedSshTarget {
        label: raw.to_string(),
        host,
        port: port_override.or(parsed_port).unwrap_or(22),
        user: user_override.map(|s| s.to_string()).or(parsed_user),
        os_hint: os_override
            .filter(|s| !s.is_empty() && *s != "auto")
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_else(|| "unknown".to_string()),
        identity_file,
    })
}

fn build_ssh_base_args(target: &ResolvedSshTarget) -> Vec<String> {
    let _ = fs::create_dir_all(mux_dir());
    let _ = fs::set_permissions(mux_dir(), fs::Permissions::from_mode(0o700));
    let ctrl_path = mux_dir().join("%C").display().to_string();

    let mut args = vec![
        "-o".to_string(),
        "BatchMode=yes".to_string(),
        "-o".to_string(),
        "StrictHostKeyChecking=accept-new".to_string(),
        "-o".to_string(),
        "ConnectTimeout=8".to_string(),
        "-o".to_string(),
        "ServerAliveInterval=10".to_string(),
        "-o".to_string(),
        "ServerAliveCountMax=2".to_string(),
        "-o".to_string(),
        "ControlMaster=auto".to_string(),
        "-o".to_string(),
        "ControlPersist=90s".to_string(),
        "-o".to_string(),
        format!("ControlPath={ctrl_path}"),
        "-p".to_string(),
        target.port.to_string(),
    ];

    if let Some(ref key) = target.identity_file {
        if key.is_file() {
            args.push("-i".to_string());
            args.push(key.display().to_string());
            args.push("-o".to_string());
            args.push("IdentitiesOnly=yes".to_string());
        }
    }
    args
}

fn ssh_dest(target: &ResolvedSshTarget) -> String {
    match &target.user {
        Some(u) if !u.trim().is_empty() => format!("{}@{}", u.trim(), target.host),
        _ => target.host.clone(),
    }
}

pub fn ssh_exec_raw(
    target: &ResolvedSshTarget,
    remote_cmd: &str,
    timeout_ms: u64,
) -> Result<CmdResult, String> {
    let ssh = ssh_bin_path().ok_or_else(|| {
        "OpenSSH (`ssh`) is not installed. Run `hub_setup` (or `pkg install openssh`) first."
            .to_string()
    })?;
    let mut cmd = prefix_command(&ssh);
    for a in build_ssh_base_args(target) {
        cmd.arg(a);
    }
    cmd.arg(ssh_dest(target));
    cmd.arg(remote_cmd);
    run_command_timeout(cmd, timeout_ms)
}

pub fn detect_remote_os(target: &ResolvedSshTarget) -> Result<String, String> {
    if matches!(target.os_hint.as_str(), "windows" | "macos" | "linux") {
        return Ok(target.os_hint.clone());
    }
    let res = ssh_exec_raw(target, "uname -s", 8_000)?;
    let out = res.stdout.trim();
    if res.exit_code == 0 {
        if out.eq_ignore_ascii_case("Linux") {
            return Ok("linux".to_string());
        }
        if out.eq_ignore_ascii_case("Darwin") {
            return Ok("macos".to_string());
        }
        if out.to_ascii_lowercase().contains("mingw")
            || out.to_ascii_lowercase().contains("msys")
            || out.to_ascii_lowercase().contains("cygwin")
        {
            return Ok("windows".to_string());
        }
    }
    // Check if connection itself failed before probing PowerShell
    if res.stderr.contains("Permission denied")
        || res.stderr.contains("Connection refused")
        || res.stderr.contains("No route to host")
        || res.stderr.contains("Operation timed out")
        || res.timed_out
    {
        return Err(format!(
            "SSH connection to {} failed: {}",
            ssh_dest(target),
            res.stderr.trim()
        ));
    }

    let ps_cmd = encode_powershell_command("[System.Environment]::OSVersion.Platform.ToString()");
    let ps_res = ssh_exec_raw(target, &ps_cmd, 10_000)?;
    if ps_res.exit_code == 0 && ps_res.stdout.to_ascii_lowercase().contains("win") {
        return Ok("windows".to_string());
    }

    Ok("unknown".to_string())
}

fn looks_catastrophic(command: &str) -> Option<&'static str> {
    let lower = command.to_ascii_lowercase();
    let patterns = [
        ("rm -rf /", "recursive root deletion"),
        ("rm -rf /*", "recursive root deletion"),
        ("mkfs.", "filesystem format"),
        ("format-volume", "Windows volume format"),
        ("clear-disk", "Windows disk wipe"),
        ("dd if=/dev/zero of=/dev/", "raw block device overwrite"),
        (":(){ :|:& };:", "fork bomb"),
        ("diskpart", "interactive partition editor"),
    ];
    for (pat, reason) in patterns {
        if lower.contains(pat) {
            return Some(reason);
        }
    }
    None
}

pub fn pc_exec(
    target: &ResolvedSshTarget,
    command: &str,
    shell_mode: &str,
    timeout_ms: u64,
    allow_destructive: bool,
) -> Result<PcExecResult, String> {
    if !allow_destructive {
        if let Some(reason) = looks_catastrophic(command) {
            return Err(format!(
                "Blocked potentially catastrophic command ({reason}). Ask the user for explicit confirmation and pass allow_destructive=true if intended."
            ));
        }
    }

    let detected_os = detect_remote_os(target)?;
    let (shell_used, wire_cmd) = match shell_mode.to_ascii_lowercase().as_str() {
        "powershell" | "ps" => ("powershell".to_string(), encode_powershell_command(command)),
        "cmd" => ("cmd".to_string(), format!("cmd /c {command}")),
        "bash" | "sh" => ("sh".to_string(), command.to_string()),
        _ => {
            if detected_os == "windows" {
                ("powershell".to_string(), encode_powershell_command(command))
            } else {
                ("sh".to_string(), command.to_string())
            }
        }
    };

    let res = ssh_exec_raw(target, &wire_cmd, timeout_ms)?;
    Ok(PcExecResult {
        target: target.label.clone(),
        host: target.host.clone(),
        port: target.port,
        detected_os,
        shell_used,
        exit_code: res.exit_code,
        timed_out: res.timed_out,
        duration_ms: res.duration_ms,
        stdout: res.stdout,
        stderr: res.stderr,
    })
}

fn parse_sectioned_text(raw: &str) -> serde_json::Map<String, Value> {
    let mut map = serde_json::Map::new();
    let mut cur_key: Option<String> = None;
    let mut buf = String::new();
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("===AGY_SEC:") {
            if let Some(key) = cur_key.take() {
                map.insert(key, Value::String(buf.trim().to_string()));
                buf.clear();
            }
            cur_key = Some(rest.trim_end_matches("===").trim().to_string());
        } else {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    if let Some(key) = cur_key {
        map.insert(key, Value::String(buf.trim().to_string()));
    }
    map
}

/// Cross-OS one-call read-only diagnostic snapshot for Windows, macOS, or Linux PCs.
pub fn pc_diagnose(
    target: &ResolvedSshTarget,
    timeout_ms: u64,
) -> Result<Value, String> {
    let os = detect_remote_os(target)?;
    match os.as_str() {
        "windows" => {
            let ps_script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$os = Get-CimInstance Win32_OperatingSystem
$cs = Get-CimInstance Win32_ComputerSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$disks = Get-CimInstance Win32_LogicalDisk -Filter "DriveType=3" | ForEach-Object {
  [pscustomobject]@{
    drive = $_.DeviceID
    free_gb = [math]::Round($_.FreeSpace / 1GB, 2)
    total_gb = [math]::Round($_.Size / 1GB, 2)
    used_pct = if ($_.Size -gt 0) { [math]::Round((($_.Size - $_.FreeSpace) / $_.Size) * 100, 1) } else { 0 }
  }
}
$topProc = Get-Process | Sort-Object CPU -Descending | Select-Object -First 10 Name, Id, @{n='cpu_s';e={[math]::Round($_.CPU,1)}}, @{n='ram_mb';e={[math]::Round($_.WorkingSet64/1MB,1)}}
$stoppedAuto = Get-CimInstance Win32_Service -Filter "StartMode='Auto' AND State!='Running'" | Select-Object -First 12 Name, DisplayName, State
$events = Get-WinEvent -FilterHashtable @{LogName=@('System','Application'); Level=1,2; StartTime=(Get-Date).AddHours(-24)} -MaxEvents 15 | Select-Object TimeCreated, LogName, ProviderName, Id, @{n='Message';e={($_.Message -replace '\s+',' ').Substring(0, [math]::Min(180, $_.Message.Length))}}
$ips = Get-NetIPAddress -AddressFamily IPv4 | Where-Object { $_.IPAddress -notlike '127.*' } | Select-Object InterfaceAlias, IPAddress
$bat = Get-CimInstance Win32_Battery | Select-Object -First 1 EstimatedChargeRemaining, BatteryStatus
$report = [pscustomobject]@{
  hostname = $env:COMPUTERNAME
  os_caption = $os.Caption
  os_version = $os.Version
  build = $os.BuildNumber
  uptime_hours = [math]::Round(((Get-Date) - $os.LastBootUpTime).TotalHours, 2)
  cpu_name = $cpu.Name
  cpu_load_pct = $cpu.LoadPercentage
  ram_total_gb = [math]::Round($cs.TotalPhysicalMemory / 1GB, 2)
  ram_free_gb = [math]::Round($os.FreePhysicalMemory / 1MB, 2)
  disks = @($disks)
  top_processes = @($topProc)
  stopped_auto_services = @($stoppedAuto)
  recent_errors_24h = @($events)
  network_ipv4 = @($ips)
  battery = $bat
}
$report | ConvertTo-Json -Depth 4 -Compress
"#;
            let res = ssh_exec_raw(target, &encode_powershell_command(ps_script), timeout_ms)?;
            let parsed: Value = serde_json::from_str(res.stdout.trim())
                .unwrap_or_else(|_| json!({ "raw_stdout": res.stdout.trim() }));
            Ok(json!({
                "ok": res.exit_code == 0 && !res.timed_out,
                "target": target.label,
                "host": target.host,
                "detected_os": "windows",
                "duration_ms": res.duration_ms,
                "report": parsed,
                "stderr": res.stderr.trim()
            }))
        }
        "macos" => {
            let script = r#"
echo "===AGY_SEC:system==="
hostname; sw_vers 2>/dev/null; uname -a; uptime
echo "===AGY_SEC:hardware_mem==="
sysctl -n machdep.cpu.brand_string hw.ncpu hw.memsize 2>/dev/null; vm_stat | head -n 12
echo "===AGY_SEC:storage==="
df -h / /System/Volumes/Data 2>/dev/null || df -h
echo "===AGY_SEC:processes==="
ps -Ao pid,pcpu,pmem,comm -r | head -n 12
echo "===AGY_SEC:network==="
ifconfig | awk '/^[a-z0-9]+:/{iface=$1} /inet /{print iface, $2}'
echo "===AGY_SEC:battery==="
pmset -g batt 2>/dev/null || true
echo "===AGY_SEC:recent_errors==="
log show --last 15m --style compact --predicate 'messageType == error OR messageType == fault' 2>/dev/null | tail -n 25 || true
"#;
            let res = ssh_exec_raw(target, script, timeout_ms)?;
            Ok(json!({
                "ok": res.exit_code == 0 && !res.timed_out,
                "target": target.label,
                "host": target.host,
                "detected_os": "macos",
                "duration_ms": res.duration_ms,
                "sections": parse_sectioned_text(&res.stdout),
                "stderr": res.stderr.trim()
            }))
        }
        _ => {
            // Linux / Ubuntu / Debian / generic POSIX
            let script = r#"
echo "===AGY_SEC:system==="
hostname; (grep -E '^(PRETTY_NAME|VERSION)=' /etc/os-release 2>/dev/null || uname -a); uname -r; uptime
echo "===AGY_SEC:cpu_memory==="
nproc 2>/dev/null; grep -m1 'model name' /proc/cpuinfo 2>/dev/null || true; free -m 2>/dev/null || head -n 5 /proc/meminfo
echo "===AGY_SEC:storage==="
df -h -x tmpfs -x devtmpfs -x squashfs 2>/dev/null || df -h
echo "===AGY_SEC:processes==="
ps -eo pid,pcpu,pmem,comm --sort=-pcpu 2>/dev/null | head -n 12
echo "===AGY_SEC:failed_services==="
systemctl --failed --no-pager --plain 2>/dev/null | head -n 20 || true
echo "===AGY_SEC:recent_errors==="
journalctl -p err -n 20 --no-pager 2>/dev/null || dmesg --level=err,crit,alert,emerg 2>/dev/null | tail -n 20 || true
echo "===AGY_SEC:network==="
ip -4 -brief addr 2>/dev/null || hostname -I 2>/dev/null || true
ip route show default 2>/dev/null || true
echo "===AGY_SEC:battery_thermal==="
for b in /sys/class/power_supply/BAT*; do [ -d "$b" ] && echo "$(basename "$b"): $(cat "$b/capacity" 2>/dev/null)% $(cat "$b/status" 2>/dev/null)"; done
for t in /sys/class/thermal/thermal_zone*; do [ -f "$t/temp" ] && echo "$(cat "$t/type" 2>/dev/null): $(cat "$t/temp" 2>/dev/null)"; done | head -n 8
"#;
            let res = ssh_exec_raw(target, script, timeout_ms)?;
            Ok(json!({
                "ok": res.exit_code == 0 && !res.timed_out,
                "target": target.label,
                "host": target.host,
                "detected_os": os,
                "duration_ms": res.duration_ms,
                "sections": parse_sectioned_text(&res.stdout),
                "stderr": res.stderr.trim()
            }))
        }
    }
}

pub fn pc_transfer(
    target: &ResolvedSshTarget,
    direction: &str,
    remote_path: &str,
    local_path: &str,
    recursive: bool,
    timeout_ms: u64,
) -> Result<Value, String> {
    let scp = scp_bin_path().ok_or_else(|| {
        "OpenSSH (`scp`) is not installed. Run `hub_setup` (`pkg install openssh`) first."
            .to_string()
    })?;
    let mut cmd = prefix_command(&scp);
    cmd.args([
        "-o",
        "BatchMode=yes",
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "ConnectTimeout=10",
        "-P",
        &target.port.to_string(),
    ]);
    if recursive {
        cmd.arg("-r");
    }
    if let Some(ref key) = target.identity_file {
        if key.is_file() {
            cmd.arg("-i").arg(key);
            cmd.args(["-o", "IdentitiesOnly=yes"]);
        }
    }
    let remote_spec = format!("{}:{remote_path}", ssh_dest(target));
    match direction.to_ascii_lowercase().as_str() {
        "pull" | "download" => {
            cmd.arg(&remote_spec).arg(local_path);
        }
        "push" | "upload" => {
            cmd.arg(local_path).arg(&remote_spec);
        }
        other => {
            return Err(format!(
                "Invalid direction '{other}'. Use 'pull' or 'push'."
            ));
        }
    }
    let res = run_command_timeout(cmd, timeout_ms)?;
    Ok(json!({
        "ok": res.exit_code == 0 && !res.timed_out,
        "direction": direction,
        "remote": remote_spec,
        "local": local_path,
        "exit_code": res.exit_code,
        "timed_out": res.timed_out,
        "duration_ms": res.duration_ms,
        "stdout": res.stdout.trim(),
        "stderr": res.stderr.trim()
    }))
}
