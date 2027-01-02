# DeepSeek Harness Android Plugins

Native **ARM64 / Bionic** Android plugins converted into **DeepSeek Harness (DSH)** bundles, based on the [Antigravity Android plugin catalog](https://github.com/Yhoanes/antigravity-android-plugins) by Yhoanes.

Each plugin ships as a DSH bundle that:

- registers the plugin's agent skills through a Host plugin (`index.js` → `ctx.skills.register(...)`),
- starts the plugin's native ARM64 MCP server(s) through `@deepseek-ai/dsh-mcp-client` with `toolLoading: on-demand`, so hundreds of tools stay out of the prompt until needed,
- carries its own payload (`payload/`), icon, title/description, and README, so the bundle is self-contained and portable.

**17 ported plugins · 1 original plugin · 79 skills · 17 MCP servers**

Plugins in the market index are tagged by origin:

| Category / label | Meaning | Author |
| :--- | :--- | :--- |
| **Ported from Antigravity** (`ported`) | Converted from Yhoanes' Antigravity Android catalog | Yhoanes (original) · ported by Supremejerry3622 |
| **Original — by Supremejerry3622** (`original`) | Written and maintained by Supremejerry3622 | Supremejerry3622 |

In **Plugins → Discover**, these appear as category pills, filter labels and tags on each card.

---

## Install

### Option A — add this repository as a plugin index

In DSH, open **Plugins → Discover**, add this index source:

```text
https://raw.githubusercontent.com/Supremejerry3622/Deepseek-Harness-Android-plugins/main/index.json
```

Then install any plugin from the Discover tab.

### Option B — install a single bundle from the command line

```sh
dsh plugin --profile web add "git+https://github.com/Supremejerry3622/Deepseek-Harness-Android-plugins.git#<commit>&path:/plugins/agy-office-studio"
```

Or install from the local checkout with `plugin_manager` `install_bundle` / **Plugins → Add plugin** by pointing at a `plugins/<name>` directory.

### Option C — clone and link

```sh
git clone https://github.com/Supremejerry3622/Deepseek-Harness-Android-plugins.git
# then, in DSH: Plugins → Add plugin → choose plugins/<name>
```

Restart DSH after installing (the profile applies new bundles at startup unless HMR is enabled).

---

## Plugin catalog

| # | Plugin | Version | Skills | MCP server(s) | What it does |
| :-: | :--- | :---: | :---: | :--- | :--- |
| 1 | **AGY Video Studio 3D** | `3.0.2` | 2 | `agy-video-studio` | 18 Rust MCP tools + headless Blender 5.0, 48 kHz audio DSP, GPU `h264_mediacodec` video, CapCut bridge |
| 2 | **PeakCut Pro: Live & AI Clipper** | `1.0.0` | 1 | `peakcut` | 12 Rust MCP tools, live-stream clipping, 9:16 face tracking, offline `sherpa-onnx` captions |
| 3 | **AGY Device Hub (Rescue Bridge)** | `1.0.0` | 1 | `agy-device-hub` | 14 Rust MCP tools for cross-device PC/Android/USB-serial diagnostics and rescue |
| 4 | **Remotion Studio Android** | `1.0.1` | 1 | `agy-remotion` | 10 Rust MCP tools + ported Remotion 4.0 engine, React/TypeScript video at 60 FPS |
| 5 | **Craft Anything + Ghidra** | `0.5.0` | 3 | `craft-anything` | 335 Rust MCP tools for binary/firmware analysis + native ARM64 Ghidra 12.1.4 |
| 6 | **CLI-Anything Studio & Hub** | `1.0.0` | 2 | `cli-anything` | 10 Rust MCP tools, 103+ agent-native CLIs, capability matrices, harness scaffolder |
| 7 | **ARTEX Audit Core & Dual-Graph** | `1.0.0` | 1 | `artex-audit` | 12 Rust MCP tools, SQLite WAL Dual-Graph audit engine, scope/safety guard |
| 8 | **ARTEX API & Surface Recon** | `1.0.0` | 2 | `artex-recon` | 6 Rust MCP tools, JS bundle harvester, SPA route map, shadow-API diff |
| 9 | **ARTEX Blue-Team Defense** | `1.0.0` | 1 | `artex-defense` | 6 Rust MCP tools, Sigma/Suricata evaluation, MISP IoCs, MITRE ATT&CK mapping |
| 10 | **Unity Studio Android** | `1.0.0` | 1 | `unity-android` | 13 Rust MCP tools + ported `unity-cli`, Unity 6.3 LTS projects, `$0` Cloud CI |
| 11 | **Game Studio 2D/3D** | `2.0.0` | 3 | `game-studio` | 16 Rust MCP tools, Godot 4.7 Vulkan, GDExtension, local signed APK builds |
| 12 | **GitHub (Local ARM64 MCP)** | `2.1.2-android` | 1 | `github` | 91 native GitHub MCP tools + Bionic `git`/`gh` OAuth bridge |
| 13 | **Chrome DevTools (Android)** | `2.0.0-android` | 6 | `chrome-devtools`, `live-browser` | Headless ARM64 Chromium MCP + interactive Live Browser panel |
| 14 | **Android CLI (On-Device)** | `1.0.16625374-android` | 3 | — | On-device `android` CLI bridge + official Android/Compose skills |
| 15 | **Science** | `1.3.2-android` | 48 | — | 48 official Science skills (AlphaFold, PubMed, ChEMBL, RDKit, genomics…) |
| 16 | **AGY ADB Bridge** | `1.0.1` | 1 | `agy-adb-bridge` | 7 Rust MCP tools, persistent `uid=2000(shell)` ADB bridge without Shizuku |
| 17 | **AGY Office Studio** | `1.0.0` | 1 | `agy-office-studio` | 12 Rust MCP tools, native Word/Excel/PowerPoint/PDF with APA 7 & academic templates |
| 18 | **Bloodshot Film Studio** (original) | `1.0.0` | 1 | `bloodshot` | Official Bloodshot skill + 10 Node MCP tools for the Blood-language film studio: catalog, verify, stills, render, QA, bundled docs |

> **Bloodshot Film Studio** also lives in its own repository: [Supremejerry3622/Android-Mobile-Harnesses-Bloodshot-Plugin](https://github.com/Supremejerry3622/Android-Mobile-Harnesses-Bloodshot-Plugin), installable directly as a DSH bundle. It runs on-device on Android ARM64 (see the [on-device runtime guide](https://github.com/Supremejerry3622/Android-Mobile-Harnesses-Bloodshot-Plugin/blob/main/docs/android-arm64.md)).

---

## Optional toolchains

The MCP servers start immediately after install. Heavy runtimes stay optional, exactly as in the original catalog:

| Plugin | One-time setup command |
| :--- | :--- |
| AGY Video Studio 3D | `agy-video-setup` (and `agy-blender-setup` for 3D) |
| Craft Anything + Ghidra | `craft-ghidra-setup` |
| Game Studio 2D/3D | `agy-game-studio setup` |
| GitHub | `github-mcp-setup` |
| Chrome DevTools | `pkg update && pkg install nodejs chromium` |
| Unity Studio Android | `agy-unity setup && unity auth login` |
| Remotion Studio Android | `agy-remotion-setup` |
| CLI-Anything Studio & Hub | `cli-anything setup` |
| PeakCut Pro | `peakcut setup` |
| AGY Device Hub | `agy-hub-setup` |
| AGY ADB Bridge | `agy-adb setup && agy-adb pair <6-digits>` |
| AGY Office Studio | none (works fully offline) |
| Bloodshot Film Studio | `bloodshot-setup` (references work offline; on-device Android ARM64 runtime supported — see the [guide](https://github.com/Supremejerry3622/Android-Mobile-Harnesses-Bloodshot-Plugin/blob/main/docs/android-arm64.md)) |

---

## Repository layout

```text
.
├── index.json                 # DSH plugin market index (format 1)
└── plugins/
    └── <plugin>/
        ├── package.json       # DSH bundle manifest
        ├── cordis.patch.yml   # registers skills + MCP server(s)
        ├── index.js           # Host plugin (skill registration)
        ├── skills.json        # skill catalog (name, description, body)
        ├── locale/en.json     # title + description
        ├── icon.svg / icon.png
        ├── README.md          # original plugin documentation
        └── payload/           # native ARM64 binaries, scripts, assets
```

### How paths resolve

Each bundle's MCP launcher path is resolved at runtime from the installed bundle directory, not hard-coded:

```yaml
args:
  - !!js "process.getBuiltinModule('node:path').join(process.getBuiltinModule('node:path').dirname(process.getBuiltinModule('node:module').createRequire(baseUrl).resolve('@local/antigravity-<plugin>/package.json')), 'payload', 'mcp/bin/start-mcp.sh')"
```

So the same bundle works wherever it is installed.

---

## Adding a plugin

Original plugins are tagged automatically. Create `plugins/<slug>/` as a normal DSH bundle and either name the package `@supremejerry3622/<slug>` or set `"author": "Supremejerry3622"` in `package.json`. A `"metadata": { "origin": "original" }` field works too if you want to keep the package name. Anything else is treated as ported from Antigravity.

Then commit the plugin and regenerate `index.json` with the index generator (review/gen-index.mjs) pointing at the new commit, commit the updated index, and push. The generator keeps ported plugins in their curated order, appends new original plugins alphabetically, and fills in `author`, `metadata.category` and `metadata.labels` for the market index. Ported bundles use the `@local/antigravity-<name>` prefix; `@supremejerry3622/<slug>` keeps new package names unique.

---

## Credits

Original plugins, native binaries, and skills: [Yhoanes / antigravity-android-plugins](https://github.com/Yhoanes/antigravity-android-plugins). Converted to DeepSeek Harness bundles.
