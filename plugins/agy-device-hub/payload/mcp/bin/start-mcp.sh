#!/system/bin/sh
# start-mcp.sh - Silent stdio launcher for AGY Device Hub (Native Rust ARM64).
# Uses explicit /system/bin utilities and delegates wrapper self-healing to Rust.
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
export ANDROID_USER_HOME="$HOME/.android"
export TMPDIR="${TMPDIR:-$PREFIX/tmp}"

/system/bin/mkdir -p "$TMPDIR" "$TMPDIR/agy-hub-mux" "$TMPDIR/agy-hub-captures" "$ANDROID_USER_HOME" "$HOME/.ssh" "$PREFIX/bin" 2>/dev/null || true
/system/bin/chmod 700 "$ANDROID_USER_HOME" "$HOME/.ssh" "$TMPDIR/agy-hub-mux" 2>/dev/null || true
/system/bin/rm -f "$PREFIX/bin"/.agy-hub.*.tmp "$PREFIX/bin"/.agy-hub-setup.*.tmp 2>/dev/null || true

MCP_BIN="$SCRIPT_DIR/agy-device-hub-mcp"
[ -x "$MCP_BIN" ] || /system/bin/chmod 0755 "$MCP_BIN" "$SCRIPT_DIR/agy-hub-setup" "$PLUGIN_DIR/install-plugin.sh" 2>/dev/null || true

[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem" && export CURL_CA_BUNDLE="$PREFIX/etc/tls/cert.pem"

# Only prepend $PREFIX/bin + LD_LIBRARY_PATH/LD_PRELOAD when $PREFIX bootstrap is ready.
# Never touch $HOME/runtime/bin.
if [ -f "$PREFIX/lib/libandroid-support.so" ]; then
    export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    PRELOAD_LIST=""
    [ -f "$PREFIX/lib/libagy-go-dns.so" ] && PRELOAD_LIST="$PREFIX/lib/libagy-go-dns.so"
    [ -f "$PREFIX/lib/libtermux-exec.so" ] && PRELOAD_LIST="${PRELOAD_LIST:+$PRELOAD_LIST:}$PREFIX/lib/libtermux-exec.so"
    [ -n "$PRELOAD_LIST" ] && export LD_PRELOAD="$PRELOAD_LIST"
    export PATH="$PREFIX/bin:$HOME/runtime/bin:/system/bin"
else
    unset LD_PRELOAD 2>/dev/null || true
    unset LD_LIBRARY_PATH 2>/dev/null || true
    export PATH="/system/bin:$HOME/runtime/bin:$PREFIX/bin"
fi

exec "$MCP_BIN" "$@"
