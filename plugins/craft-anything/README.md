# Craft Anything + Ghidra 12.1.4 (Android ARM64 — v0.5.0 Plus)

Official native plugin for **Antigravity for Android (`aarch64-linux-android`)** that combines the full **Craft Anything** engine with the specialized **`craft-plus-mcp` engine in pure Rust (`ARMv8.1-A + LSE`)** — adding up to **335 MCP tools, 100% in Rust** — together with the native **ARM64 binaries of Ghidra 12.1.4** (`decompile` and `sleigh`).

> [!TIP]
> **How does it work in tiers without wasting RAM or storage?**
> 1. **Tier 1 — 100% Rust fast engine (active instantly, 0 extra downloads, `<50 MB` RAM):** the **335 MCP tools** work from the first second with no Java, Python or Node.js: Rust disassembler and pseudo-C, DEX/APK, Electron/JS, `.NET` + **NativeAOT**, **WASM**, **CUDA/PTX**, **ESP32/UF2/DeviceTree**, **Godot `.pck`**, **Unity `IL2CPP`**, **`.dol`/retro/firmware -> ELF** converter and **RL mock server from `.har`**.
> 2. **Tier 2 — Native ARM64 Ghidra 12.1.4 superpower (on demand):** when you need deep C++ struct/`vtable` recovery, SLEIGH or batch execution with `ghidra_headless_run`, type **"Install Ghidra"** in the chat (or run `craft-ghidra-setup`).

---

## What `v0.5.0` includes

| Component | Description |
| :--- | :--- |
| **`craft-anything-cli` + `craft-plus-mcp`** | `stdio` multiplexer and **100% Rust ARM64** binary engine (`PIE`, `16 KB` page-aligned, linked only against Bionic `libc.so`/`libdl.so`) exposing **335 unified MCP tools** (`100% <= 64` prefixed characters; automatically translates `native_fn_references_list`, `native_fn_instructions_list` and `native_rizin_session_cmd_run` so no tool is disabled). |
| **`retro_to_elf_convert` synthesizer (0 Java)** | Converts **GameCube/Wii (`.dol`)**, **16-bit DOS (`.com`)**, **ESP32 (`0xE9`)**, **UF2** and **raw ROMs** containers into a **standard ELF** executable with real virtual addresses and symbols for instant decompilation in Rust or Ghidra. |
| **Specialized IoT, GPU & Game parsers** | `firmware_esp_uf2_show`, `firmware_dtb_fit_show` (`.dtb` and U-Boot `FIT`), `gpu_cuda_ptx_show` (`nvcc` LZ4 decompressor + `PTX` kernels), `game_godot_pck_extract`, `game_il2cpp_meta_show` (`v24–v39`), `nativeaot_metadata_show`, `formats_beam_show` and `js_release_audit`. |
| **Docker-free RL environments (`rl_har_env_*`)** | `rl_har_env_build` converts `.har` captures into OpenAPI + `reward_checks.json` bundles, and `rl_har_env_serve` spins up an in-memory deterministic Rust HTTP mock server (`127.0.0.1`, `<2 MB` RAM) with `/__rl/reset`, `/__rl/trace` and `/__rl/evaluate` endpoints. |
| **Ghidra 12.1.4 ARM64 + `ghidra_headless_run`** | ARM64 C++ `decompile` and `sleigh` binaries, the `craft-ghidra-setup` installer and the safe `ghidra_headless_run` runner with a mobile RAM limit (`1536M`) and dot-free paths in `$PREFIX/tmp`. |
