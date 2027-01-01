# GitHub (`v2.1.1-android`) — Native ARM64 MCP Server + Git/OAuth Bridge for Android

Official native **ARM64 (`aarch64`)** plugin for **Antigravity for Android** that runs the official **`github-mcp-server` (`v2.1.0`) engine locally with its 91 MCP tools** with no Docker required, plus automatic session detection (`gh` / `.netrc` / PAT) and Bionic patches for `git` and `gh`.

---

## Why this native Android plugin?

On desktop, local GitHub integration usually requires **Docker** (`ghcr.io/github/github-mcp-server`), which cannot run on Android phones without root. This **`Built for Android`** edition includes:

| Component | Description |
| :--- | :--- |
| **`github-mcp-server` (`v2.1.0` ARM64)** | Native `aarch64` binary with **21 toolsets enabled (91 MCP tools)**: Repositories, Branches, Commits, Pull Requests, Code Review, Issues, GitHub Actions CI/CD, Dependabot, Code Security, Discussions, Gists and Projects. |
| **Credential Auto-Detection (`<2 ms`)** | `start-mcp.sh` automatically detects your existing session in `~/.config/gh/hosts.yml`, `~/.netrc`, `~/.config/github-mcp/token` or the `GITHUB_PERSONAL_ACCESS_TOKEN` / `GH_TOKEN` variables. |
| **`github-mcp-setup` (1 Command)** | Installs `git` + `gh` if missing, opens OAuth login (`https://github.com/login/device`) directly in the Android browser via `xdg-open` and configures `GODEBUG=netdns=cgo`, `GIT_EXEC_PATH` and `~/.netrc` (`0600`) so `git push` never fails because of `/bin/sh` or DNS. |
| **Always-Green Zero-Day Mode** | If you install it on a new phone without a linked account, the MCP server starts green in `<1s` and guides login with `github_android_status`. |

---

## Quick Activation

1. Install it with one tap from **Customizations &rarr; Marketplace &rarr; Built for Android &rarr; GitHub**.
2. If you already signed in with `gh` on the device, **all 91 tools are active instantly**.
3. If you have not linked your GitHub account yet, run once:

```bash
github-mcp-setup
```
