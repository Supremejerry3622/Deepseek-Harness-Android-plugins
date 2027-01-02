# Bloodshot Film Studio v1.0.0 — DSH Plugin

**Bloodshot** is a code-first film studio written in the [Blood](https://github.com/anomalyco/blood) programming language: a film is `t_ns -> Frame`, and every frame renders deterministically. This plugin packages the official Bloodshot agent skill, references, docs and examples, plus a Node MCP server that drives the Bloodshot CLI.

---

## CLI

The plugin installs a `bloodshot` command in `$PREFIX/bin` (and `bloodshot-setup`). It works offline for bundled content and forwards upstream commands to the real Bloodshot CLI when one is available:

```sh
bloodshot help
bloodshot status
bloodshot reference list
bloodshot reference camera.md
bloodshot examples
bloodshot version
# forwarded to the real Bloodshot CLI:
bloodshot catalog "Scene3D.diffuser" --limit 3 --json
bloodshot verify copper_relay
```

The wrapper is created by `payload/install-plugin.sh` and self-healed by `start-mcp.sh` on every MCP start.

## What's inside

- **Official skill** — `skills/bloodshot/SKILL.md` and its 19 references (camera, lighting, materials, geometry, simulation, sound, rendering, QA, …), 3 `.blood` examples and the `shot` script.
- **Bundled docs** — the upstream `docs/` folder (setup, editing, films, glossary, …) for offline reading.
- **Node MCP server** — 10 tools that wrap the Bloodshot CLI and read the bundled references without any native binary.
- **Zero native dependencies** — the server runs on the Node.js already present in the DSH runtime, so it starts immediately on Android ARM64.

---

## The 10 MCP Tools

| Tool | What it does |
| :--- | :--- |
| `bloodshot_status` | Detects the CLI (standalone binary or checkout launcher), project root, platform and bundled content. |
| `bloodshot_catalog` | Search the API catalog (`bloodshot catalog <query> --json`). |
| `bloodshot_list` | List runnable films (`bloodshot list [folder] --names`). |
| `bloodshot_probe` | Dump live engine limits and env vars (`bloodshot probe --json`). |
| `bloodshot_verify` | Build and verify a film on the CPU (`bloodshot verify <film>`). |
| `bloodshot_render` | Render a film to a movie (`bloodshot render <film> [out.mp4]`). |
| `bloodshot_still` | Render still frames from a built film (`--stills <dir> --at <frames>`). |
| `bloodshot_qa` | Run QA on a movie, audio or frames (`bloodshot qa …`). |
| `bloodshot_run` | Run any other subcommand (`setup`, `check`, `build`, `sheet`, `image`, …). |
| `bloodshot_reference` | List or read the bundled references, examples, docs and scripts offline. |

---

## Running the CLI

The Bloodshot standalone CLI is published for **macOS arm64** and **Linux x86_64** only:

```sh
curl -fsSL https://anoma.ly/release/bloodshot/cli/stable/install | sh
```

The MCP server resolves the CLI in this order:

1. `BLOODSHOT_BIN` (a binary or launcher script),
2. `bloodshot` on `PATH`,
3. `~/.local/bin/bloodshot` and `$PREFIX/bin/bloodshot`,
4. `scripts/bloodshot` in the current directory or `BLOODSHOT_PROJECT` (a source checkout).

On Android ARM64 the plugin uses an on-device `bloodshot-cli` launcher (isolated glibc runtime + Blood ARM64 compiler) when installed, so `verify`, `build`, `still` and `render` run directly on the device. Without it, `bloodshot_reference` still works offline. `bloodshot-setup` prints the current detection result and options.

---

## Skills-only usage

Even without a CLI, the `bloodshot` skill is registered and can author films, and `bloodshot_reference` serves every reference, example and doc from `payload/`. When a CLI becomes available (on a host or through `BLOODSHOT_BIN`), the same tools switch to running real builds, stills and renders.

---

## Credits

Bloodshot and its official skill/docs: [anomalyco/bloodshot](https://github.com/anomalyco/bloodshot) (MIT). DSH bundle by Supremejerry3622.
