# AGY Video Studio 3D v3.0.0 (Native Rust ARM64 + Blender 5.0 Headless)

**`agy-video-studio` (`v3.0.0`)** is an MCP server and CLI **compiled in native ARM64 Rust (`-O3`, `LTO`, `LSE`)** for **Antigravity for Android**. It combines GPU-accelerated universal 2D video editing (`h264_mediacodec`), music and effects synthesis in **native Rust at 48 kHz stereo**, and real 3D animation with **Blender 5.0.0 Headless (`Cycles` + `OpenImageDenoise`)** via `ld-musl-aarch64.so.1` with no root, X11 server or `proot` needed.

---

## Key Additions in v3.0.0 (Rust Editing + Blender 3D)

1. **100% native ARM64 Rust MCP and CLI binary (`mcp/bin/agy-video-mcp` / `agy-video`):**
   - Instant startup (`<1 ms`, `<4 MB` RAM), no external crate dependencies, compiled with `+lse` hardware atomics.
2. **Real 3D engine with Blender 5.0.0 Headless (`blender_status`, `blender_setup`, `blender_render_scene`):**
   - Runs real `import bpy, bmesh` with **Cycles** raytracing + the **Intel OpenImageDenoise (`2.3.3`)** AI denoiser directly on ARM64 cores.
   - **Built-in 3D presets in the Claude Fable style:**
     - `"voxel_coder_laptop"`: beveled 3D laptop with individual keys, an emissive screen synced to code/chat video, and an articulated **3D voxel** mascot with glowing eyes and a *glitch* dissolve.
     - `"voxel_backrooms_loop"`: yellow *Backrooms*-style 3D maze with `retry()` wallpaper, fluorescent lights, extruded 3D text (`ATTEMPT 44`), a `CONTEXT` bar, gray clones and a glowing `break;` portal.
     - `"studio_pedestal_3d"` and `"custom_bpy"` (free Python `bpy` scripts + `.glb` / `.blend` export).
3. **Animated code, terminal and chat screens (`video_render_code_screen`):**
   - Renders editor windows with syntax highlighting (`checkout.js`), `$ run tests -> ✗ Attempt 31 -> Thinking...` loops and animated chats, ready for TikTok or for projection onto the 3D laptop in Blender.
4. **Native Rust audio and SFX studio (`audio_studio_generate`):**
   - Rust synthesis of 6 music styles (including `"dark_synth_slowed"`) and 6 procedural stereo effects (`"mech_typing"`, `"error_buzz"`, `"white_glitch"`, `"portal_flash"`, `"success_chime"`, `"footsteps"`), plus character voices (`"cute_voxel_bot"`, `"backrooms_echo"`, `"deep_ai"`).

---

## The 18 Included MCP Tools

1. `video_environment_status`: Rust diagnostics for ARM64, `h264_mediacodec` GPU, Blender 5.0, fonts, Shizuku and apps.
2. `blender_status`: Blender 5.0 Headless status, OpenImageDenoise, free RAM and 3D presets.
3. `blender_setup`: On-demand installer of Blender 5.0 ARM64 in `$PREFIX/opt/blender-rootfs`.
4. `blender_render_scene`: 3D builder and renderer (`preview_stills` for visual self-checking, MP4 `animation` on GPU and `.glb`/`.blend` `model_only`).
5. `video_render_code_screen`: Animated code screens, terminal attempts and AI chat bubbles.
6. `audio_studio_generate`: Rust music and SFX synthesis + timed dialogue with character DSP and subtitles.
7. `video_probe_and_scenes`: Fast scene detection (`scdet`), silences and frozen pauses.
8. `video_smart_autocut`: Automatic trimming of silence or dead air.
9. `video_universal_edit`: Multi-purpose editor (`16:9`, `9:16`, `1:1`, `4:5`, `source`) with `xfade` transitions, color grading, Split-Screen, Facecam PiP and subtitles.
10. `video_utility_ops`: Microphone cleanup to `-16 LUFS`, WhatsApp compression, thumbnails, audio extraction and GIFs.
11. `video_keynote_trailer`: 60fps Keynote presentations with titanium frames and optical gradients.
12. `video_render_viral_tiktok`: Fast short-format renderer with zoom punches and `.ass` subtitles.
13. `capcut_android_list_drafts`: Lists CapCut Android drafts via Shizuku (`rish`).
14. `capcut_export_draft`: Root-free multi-track injection into CapCut Mobile.
15. `android_screen_record`: Hardware screen recording via Shizuku (`start`, `stop`, `timed`).
16. `android_ui_inspect`: On-screen button and coordinate inspection (`uiautomator`).
17. `android_ui_action`: Autonomous touch control (`tap`, `tap_text`, `swipe`, `launch_app`).
18. `android_media_and_intent`: Gallery refresh (`MediaStore`) and direct share to TikTok, YouTube, Instagram or CapCut.
