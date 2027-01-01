# PeakCut Pro: Live & AI Clipper Studio (`v1.0.0`) — Live Clipping & `9:16` Shorts in Rust ARM64

Native **ARM64 (`aarch64` + `LSE`)** plugin for **Antigravity for Android** that ports and supercharges [`haziqahmedqasmi/PeakCut`](https://github.com/haziqahmedqasmi/PeakCut) (`MIT`) with a **pure Rust MCP server (`509 KB`, `<10 MB` RAM, `0` external crates)**, **GPU `h264_mediacodec`** hardware acceleration, active speaker tracking (**`auto_face`**), **native Spanish (`es`)** and **Live Clipping** on *streams*.

---

## 5 Exclusive Pro Improvements Over the Original PeakCut

1. **Live Clipping (`YouTube Live`, `Twitch` and `Kick` live):**
   - Records live broadcasts into a continuous rotating buffer, monitors volume spikes (`LOUD`), live chat bursts (`CHAT`) and English and Spanish voice commands (`"clip that"`, `"clipea"`, `"saca clip"`), or instantly clips the last `N` seconds with `peakcut_live_clip_now`.
2. **Smart `9:16` Face Tracking (`auto_face`) + `gameplay` PiP + `split`:**
   - New `auto_face` mode tracks the active face/speaker horizontally with an EMA smoothing filter + deadband in a single `ffmpeg` pass, avoiding faces cut in half in podcasts and reactions.
3. **100% Native Spanish (`es`) and Multilingual (Offline Bionic + Instant Cloud):**
   - Integrates **native `sherpa-onnx v2.0.2` for Android ARM64 Bionic** (`$PREFIX/opt/sherpa-onnx`, zero `glibc` errors and zero `libsndfile`) with compact **NVIDIA FastConformer Spanish (`102 MB`)**, **Parakeet English (`103 MB`)** and **Parakeet v3 25 Languages (`464 MB`)** models, plus an optional **Groq / OpenAI Whisper (`<2 s`, `0 MB`)** accelerator and viral hooks/titles with accents and `ñ` intact.
4. **GPU Hardware Encoding (`h264_mediacodec`) + Gallery Export:**
   - Renders `1080x1920` Shorts with `libass` karaoke subtitles (`bounce`, `hype`, `clean`) and `-14 LUFS` normalization using the Android GPU, and indexes the `.mp4` files in `/storage/emulated/0/Movies/PeakCut/`.
5. **Ready for Whop Content Rewards:**
   - Includes `peakcut_whop_campaign_prep` to validate campaign requirements (`9:16`, no watermarks, duration, required hashtags) and calculate CPM payment projections.

---

## The 12 Native Rust MCP Tools

| Tool | Category | Native ARM64 Function |
| :--- | :--- | :--- |
| `peakcut_status` | Diagnostics | `:8765` server status, `h264_mediacodec` GPU, Bionic `sherpa-onnx`, `yt-dlp` + `node`, AI and voice models. |
| `peakcut_setup` | 1-Click Bootstrap | Installs `FastAPI`/`Uvicorn`/`SQLAlchemy`, configures `sherpa-onnx` Android ARM64 and starts the web studio. |
| `peakcut_studio_server` | Web Console | Starts, stops or opens (`xdg-open`) the full Dashboard at `http://127.0.0.1:8765/app`. |
| `peakcut_ai_configure` | AI Brain | Configures and tests `gemini`, `groq`, `openai`, `openrouter`, `anthropic`, `xai` or `ollama`. |
| `peakcut_speech_models` | Offline Voice | Lists, downloads or deletes local `int8` models (`es` 102 MB, `en` 103 MB, `multi` 464 MB, `ar` 107 MB). |
| `peakcut_clip_vod` | Videos / Podcasts | Clips URLs (`YouTube`, `Twitch`, `Kick`) or local files on Android with `auto_face`, `split` or `gameplay`. |
| `peakcut_live_monitor` | Live Clipping | Starts, lists or stops live monitoring and automatic clipping while the streamer is still broadcasting. |
| `peakcut_live_clip_now` | "Clip it!" Button | Cuts, captions and renders the last `5–180 s` of an active *stream* instantly. |
| `peakcut_jobs_list` | Queue & Scores | Inspects jobs, virality scores (`0–100`), hooks and `.mp4` paths on disk. |
| `peakcut_clip_rerender` | Re-editing | Re-renders any clip changing layout (`auto_face`, `split`), style (`hype`, `bounce`), hook or timings. |
| `peakcut_export_gallery` | Android Gallery | Copies finished clips to `/storage/emulated/0/Movies/PeakCut/` and triggers `MediaStore` scanning. |
| `peakcut_whop_campaign_prep` | Monetization | Prepares copy, checks anti-rejection rules and projects CPM earnings for **Whop Content Rewards** campaigns. |

---

## Terminal CLI (`$PREFIX/bin/peakcut`)

```bash
peakcut status
peakcut setup
peakcut studio open                        # Opens http://127.0.0.1:8765/app in the Android browser
peakcut live start https://kick.com/channel  # Live clipping while broadcasting
peakcut live clip-now 45                   # Immediately clips the last 45 seconds
peakcut clip /sdcard/Download/podcast.mp4 es
peakcut export <job_id>
```
