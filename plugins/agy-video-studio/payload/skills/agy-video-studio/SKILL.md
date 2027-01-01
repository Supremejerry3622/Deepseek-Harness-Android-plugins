---
name: agy-video-studio
description: Native Android ARM64 universal 2D editing and 3D animation studio with Blender 5.0 Headless (v3.0): 3D voxel characters, Backrooms scenes and bpy code with Cycles + OpenImageDenoise, animated code/chat screens, YouTube 16:9, Vlogs, Podcasts, Reels/TikTok 9:16 and Keynote Trailers at 60fps with h264_mediacodec GPU, character voices + SFX, root-free CapCut bridge and Shizuku.
---

# AGY Video Studio v3.0 — Universal 2D Studio + Blender 5.0 3D for Android ARM64

This plugin turns **Antigravity for Android (ARM64 Bionic + Bare-Metal `ld-musl` + Shizuku)** into a complete **2D video editing and real programmatic 3D animation studio with Blender 5.0 Headless (`Cycles` + `OpenImageDenoise`)**, accelerated by the `h264_mediacodec` GPU.

## Map of the 18 MCP Tools by Video Type

### 1. Blender 5.0 Headless 3D Engine + Agentic Visual Loop (`blender_status`, `blender_setup`, `blender_render_scene`)
Runs **Blender 5.0.0 (`aarch64`)** at native speed via `ld-musl-aarch64.so.1` with no root, X11 server or `proot` needed:
- **Built-in 3D presets (`preset`):**
  - `"voxel_coder_laptop"`: dark studio desk with star particles, beveled 3D laptop with individual keys, emissive screen synced to video/code, and an articulated **3D voxel** mascot with glowing eyes (`eye_expression`: `"normal"`, `"confident"`, `"squint"`, `"wide_shock"` and actions `"typing_bounce"`, `"retry_panic"`, `"look_screen_then_camera"` + white `glitch_dissolve_end` dissolve).
  - `"voxel_backrooms_loop"`: yellow *Backrooms*-style 3D maze with `retry() ↻` wallpaper, ceiling fluorescent lights, extruded 3D text (`wall_text`: `"ATTEMPT 44"`), a red `"CONTEXT"` bar, gray clones of failed attempts (`ghost_clones`) and a glowing `"break;"` portal (`break_door: true`).
  - `"studio_pedestal_3d"`: 3D showcase with 3-point studio lighting, extruded 3D text and `.glb` import.
  - `"custom_bpy"`: free execution of any Python `import bpy, bmesh` script (just like Blender MCP on desktop), with support for saving `.blend` and exporting `.glb` (`export_glb_path`).
- **Mandatory Visual Self-Verification Flow (Claude Fable style):**
  1. First call `blender_render_scene` with `render_mode: "preview_stills"` (takes ~3–6 seconds).
  2. Inspect the returned `.png` files using `read_file` to check framing, lighting and text.
  3. Launch the final render with `render_mode: "animation"` (uses `use_persistent_data` + `OPENIMAGEDENOISE` and encodes the `.mp4` via the `h264_mediacodec` GPU).

### 2. Crisp Code, Terminal and AI Chat Screens (`video_render_code_screen`)
- Modes: `"code_typing"` (syntax-highlighted editor, character correction and test banners), `"test_attempts"` (`$ run tests` + `✗ Attempt 31` + `Thinking...` storm), and `"chat_dialogue"` (animated AI-assistant-style bubbles).
- Use it as a standalone 2D clip or pass it in `screen_media_path` to project it onto the 3D laptop screen in Blender.

### 3. Character Voices, Timed Dialogue, SFX and Music (`audio_studio_generate`)
- **Character DSP effects (`voice_effect`):** `"cute_voxel_bot"` (cute/robotic voice with *formant/pitch shift*), `"backrooms_echo"`, `"deep_ai"`, `"radio_glitch"` or `"natural"`.
- **Multi-track script (`dialogue_lines`) and Procedural Effects (`sfx_events`):** `"mech_typing"`, `"error_buzz"`, `"white_glitch"`, `"portal_flash"`, `"success_chime"` and `"footsteps"`.
- **6 royalty-free music genres:** includes `"dark_synth_slowed"` (ideal for 3D/Backrooms animations), `"gemini_keynote"`, `"lofi_vlog"`, `"cinematic_epic"`, `"deep_tech_pulse"` and `"minimal_pad"`.

### 4. Universal Multi-Track Editing, Auto-Cut, Keynote and CapCut Bridge (`video_universal_edit`, `video_smart_autocut`, `video_keynote_trailer`, `capcut_export_draft`, `android_media_and_intent`)
- Combines multiple Blender 3D takes + 2D screens with transitions (`"fade"`, `"fadeblack"`, `"zoomin"`), synced subtitles (`"glass_pill"`, `"cinema_yellow"`, `"viral_pop"`), `master_audio.wav` audio, and instant #1 indexing in the Android Gallery or direct root-free injection into **CapCut Mobile**.
