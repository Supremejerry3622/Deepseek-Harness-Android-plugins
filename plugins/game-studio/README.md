# Game Studio 2D/3D (`v2.0.0`) — Native Rust ARM64 Engine + `GDExtension` + Local `.apk` Compiler

Official native **ARM64 (`aarch64` + `LSE` + multi-core `Rayon`)** plugin for **Antigravity for Android** that turns your phone or tablet into a **100% local, cloud-free AAA studio** to develop and *port* **2D and 3D games at 120–144 FPS** on **Godot 4.7 Vulkan**.

> [!TIP]
> **What's new in `v2.0.0` (Unity `IL2CPP`-class / C++ power, 100% offline on your Android):**
> - **Native ARM64 `GDExtension` engine (`godot_gdextension_build`):** compiles `.so` libraries (`arm64-v8a` Bionic) in **~1 second** in **C/C++ (`clang -O3 -march=armv8.1-a`)** or **Rust (`rustc cdylib -O3`)**, registered directly in Godot 4's `ClassDB`, to move hundreds or thousands of RTS/MOBA units, *Fog of War* or heavy physics at machine-code speed.
> - **Local `.apk` build and install in seconds (`godot_apk_build_deploy`):** uses a patched **`godot 4.7` headless** + a smart HTTP-Range extractor (downloads only ~120 MB of the Android template, saving **>1 GB**) + `apksigner` v2 signing and automatic injection of your `.so` files into `lib/arm64-v8a/` to install and play instantly via `rish` without touching the cloud.
> - **Vulkan shaders (`.gdshader`) + `MultiMesh` GPU Instancing (`godot_shader_and_world`):** multi-layer *splatmap* terrain with GPU *Fog of War*, stylized water, *toon/cel-shading*, neon PBR with *glow* and `MultiMeshInstance3D` scenes able to draw **500–5,000 3D units in a single *draw call***.
> - **144 Hz Live Debugger (`android_game_profiler`):** detects the real screen rate (`SurfaceFlinger` 60/120/144 Hz) and captures live `logcat -s godot` (`GDScript` errors, `GDExtension` traces, Vulkan and `PSS` RAM).

---

## The 16 Native Rust MCP Tools

| Tool | Department | Native ARM64 Function |
| :--- | :--- | :--- |
| `studio_status` | Diagnostics | Verifies Rust engines (`Rayon`, `GLB`, `WAV DSP`, `DDS/TGA`), `godot-bin` 4.7 headless, `GDExtension` compilers (`clang`/`rustc`), APK templates and `rish` connectivity. |
| `godot_toolchain_setup` | Auto-Installer | Installs and patches `godot 4.7` (`31-byte prefix`), extracts `gdextension_interface.h`, configures the Android SDK/Keystore and downloads only the Android template via HTTP Range (saves >1 GB). |
| `godot_scaffold_project` | 2D/3D Engine | Generates **Godot 4.7 (Vulkan PBR + Glow, 120–144 Hz)** 2D/3D projects with a touch HUD, valid APK preset and optional `GDExtension` module (`with_gdextension: true`). |
| `godot_gdextension_build` | C++/Rust Core | Compiles native `lib*.android.arm64.so` libraries in **C/C++ or Rust** (`~1s`) and writes a `<mod>.gdextension` compatible with both the local console and the Android `.apk`. |
| `godot_shader_and_world` | Vulkan & GPU | Creates `.gdshader` + `.tres` shaders (`rts_splatmap_fog`, `stylized_water`, `neon_pbr_emissive`, `toon_cel_outline`) and `MultiMeshInstance3D` swarms (1 *draw call*). |
| `godot_apk_build_deploy` | 0-Cloud APK Build | Exports the signed `arm64-v8a` `.apk` locally (with `libgodot_android.so` + your `GDExtension` `.so` files), installs it with `pm install` and launches the game on screen via `rish`. |
| `godot_create_scene` | `.tscn` Scenes | Generates valid `.tscn` scenes (characters, enemies, projectiles, UI) with collisions and `.gd` scripts. |
| `godot_validate_project` | Static QA | Audits broken `res://` references in `.tscn/.tres/.gd/.gdextension` and detects mobile textures larger than `2048px`. |
| `sprite_pack_atlas` | Multi-core 2D Art | Packs `.png`, `.webp`, `.tga`, `.dds`, `.bmp` and `.jpg` sprites in parallel with `Rayon` into an **RGBA Sprite Atlas** + `AtlasTexture` (`.tres`). |
| `sprite_process` | Pixel Art & 2D Light | *Nearest-Neighbor* scaling, alpha trimming, *colorkey*, **2D Sobel Normal Maps (`generate_normal_map`)**, *spritesheet* slicing and Android icons. |
| `model3d_inspect_glb` | 3D Pipeline | `glTF 2.0` (`.glb/.gltf`) binary inspector: meshes, vertices, triangles, *draw calls*, bones (`joints`), animations and embedded textures. |
| `model3d_optimize_glb` | 3D Pipeline + LODs | Downsizes embedded 2K/4K textures in `.glb` (PNG/JPEG/WebP) and runs **native 3D spatial triangle decimation (`simplify_ratio`)**. |
| `audio_sfx_master` | 0-Delay Audio DSP | Rust DSP engine (`hound`) for 8/16/24/32-bit WAV: trims leading silence (`0 ms` attack), normalizes to `-1.0 dBFS` and creates **click-free BGM loops**. |
| `gamedata_balance_sim` | Game Design | Ultra-fast Monte Carlo simulator (up to `100,000` duels in ms) for *Time-To-Kill*, effective DPS, Warcraft/DotA-style armor and crits. |
| `android_game_profiler` | Live Debugger | Profiles games at **60–144 Hz** via `rish`: real FPS, `SurfaceFlinger` Hz, `gfxinfo`, `PSS` RAM, temperature and live **`logcat -s godot`** logs. |
| `android_godot_launch` | Launcher | Opens **Godot 4 Android Editor** (`org.godotengine.editor.v4`) or any compiled APK directly on screen via `rish`. |

---

## Quick Terminal Commands (`agy-game-studio`)

```bash
# 1. Prepare the local APK compiler (Godot 4.7 headless + Android template via HTTP Range):
agy-game-studio setup

# 2. Compile a native ARM64 GDExtension (C/C++ or Rust) inside a project:
agy-game-studio gdext /storage/emulated/0/Documents/Games/MyGame cpp

# 3. Export a signed APK in seconds, install and launch on screen:
agy-game-studio export-apk /storage/emulated/0/Documents/Games/MyGame
```
