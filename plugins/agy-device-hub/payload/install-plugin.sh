#!/system/bin/sh
# install-plugin.sh - Installs AGY Device Hub v1.0.0 (Native Rust ARM64) into Antigravity Android.
# STRICT RULE: Never writes, edits, or deletes anything inside $HOME/runtime/bin/.
set -eu

SRC_DIR="$(CDPATH= cd -- "$(/system/bin/dirname -- "$0")" && pwd)"
case "$SRC_DIR" in
    */.gemini/*) HOME="${SRC_DIR%%/.gemini/*}" ;;
    *) HOME="${HOME:-/data/user/0/com.agy/files}" ;;
esac
PREFIX="${PREFIX:-$HOME/usr}"
CONFIG_DIR="$HOME/.gemini/config"
TARGET_DIR="$CONFIG_DIR/plugins/agy-device-hub"

if [ -f "$PREFIX/lib/libandroid-support.so" ]; then
    export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    export PATH="$PREFIX/bin:$HOME/runtime/bin:/system/bin"
else
    unset LD_PRELOAD 2>/dev/null || true
    unset LD_LIBRARY_PATH 2>/dev/null || true
    export PATH="/system/bin:$HOME/runtime/bin:$PREFIX/bin"
fi

/system/bin/mkdir -p "$CONFIG_DIR/plugins" "$PREFIX/bin" "$PREFIX/tmp/agy-hub-mux" "$PREFIX/tmp/agy-hub-captures" "$HOME/.android" "$HOME/.ssh"
/system/bin/chmod 700 "$HOME/.android" "$HOME/.ssh" "$PREFIX/tmp/agy-hub-mux" 2>/dev/null || true

if [ "$SRC_DIR" != "$TARGET_DIR" ]; then
    /system/bin/rm -rf "$TARGET_DIR"
    /system/bin/mkdir -p "$TARGET_DIR"
    /system/bin/cp -Rf "$SRC_DIR"/. "$TARGET_DIR"/
fi

/system/bin/chmod 0755 \
    "$TARGET_DIR/install-plugin.sh" \
    "$TARGET_DIR/mcp/bin/start-mcp.sh" \
    "$TARGET_DIR/mcp/bin/agy-hub-setup" 2>/dev/null || true
[ -f "$TARGET_DIR/mcp/bin/agy-device-hub-mcp" ] && /system/bin/chmod 0755 "$TARGET_DIR/mcp/bin/agy-device-hub-mcp" || true

/system/bin/rm -f "$PREFIX/bin"/.agy-hub.*.tmp "$PREFIX/bin"/.agy-hub-setup.*.tmp 2>/dev/null || true

MCP_BIN="$TARGET_DIR/mcp/bin/agy-device-hub-mcp"

TMP_CLI="$PREFIX/bin/.agy-hub.$$.tmp"
/system/bin/cat > "$TMP_CLI" <<EOF
#!/system/bin/sh
# AGY_DEVICE_HUB_CLI v1.0.0
export HOME="\${HOME:-$HOME}"
export PREFIX="\${PREFIX:-$PREFIX}"
if [ ! -f "\$PREFIX/lib/libandroid-support.so" ]; then
    unset LD_PRELOAD LD_LIBRARY_PATH 2>/dev/null || true
fi
MCP_BIN="\$HOME/.gemini/config/plugins/agy-device-hub/mcp/bin/agy-device-hub-mcp"
if [ -x "\$MCP_BIN" ]; then
    exec "\$MCP_BIN" cli "\$@"
fi
exec "$MCP_BIN" cli "\$@"
EOF
/system/bin/chmod 0755 "$TMP_CLI"
/system/bin/mv -f "$TMP_CLI" "$PREFIX/bin/agy-hub"

TMP_SETUP="$PREFIX/bin/.agy-hub-setup.$$.tmp"
/system/bin/cat > "$TMP_SETUP" <<EOF
#!/system/bin/sh
# AGY_DEVICE_HUB_SETUP v1.0.0
export HOME="\${HOME:-$HOME}"
export PREFIX="\${PREFIX:-$PREFIX}"
exec /system/bin/sh "$TARGET_DIR/mcp/bin/agy-hub-setup" "\$@"
EOF
/system/bin/chmod 0755 "$TMP_SETUP"
/system/bin/mv -f "$TMP_SETUP" "$PREFIX/bin/agy-hub-setup"

echo "============================================================"
echo " Plugin AGY Device Hub v1.0.0 (Native Rust ARM64) activo"
echo " Ruta: $TARGET_DIR"
echo " Wrappers en \$PREFIX/bin: agy-hub, agy-hub-setup"
echo "============================================================"
