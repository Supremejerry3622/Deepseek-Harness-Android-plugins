#!/system/bin/sh
# start-mcp.sh — Silent Bionic-safe stdio MCP launcher for CLI-Anything Studio & Hub (Native Rust ARM64)
set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(/system/bin/dirname -- "$0")" && pwd)"
PLUGIN_DIR="$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)"

if [ -z "${HOME:-}" ]; then
    case "$PLUGIN_DIR" in
        */.gemini/*) HOME="${PLUGIN_DIR%%/.gemini/*}" ;;
        *) HOME="/data/user/0/com.agy/files" ;;
    esac
fi
PREFIX="${PREFIX:-$HOME/usr}"

export HOME PREFIX
export TMPDIR="${TMPDIR:-$PREFIX/tmp}"
/system/bin/mkdir -p "$TMPDIR" "$PREFIX/bin" "$HOME/.cli-hub" "$HOME/.gemini/config/skills" 2>/dev/null || true

MCP_BIN="$SCRIPT_DIR/cli-anything-mcp"
[ -x "$MCP_BIN" ] || /system/bin/chmod 0755 "$MCP_BIN" "$PLUGIN_DIR/install-plugin.sh" 2>/dev/null || true

[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem" && export CURL_CA_BUNDLE="$PREFIX/etc/tls/cert.pem"
[ -d "$PREFIX/libexec/git-core" ] && export GIT_EXEC_PATH="$PREFIX/libexec/git-core"
export GIT_CONFIG_NOSYSTEM=1
export GODEBUG="netdns=cgo"

if [ -f "$PREFIX/lib/libandroid-support.so" ]; then
    export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    export PATH="$PREFIX/bin:$HOME/runtime/bin:/system/bin"
else
    export PATH="/system/bin:$HOME/runtime/bin:$PREFIX/bin"
fi

exec "$MCP_BIN" "$@"
