#!/system/bin/sh
# start-mcp.sh — Silent Bionic-safe stdio MCP launcher for ARTEX Audit Core (Rust ARM64 + SQLite)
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
export ARTEX_DATA_DIR="${ARTEX_DATA_DIR:-$HOME/.gemini/artex}"
/system/bin/mkdir -p "$TMPDIR" "$ARTEX_DATA_DIR" 2>/dev/null || true

MCP_BIN="$SCRIPT_DIR/artex-audit-mcp"
[ -x "$MCP_BIN" ] || /system/bin/chmod 0755 "$MCP_BIN" "$SCRIPT_DIR/artex-guard-hook.sh" 2>/dev/null || true

if [ -f "$PREFIX/lib/libsqlite3.so" ]; then
    export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    export PATH="$PREFIX/bin:$HOME/runtime/bin:/system/bin"
else
    export PATH="/system/bin:$HOME/runtime/bin:$PREFIX/bin"
fi

exec "$MCP_BIN" "$@"
