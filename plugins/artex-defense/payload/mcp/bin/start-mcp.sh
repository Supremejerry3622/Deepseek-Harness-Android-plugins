#!/system/bin/sh
# start-mcp.sh — Silent Bionic-safe stdio MCP launcher for ARTEX Blue-Team Defense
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
export PATH="$PREFIX/bin:$HOME/runtime/bin:/system/bin"

MCP_BIN="$SCRIPT_DIR/artex-defense-mcp"
[ -x "$MCP_BIN" ] || /system/bin/chmod 0755 "$MCP_BIN" 2>/dev/null || true

exec "$MCP_BIN" "$@"
