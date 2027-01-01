use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const VERSION: &str = "1.0.0";
pub const CLI_MARKER: &str = "# AGY_DEVICE_HUB_CLI v1.0.0";
pub const SETUP_MARKER: &str = "# AGY_DEVICE_HUB_SETUP v1.0.0";
pub const DEFAULT_OTG_BRIDGE_URL: &str = "http://127.0.0.1:45159";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceProfile {
    pub id: String,
    pub name: String,
    /// "pc" | "android" | "serial"
    pub kind: String,
    /// "windows" | "macos" | "linux" | "android" | "unknown"
    #[serde(default = "default_unknown")]
    pub os: String,
    /// "ssh" | "adb_wifi" | "adb_otg" | "serial_otg"
    pub transport: String,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub identity_file: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub last_seen_unix: Option<u64>,
}

fn default_unknown() -> String {
    "unknown".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HubConfig {
    pub otg_bridge_url: String,
    pub default_ssh_timeout_ms: u64,
    pub default_adb_timeout_ms: u64,
    pub profiles: Vec<DeviceProfile>,
}

impl Default for HubConfig {
    fn default() -> Self {
        Self {
            otg_bridge_url: DEFAULT_OTG_BRIDGE_URL.to_string(),
            default_ssh_timeout_ms: 25_000,
            default_adb_timeout_ms: 15_000,
            profiles: Vec::new(),
        }
    }
}

impl HubConfig {
    pub fn load() -> Self {
        let path = config_file();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<HubConfig>(&raw) {
                cfg.sanitize();
                return cfg;
            }
        }
        Self::default()
    }

    pub fn sanitize(&mut self) {
        if self.otg_bridge_url.trim().is_empty() {
            self.otg_bridge_url = DEFAULT_OTG_BRIDGE_URL.to_string();
        }
        self.default_ssh_timeout_ms = self.default_ssh_timeout_ms.clamp(3_000, 180_000);
        self.default_adb_timeout_ms = self.default_adb_timeout_ms.clamp(2_000, 120_000);
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_file();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
        }
        let body = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize hub config: {e}"))?;
        atomic_write(&path, format!("{body}\n").as_bytes(), 0o600)
    }

    pub fn find_profile(&self, key: &str) -> Option<&DeviceProfile> {
        let k = key.trim().to_ascii_lowercase();
        self.profiles
            .iter()
            .find(|p| p.id.to_ascii_lowercase() == k || p.name.to_ascii_lowercase() == k)
    }
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn home_dir() -> PathBuf {
    if let Some(h) = env::var_os("HOME") {
        let p = PathBuf::from(h);
        if !p.as_os_str().is_empty() {
            return p;
        }
    }
    if let Ok(exe) = env::current_exe() {
        let s = exe.to_string_lossy();
        if let Some(idx) = s.find("/.gemini/") {
            return PathBuf::from(&s[..idx]);
        }
    }
    PathBuf::from("/data/user/0/com.agy/files")
}

pub fn prefix_dir() -> PathBuf {
    if let Some(p) = env::var_os("PREFIX") {
        let pb = PathBuf::from(p);
        if !pb.as_os_str().is_empty() {
            return pb;
        }
    }
    home_dir().join("usr")
}

pub fn prefix_bin_dir() -> PathBuf {
    prefix_dir().join("bin")
}

pub fn prefix_lib_dir() -> PathBuf {
    prefix_dir().join("lib")
}

pub fn is_prefix_bootstrap_ready() -> bool {
    prefix_lib_dir().join("libandroid-support.so").is_file()
}

pub fn prefix_tmp_dir() -> PathBuf {
    prefix_dir().join("tmp")
}

pub fn mux_dir() -> PathBuf {
    prefix_tmp_dir().join("agy-hub-mux")
}

pub fn captures_dir() -> PathBuf {
    prefix_tmp_dir().join("agy-hub-captures")
}

pub fn plugin_dir() -> PathBuf {
    home_dir().join(".gemini/config/plugins/agy-device-hub")
}

pub fn config_file() -> PathBuf {
    home_dir().join(".gemini/config/agy-device-hub.json")
}

pub fn otg_runtime_json_path() -> PathBuf {
    home_dir().join(".gemini/runtime/usb-otg-bridge.json")
}

pub fn otg_spec_path() -> PathBuf {
    plugin_dir().join("docs/OTG_BRIDGE_SPEC.md")
}

pub fn ssh_dir() -> PathBuf {
    home_dir().join(".ssh")
}

pub fn hub_ssh_key_path() -> PathBuf {
    ssh_dir().join("agy_device_hub_ed25519")
}

pub fn hub_ssh_pub_path() -> PathBuf {
    ssh_dir().join("agy_device_hub_ed25519.pub")
}

pub fn android_home_dir() -> PathBuf {
    home_dir().join(".android")
}

pub fn mcp_bin_path() -> PathBuf {
    let preferred = plugin_dir().join("mcp/bin/agy-device-hub-mcp");
    if preferred.is_file() {
        return preferred;
    }
    env::current_exe().unwrap_or(preferred)
}

pub fn is_executable(path: &Path) -> bool {
    fs::metadata(path)
        .map(|m| m.is_file() && (m.permissions().mode() & 0o111 != 0))
        .unwrap_or(false)
}

pub fn find_prefix_or_path_bin(name: &str) -> Option<PathBuf> {
    let candidate = prefix_bin_dir().join(name);
    if is_executable(&candidate) {
        return Some(candidate);
    }
    if let Some(path_var) = env::var_os("PATH") {
        for dir in env::split_paths(&path_var) {
            if dir.to_string_lossy().contains("runtime/bin") {
                continue;
            }
            let p = dir.join(name);
            if is_executable(&p) {
                return Some(p);
            }
        }
    }
    for sys in ["/system/bin", "/system/xbin", "/usr/bin", "/bin"] {
        let p = Path::new(sys).join(name);
        if is_executable(&p) {
            return Some(p);
        }
    }
    None
}

pub fn adb_bin_path() -> Option<PathBuf> {
    find_prefix_or_path_bin("adb")
}

pub fn ssh_bin_path() -> Option<PathBuf> {
    find_prefix_or_path_bin("ssh")
}

pub fn scp_bin_path() -> Option<PathBuf> {
    find_prefix_or_path_bin("scp")
}

pub fn ssh_keygen_bin_path() -> Option<PathBuf> {
    find_prefix_or_path_bin("ssh-keygen")
}

pub fn pkg_bin_path() -> Option<PathBuf> {
    let p = prefix_bin_dir().join("pkg");
    if is_executable(&p) {
        return Some(p);
    }
    let r = home_dir().join("runtime/bin/pkg");
    if is_executable(&r) {
        return Some(r);
    }
    None
}

pub fn atomic_write(path: &Path, content: &[u8], mode: u32) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("Invalid target path: {}", path.display()))?;
    fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;

    let fname = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("tmp");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = parent.join(format!(".{fname}.{}.{nanos}.tmp", std::process::id()));
    fs::write(&tmp, content).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(mode));
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("rename {} -> {}: {e}", tmp.display(), path.display())
    })
}

pub fn ensure_wrappers_installed() -> Result<(), String> {
    let bin_dir = prefix_bin_dir();
    fs::create_dir_all(&bin_dir).map_err(|e| format!("mkdir {}: {e}", bin_dir.display()))?;
    let _ = fs::create_dir_all(mux_dir());
    let _ = fs::set_permissions(mux_dir(), fs::Permissions::from_mode(0o700));
    let _ = fs::create_dir_all(captures_dir());

    let home = home_dir();
    let prefix = prefix_dir();
    let mcp_bin = mcp_bin_path();
    let setup_script = plugin_dir().join("mcp/bin/agy-hub-setup");

    let cli_path = bin_dir.join("agy-hub");
    let cli_ok = fs::read_to_string(&cli_path)
        .map(|s| s.contains(CLI_MARKER))
        .unwrap_or(false);
    if !cli_ok {
        let body = format!(
            "#!/system/bin/sh\n\
            {CLI_MARKER}\n\
            export HOME=\"${{HOME:-{home}}}\"\n\
            export PREFIX=\"${{PREFIX:-{prefix}}}\"\n\
            if [ ! -f \"$PREFIX/lib/libandroid-support.so\" ]; then\n\
                unset LD_PRELOAD LD_LIBRARY_PATH 2>/dev/null || true\n\
            fi\n\
            MCP_BIN=\"$HOME/.gemini/config/plugins/agy-device-hub/mcp/bin/agy-device-hub-mcp\"\n\
            if [ -x \"$MCP_BIN\" ]; then\n\
                exec \"$MCP_BIN\" cli \"$@\"\n\
            fi\n\
            exec \"{mcp_bin}\" cli \"$@\"\n",
            home = home.display(),
            prefix = prefix.display(),
            mcp_bin = mcp_bin.display(),
        );
        atomic_write(&cli_path, body.as_bytes(), 0o755)?;
    }

    let setup_path = bin_dir.join("agy-hub-setup");
    let setup_ok = fs::read_to_string(&setup_path)
        .map(|s| s.contains(SETUP_MARKER))
        .unwrap_or(false);
    if !setup_ok {
        let body = format!(
            "#!/system/bin/sh\n\
            {SETUP_MARKER}\n\
            export HOME=\"${{HOME:-{home}}}\"\n\
            export PREFIX=\"${{PREFIX:-{prefix}}}\"\n\
            exec /system/bin/sh \"{setup}\" \"$@\"\n",
            home = home.display(),
            prefix = prefix.display(),
            setup = setup_script.display(),
        );
        atomic_write(&setup_path, body.as_bytes(), 0o755)?;
    }
    Ok(())
}

pub fn is_cli_wrapper_healthy() -> bool {
    let p = prefix_bin_dir().join("agy-hub");
    is_executable(&p)
        && fs::read_to_string(&p)
            .map(|s| s.contains(CLI_MARKER))
            .unwrap_or(false)
}

/// Build a Command configured for Android `$PREFIX` binaries (`ssh`, `scp`, `adb`, `pkg`).
pub fn prefix_command(bin: &Path) -> Command {
    let mut cmd = Command::new(bin);
    let home = home_dir();
    let prefix = prefix_dir();
    let tmp = prefix_tmp_dir();
    let _ = fs::create_dir_all(&tmp);
    let _ = fs::create_dir_all(android_home_dir());

    cmd.env("HOME", &home)
        .env("PREFIX", &prefix)
        .env("ANDROID_USER_HOME", android_home_dir())
        .env("TMPDIR", &tmp);

    let cert = prefix.join("etc/tls/cert.pem");
    if cert.is_file() {
        cmd.env("SSL_CERT_FILE", &cert)
            .env("CURL_CA_BUNDLE", &cert);
    }

    if is_prefix_bootstrap_ready() {
        let lib = prefix_lib_dir();
        cmd.env("LD_LIBRARY_PATH", &lib);
        cmd.env(
            "PATH",
            format!(
                "{}:{}:/system/bin:/system/xbin",
                prefix_bin_dir().display(),
                home.join("runtime/bin").display()
            ),
        );
    } else {
        cmd.env_remove("LD_LIBRARY_PATH");
        cmd.env_remove("LD_PRELOAD");
    }
    cmd
}

#[derive(Debug, Clone, Serialize)]
pub struct CmdResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub duration_ms: u64,
}

/// Run a Command with process-group isolation and a hard SIGKILL timeout watchdog.
pub fn run_command_timeout(mut cmd: Command, timeout_ms: u64) -> Result<CmdResult, String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    unsafe {
        cmd.pre_exec(|| {
            libc::setpgid(0, 0);
            Ok(())
        });
    }

    let started = Instant::now();
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn process: {e}"))?;
    let pid = child.id() as libc::pid_t;

    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();

    let out_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut p) = out_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let err_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut p) = err_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });

    let deadline = Duration::from_millis(timeout_ms.max(250));
    let mut timed_out = false;
    let exit_code;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                exit_code = status.code().unwrap_or(-1);
                break;
            }
            Ok(None) => {
                if started.elapsed() >= deadline {
                    timed_out = true;
                    unsafe {
                        libc::kill(-pid, libc::SIGKILL);
                        libc::kill(pid, libc::SIGKILL);
                    }
                    let _ = child.wait();
                    exit_code = 124;
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => {
                unsafe {
                    libc::kill(-pid, libc::SIGKILL);
                }
                return Err(format!("wait error: {e}"));
            }
        }
    }

    let stdout_bytes = out_handle.join().unwrap_or_default();
    let stderr_bytes = err_handle.join().unwrap_or_default();

    Ok(CmdResult {
        exit_code,
        stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
        timed_out,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}

/// Ensure a package is installed via Antigravity's native `pkg` CLI (`pkg install <name>`).
pub fn ensure_pkg_installed(pkg_name: &str, check_bin: &str) -> Result<String, String> {
    if let Some(p) = find_prefix_or_path_bin(check_bin) {
        return Ok(format!("{pkg_name} already installed ({})", p.display()));
    }
    let pkg = pkg_bin_path()
        .ok_or_else(|| format!("`pkg` not found; cannot install `{pkg_name}` automatically"))?;
    let mut cmd = prefix_command(&pkg);
    cmd.args(["install", pkg_name]);
    let res = run_command_timeout(cmd, 180_000)?;
    if res.timed_out {
        return Err(format!("`pkg install {pkg_name}` timed out"));
    }
    if find_prefix_or_path_bin(check_bin).is_some() {
        Ok(format!("Installed {pkg_name} successfully"))
    } else {
        Err(format!(
            "`pkg install {pkg_name}` exited with {}: {}",
            res.exit_code,
            if res.stderr.trim().is_empty() {
                res.stdout.trim()
            } else {
                res.stderr.trim()
            }
        ))
    }
}
