# Unity Studio Android (`v1.0.0`) — Native Rust ARM64 Engine + Official `unity-cli` v1.0.0 Ported

Official native **ARM64 (`aarch64` + `LSE`)** plugin for **Antigravity for Android** that unites an ultra-fast MCP engine in **pure Rust (`<10 MB` RAM, instant startup)** with the **official `unity-cli v1.0.0` from Unity Technologies ported to Android ARM64**, letting you create, audit, compile for **$0 in the cloud** (**Unity 6.3 LTS `6000.3.28f1` Personal**) and live-debug **2D and 3D games at 120–144 FPS** directly from your phone or tablet.

> [!TIP]
> **Complete Zero-PC Flow Verified on a Real Device:**
> 1. **Break-proof local authoring:** generates **Unity 6.3 LTS (`6000.3.28f1`, 100% compatible with the free Unity Personal license)** projects with touch controls, **120–144 Hz** screen unlock (`optimizedFramePacing = false`) and an `Assets/Resources/NeonLit.shader` shader immune to Vulkan/GLES3 *stripping* (zero magenta `#FF00FF` screens).
> 2. **$0 Cloud build (`arm64-v8a` IL2CPP):** compile the `.apk` or `.aab` for free with **GitHub Actions (`GameCI`)** or **Unity Cloud Build** using one-tap OAuth activation.
> 3. **Install and live telemetry (`rish`):** install the `.apk` straight onto your Android, capture C#/IL2CPP exceptions in `logcat -s Unity` and measure real FPS, screen hertz (`SurfaceFlinger`), `PSS` RAM and temperature.

---

## The 13 Native Rust MCP Tools

| Tool | Department | Native ARM64 Function |
| :--- | :--- | :--- |
| `unity_status` | Diagnostics | Checks the ARM64 Rust engine, `unity-cli v1.0.0` status and OAuth session, `rish`/ADB connection and Cloud tools (`gh`, `git`). |
| `unity_cli_exec` | Official CLI | Runs any official **`unity-cli v1.0.0`** subcommand on Android (`releases`, `docs`, `auth`, `license`, `projects`, `vcs diff/blame/guid`, `pipeline cloud-build`) with clean JSON output. |
| `unity_cli_setup` | Auto-Installer | Downloads from the Unity CDN and automatically patches `unity-linux-arm64` + a 31-byte `glibc` + the `libunity_android_compat.so` shim (`ENOSYS` for syscalls `217/218/219`) and `$PREFIX/bin/{unity,agy-unity}` wrappers. |
| `unity_project_create` | 2D/3D Engine | Creates **Unity 6.3 LTS (`6000.3.28f1`)** 2D or 3D projects preconfigured for Android `arm64-v8a` IL2CPP, 120–144 Hz, touch *New Input System*, `Resources/NeonLit.shader`, deterministic `.meta` files and a $0 CI workflow. |
| `unity_script_create` | C# Scripting | Creates or updates `.cs` scripts, shaders or UI Toolkit assets, validating exact `class == file` matching in `MonoBehaviour` and generating its `.meta` with a deterministic GUID. |
| `unity_scene_build` | YAML Serializer | Builds pure `.unity` scenes and `.prefab` files (`%YAML 1.1`) in Rust with camera, light, 2D/3D primitives, colliders, `Rigidbody` and script binding by `guid`. |
| `unity_yaml_audit` | Pre-Flight QA | Audits in `<1s` before compiling: repairs missing `.meta` files, detects duplicate GUIDs, verifies `&fileID` links in scenes/prefabs and validates C# keys/classes. |
| `unity_package_io` | Offline Packages | Pure Rust `.unitypackage` engine (`tar.gz`): inspects (`inspect`), imports (`import`) or exports (`export`) `Assets/` folders preserving their GUIDs. |
| `unity_asset_opt` | 3D Art and Audio | Inspects mobile budgets of `.glb` models (triangles, bones, *draw calls*) and masters `.wav` audio with zero latency (`0 ms` attack, `-1.0 dBFS` and BGM loops). |
| `unity_ci_workflow` | $0 Cloud Build | Orchestrates free builds in **GitHub Actions (`GameCI`)**: `scaffold` (with ~35 GB disk cleanup and automatic Personal activation), `trigger`, `status`, `CS...` error `logs` and `download_apk`. |
| `unity_apk_deploy` | APK Deployment | Installs your `.apk` on the phone via `rish` (auto-resolving signature-change `INSTALL_FAILED_UPDATE_INCOMPATIBLE`), clears `logcat` and launches the game on screen. |
| `unity_live_debug` | Live Debugger | Captures live `logcat -s Unity` (C# exceptions, shaders, `Debug.Log`) alongside FPS, `gfxinfo`, real refresh rate (`60/120/144 Hz`), `PSS` RAM and battery temperature. |
| `unity_remote_mcp` | Remote Bridge | Optional HTTP JSON-RPC bridge to control an open Unity 6 Editor on PC/Mac over local Wi-Fi or Tailscale. |

---

## Quick Activation of the Official `unity-cli`

The **13 Rust MCP tools** start in `<2 ms` as soon as you install the plugin from the Marketplace. To download and activate the official **`unity-cli v1.0.0`** binary in a terminal (or when running `unity` for the first time):

```bash
# Installs and patches unity-linux-arm64 v1.0.0 + glibc automatically:
agy-unity setup

# Signs in via OAuth with your free Unity Personal account:
unity auth login
```
