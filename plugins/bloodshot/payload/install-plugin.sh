#!/system/bin/sh
# install-plugin.sh — Installs and configures the Bloodshot plugin (v1.0.0, Node MCP server + official skill).
set -eu

SRC_DIR="$(CDPATH= cd -- "$(/system/bin/dirname -- "$0")" && pwd)"
case "$SRC_DIR" in
    */.gemini/*) HOME="${SRC_DIR%%/.gemini/*}" ;;
    *) HOME="${HOME:-/data/user/0/com.dsh/files}" ;;
esac
PREFIX="${PREFIX:-$HOME/usr}"
CONFIG_DIR="$HOME/.gemini/config"
TARGET_DIR="$CONFIG_DIR/plugins/bloodshot"

/system/bin/mkdir -p "$CONFIG_DIR/plugins" "$PREFIX/tmp" "$PREFIX/bin"

if [ "$SRC_DIR" != "$TARGET_DIR" ]; then
    /system/bin/rm -rf "$TARGET_DIR"
    /system/bin/mkdir -p "$TARGET_DIR"
    /system/bin/cp -Rf "$SRC_DIR"/. "$TARGET_DIR"/
fi

/system/bin/chmod 0755 \
    "$TARGET_DIR/install-plugin.sh" \
    "$TARGET_DIR/mcp/bin/start-mcp.sh" \
    "$TARGET_DIR/mcp/bin/bloodshot" \
    "$TARGET_DIR/mcp/bin/bloodshot-setup" \
    "$TARGET_DIR/mcp/server.mjs"

# Self-heal CLI wrappers in $PREFIX/bin (never touch $HOME/runtime/bin)
cat > "$PREFIX/bin/bloodshot" <<EOF
#!/system/bin/sh
exec /system/bin/sh "$TARGET_DIR/mcp/bin/bloodshot" "\$@"
EOF
cat > "$PREFIX/bin/bloodshot-setup" <<EOF
#!/system/bin/sh
exec /system/bin/sh "$TARGET_DIR/mcp/bin/bloodshot-setup" "\$@"
EOF
/system/bin/chmod 0755 "$PREFIX/bin/bloodshot" "$PREFIX/bin/bloodshot-setup"

echo "================================================================="
echo " Plugin Bloodshot Film Studio v1.0.0 (Node MCP + official skill) ready"
echo " Path: $TARGET_DIR"
echo " Run 'bloodshot-setup' to check CLI availability."
echo "================================================================="
