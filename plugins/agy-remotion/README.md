# Remotion Studio Android (`agy-remotion` v1.0.0)

**Official Remotion 4.0 ARM64 engine ported to Android Bionic + native Rust MCP server (`<5 MB` RAM) + official Remotion skills** to code, live-preview and render programmatic videos in **React & TypeScript at 60 FPS** directly from your Android device.

---

## Android ARM64 Architecture

On Android (`com.agy`), installing only Remotion's official `SKILL.md` files fails because:
1. `node` reports `process.platform === "android"`, blocking `@remotion/renderer` and `@remotion/cli`.
2. The native Rust compositor (`@remotion/compositor-linux-arm64-musl`) requires the ELF interpreter `/lib/ld-linux-aarch64.so.1` + `libc.musl` / `libstdc++` / `libz`.
3. Remotion tries to download the Linux desktop (`glibc`) Chrome Headless Shell, which crashes under Android SELinux.
4. Shared storage such as `/sdcard/Video` is mounted `noexec`, preventing execution of binaries inside `node_modules`.

**`agy-remotion` solves all 4 barriers automatically:**
- **Shared engine in `$PREFIX/opt/remotion-engine`:** avoids downloading `400 MB` per project and lets you create `<50 KB` projects directly in `/sdcard/Video`.
- **ARM64 `musl` micro-runtime (`~2 MB`):** runs Remotion 4.0's official Rust binary and its FFmpeg 7.1 (`remotionshm`) at native ARMv8.1-A CPU speed.
- **Preload bridge (`android-preload.cjs`):** maps `android -> linux-arm64`, preserves `@esbuild/android-arm64` and redirects all headless rendering to native ARM64 Chromium (`--no-sandbox --disable-gpu --disable-dev-shm-usage`).
- **MediaCodec hardware acceleration + Android Gallery:** optionally runs the final `.mp4` through `h264_mediacodec` and indexes it instantly in `MediaStore` via `rish`.

---

## The 10 MCP Tools (`agy-remotion`)

| Tool | Function |
| :--- | :--- |
| `remotion_status` | Checks the ARM64 engine, Chromium, FFmpeg (`h264_mediacodec`), `musl` compositor and active servers. |
| `remotion_setup` | Installs and configures `chromium`, `ffmpeg`, `remotion-engine` and the ARM64 `musl` runtime in 1 step. |
| `remotion_project_create` | Creates lightweight React/TS projects (`saas_launch`, `apple_keynote`, `viral_reels_9_16`, `code_walkthrough`, `data_charts`). |
| `remotion_composition_write` | Writes `.tsx` scenes and registers `<Composition>` in `src/Root.tsx`. |
| `remotion_compositions_list` | Bundles and lists all registered compositions, dimensions, FPS and `defaultProps`. |
| `remotion_still_render` | Renders an exact frame to `.png`/`.jpeg` in `<2s` for quick visual inspection. |
| `remotion_render_video` | Exports `.mp4`/`.webm`/`.gif` at 30/60 FPS with `gpu_mediacodec` support and Android Gallery scanning. |
| `remotion_studio_server` | Starts, queries or stops **Remotion Studio** on `127.0.0.1:3100` and opens it in the browser with `xdg-open`. |
| `remotion_captions_generate` | Generates `@remotion/captions` word-by-word subtitles (+ optional TTS voiceover). |
| `remotion_cli_exec` | Runs any official `@remotion/cli` command under the Android ARM64 bridge. |
