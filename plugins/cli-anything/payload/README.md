# CLI-Anything Studio & Hub (`v1.0.0`) — Agent-Native CLI Engine & CLI-Hub in Rust ARM64

Native **ARM64 (`aarch64` + `LSE`)** plugin for **Antigravity for Android** that ports the full architecture of [`HKUDS/CLI-Anything`](https://github.com/HKUDS/CLI-Anything) (`MIT`) and **`cli-anything-hub v0.4.1`** into an ultra-fast MCP server in **pure Rust (`614 KB`, `<10 MB` RAM, `0` external crates)**.

It turns any repository, library or application into a **deterministic command-line interface for AI agents** (with persistent state, `fcntl` locking, `undo/redo`, `--dry-run`, interactive `ReplSkin` mode and `--json` output) and connects you to the live catalog of **100+ agent-native CLIs and 5 Capability Matrices**.

---

## Exclusive Advantages on Antigravity Android ARM64

1. **Streaming install in `<3s` (without cloning `100+ MB`):**
   - Instead of cloning the whole `HKUDS/CLI-Anything` monorepo with `pip install git+https://...`, `cli_anything_hub_install` streams only the `<app>/agent-harness` subdirectory and its `SKILL.md`, runs **`agy-fix-paths`** to fix Bionic *shebangs* in `$PREFIX/bin` and syncs the `SKILL.md` automatically into `~/.gemini/config/skills/`.
2. **Smart Android Compatibility Traffic Light (`android_tier`):**
   - Automatically classifies the 100+ CLI-Hub tools into `native_ready` (100% native on Android ARM64), `remote_api` (REST/API clients for `n8n`, `dify`, `ollama`, `comfyui`, `jumpserver`) and `desktop_gui` (Python project manipulation with a clear warning when final rendering requires a desktop app), detecting synergies with your native Rust plugins (`agy-video-studio`, `game-studio`, `unity-android`, `github`).
3. **PEP 420 Generator + Official `52/52` Validator in `<15 ms`:**
   - Scans any local source code or GitHub repo (`cli_anything_analyze_target`), generates the complete `cli_anything.<software>` package (`cli_anything_scaffold`) compatible with Android `/sdcard` storage (`noexec`-safe) and audits the **52 official `HARNESS.md` rules** in pure Rust (`cli_anything_validate`).

---

## The 10 Native Rust MCP Tools

| Tool | Category | Native ARM64 Function |
| :--- | :--- | :--- |
| `cli_anything_status` | Diagnostics | Rust engine status, Python 3, `click`/`pytest`, `cli-hub`, local caches, installed CLIs and synced skills. |
| `cli_anything_setup` | 1-Click Bootstrap | Installs `click`, `requests`, `pytest`, `prompt_toolkit` and the embedded `cli-anything-hub v0.4.1` + `agy-fix-paths`, and preloads the registry. |
| `cli_anything_hub_search` | `103+` Catalog | Instant Rust search over the 79 HKUDS harnesses + 24 public CLIs with `android_tier` filtering. |
| `cli_anything_hub_install` | Package Manager | Installs, updates or removes CLIs in `<3s` via streaming tarball + `agy-fix-paths` + `SKILL.md` auto-sync. |
| `cli_anything_matrix` | Workflow Matrices | Explores the 5 Matrices (`video-creation`, `image-design`, `knowledge-research`, etc.), searches capabilities (`can`), runs `preflight` and syncs its `SKILL.md`. |
| `cli_anything_analyze_target` | `HARNESS` Phase 0–1 | Clones or scans a repository detecting languages, CLI/API/GUI frameworks, state formats and `undo` patterns. |
| `cli_anything_scaffold` | `HARNESS` Phase 2–3 | Generates a complete PEP 420 `cli_anything.<software>` package (`Click` + `ReplSkin` + `fcntl` `Session` + tests), installs it with `-e` and runs `agy-fix-paths`. |
| `cli_anything_validate` | `HARNESS` Phase 4–6 | Audits the **52 official checks** across 8 categories in `<15ms`, optionally runs `pytest -v` and updates `TEST.md`. |
| `cli_anything_skill_sync` | `HARNESS` Phase 6.5–7 | Extracts AST metadata with `skill_generator.py`, generates `SKILL.md` and manages skills synced into Antigravity. |
| `cli_anything_exec` | JSON Executor | Runs any installed `cli-anything-<app>` deterministically, injecting `--json` and Bionic variables. |

---

## Terminal CLI (`$PREFIX/bin/cli-anything` & `$PREFIX/bin/cli-hub`)

```bash
cli-anything status
cli-anything setup
cli-anything search diagram
cli-anything install mermaid
cli-anything scaffold my-workflow
cli-anything validate /storage/emulated/0/Documents/CLI-Anything/my-workflow/agent-harness --pytest
```
