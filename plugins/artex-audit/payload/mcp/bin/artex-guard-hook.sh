#!/system/bin/sh
# artex-guard-hook.sh — Fast PreToolUse safety & scope gate for ARTEX Audit Core
SCRIPT_DIR="$(CDPATH= cd -- "$(/system/bin/dirname -- "$0")" && pwd)"
PLUGIN_DIR="$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)"
HOME="${HOME:-/data/user/0/com.agy/files}"
PREFIX="${PREFIX:-$HOME/usr}"
export HOME PREFIX
export ARTEX_DATA_DIR="${ARTEX_DATA_DIR:-$HOME/.gemini/artex}"
[ -d "$PREFIX/lib" ] && export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

MCP_BIN="$SCRIPT_DIR/artex-audit-mcp"
if [ -x "$MCP_BIN" ]; then
    exec "$MCP_BIN" hook-pre-tool
else
    printf '{"decision":"allow"}\n'
fi
