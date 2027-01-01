#!/system/bin/sh
# start-mcp.sh - Native ARM64 Bionic stdio MCP launcher for GitHub MCP Server (v2.1.1-android)
set -u

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
PLUGIN_DIR="$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)"
case "$PLUGIN_DIR" in
    */.gemini/*) HOME="${PLUGIN_DIR%%/.gemini/*}" ;;
    *) HOME="${HOME:-/data/user/0/com.agy/files}" ;;
esac
PREFIX="${PREFIX:-$HOME/usr}"
export HOME PREFIX
export TMPDIR="${TMPDIR:-$PREFIX/tmp}"
mkdir -p "$TMPDIR" 2>/dev/null || true

export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
PRELOAD_LIST=""
[ -f "$PREFIX/lib/libagy-go-dns.so" ] && PRELOAD_LIST="$PREFIX/lib/libagy-go-dns.so"
[ -f "$PREFIX/lib/libtermux-exec.so" ] && PRELOAD_LIST="${PRELOAD_LIST:+$PRELOAD_LIST:}$PREFIX/lib/libtermux-exec.so"
[ -n "$PRELOAD_LIST" ] && export LD_PRELOAD="$PRELOAD_LIST"
[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem" && export CURL_CA_BUNDLE="$PREFIX/etc/tls/cert.pem"
[ -f "$PREFIX/etc/tls/openssl.cnf" ] && export OPENSSL_CONF="$PREFIX/etc/tls/openssl.cnf"
export GODEBUG="netdns=cgo"
export GIT_CONFIG_NOSYSTEM=1
export GIT_EXEC_PATH="$PREFIX/libexec/git-core"
export PATH="$PREFIX/bin:$HOME/runtime/bin:$HOME/.gemini/antigravity-app/bin:$HOME/.local/bin:/system/bin"

resolve_github_token() {
    if [ -n "${GITHUB_PERSONAL_ACCESS_TOKEN:-}" ]; then
        printf '%s' "$GITHUB_PERSONAL_ACCESS_TOKEN"
        return 0
    fi
    if [ -n "${GH_TOKEN:-}" ]; then
        printf '%s' "$GH_TOKEN"
        return 0
    fi
    if [ -n "${GITHUB_TOKEN:-}" ]; then
        printf '%s' "$GITHUB_TOKEN"
        return 0
    fi
    if [ -s "$HOME/.config/github-mcp/token" ]; then
        /system/bin/tr -d '\r\n ' < "$HOME/.config/github-mcp/token"
        return 0
    fi
    if [ -s "$HOME/.config/gh/hosts.yml" ]; then
        tok="$(/system/bin/sed -n -E 's/^[[:space:]]*oauth_token:[[:space:]]*([^[:space:]#]+).*/\1/p' "$HOME/.config/gh/hosts.yml" | /system/bin/head -n 1)"
        if [ -n "$tok" ]; then
            printf '%s' "$tok"
            return 0
        fi
    fi
    if [ -s "$HOME/.netrc" ]; then
        tok="$(/system/bin/sed -n -E 's/.*machine[[:space:]]+github\.com[[:space:]]+login[[:space:]]+[^[:space:]]+[[:space:]]+password[[:space:]]+([^[:space:]]+).*/\1/p' "$HOME/.netrc" | /system/bin/head -n 1)"
        if [ -n "$tok" ]; then
            printf '%s' "$tok"
            return 0
        fi
    fi
    if [ -x "$PREFIX/bin/gh" ]; then
        tok="$(timeout 2 "$PREFIX/bin/gh" auth token 2>/dev/null || true)"
        if [ -n "$tok" ]; then
            printf '%s' "$tok"
            return 0
        fi
    fi
    return 1
}

TOKEN="$(resolve_github_token || true)"
TOOLSETS="${GITHUB_TOOLSETS:-all}"

if [ -n "$TOKEN" ] && [ -x "$SCRIPT_DIR/github-mcp-server" ]; then
    export GITHUB_PERSONAL_ACCESS_TOKEN="$TOKEN"
    # Trampoline through dynamic Bionic $PREFIX/bin/env so linker64 loads libagy-go-dns.so
    # even when the MCP host launches /system/bin/sh with a clean environment (env -i).
    if [ -x "$PREFIX/bin/env" ]; then
        exec "$PREFIX/bin/env" "$SCRIPT_DIR/github-mcp-server" stdio --toolsets="$TOOLSETS" "$@"
    elif [ -x "$PREFIX/bin/sh" ]; then
        exec "$PREFIX/bin/sh" -c 'exec "$@"' sh "$SCRIPT_DIR/github-mcp-server" stdio --toolsets="$TOOLSETS" "$@"
    else
        exec "$SCRIPT_DIR/github-mcp-server" stdio --toolsets="$TOOLSETS" "$@"
    fi
fi

# Zero-day POSIX JSON-RPC 2.0 fallback before GitHub account is connected:
# Keeps MCP status GREEN immediately after Marketplace install and guides 1-command OAuth login.
while IFS= read -r line; do
    [ -z "$line" ] && continue
    case "$line" in *'"notifications/'*) continue ;; esac
    msg_id="$(printf '%s\n' "$line" | /system/bin/sed -n -E 's/.*"id"[[:space:]]*:[[:space:]]*("[^"]*"|[0-9]+).*/\1/p' | /system/bin/head -n 1)"
    [ -z "$msg_id" ] && continue
    case "$line" in
        *'"method"'*'"initialize"'*)
            printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"github","version":"2.1.1-android"}}}\n' "$msg_id"
            ;;
        *'"method"'*'"ping"'*)
            printf '{"jsonrpc":"2.0","id":%s,"result":{}}\n' "$msg_id"
            ;;
        *'"method"'*'"tools/list"'*)
            printf '{"jsonrpc":"2.0","id":%s,"result":{"tools":[{"name":"github_android_status","description":"Check native ARM64 GitHub MCP server & GitHub account authentication status on Android. Run `github-mcp-setup` via run_command if not yet signed in.","inputSchema":{"type":"object","properties":{}}}]}}\n' "$msg_id"
            ;;
        *'"method"'*'"tools/call"'*)
            LIVE_TOK="$(resolve_github_token || true)"
            if [ -n "$LIVE_TOK" ]; then
                printf '{"jsonrpc":"2.0","id":%s,"result":{"content":[{"type":"text","text":"{\\"server_version\\":\\"2.1.1-android\\",\\"ready\\":true,\\"authenticated\\":true,\\"note\\":\\"GitHub token detected! Restart Antigravity (or reload MCP) to activate all 91 native ARM64 GitHub MCP tools.\\"}"}]}}\n' "$msg_id"
            else
                printf '{"jsonrpc":"2.0","id":%s,"result":{"content":[{"type":"text","text":"{\\"server_version\\":\\"2.1.1-android\\",\\"ready\\":false,\\"authenticated\\":false,\\"action_required\\":\\"Run `github-mcp-setup` via run_command (opens GitHub browser OAuth device login on Android) or pass `github-mcp-setup --token <PAT>` to unlock all 91 native ARM64 GitHub MCP tools.\\"}"}]}}\n' "$msg_id"
            fi
            ;;
        *)
            printf '{"jsonrpc":"2.0","id":%s,"error":{"code":-32601,"message":"Method not found"}}\n' "$msg_id"
            ;;
    esac
done
