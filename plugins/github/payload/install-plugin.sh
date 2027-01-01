#!/system/bin/sh
# install-plugin.sh - Installs Native ARM64 GitHub MCP + Bionic Git/GH Bridge into Antigravity for Android
# Strictly installs CLI wrappers into $PREFIX/bin (never modifies $HOME/runtime/bin).
set -eu

SRC_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
case "$SRC_DIR" in
    */.gemini/*) HOME="${SRC_DIR%%/.gemini/*}" ;;
    *) HOME="${HOME:-/data/user/0/com.agy/files}" ;;
esac
PREFIX="${PREFIX:-$HOME/usr}"
CONFIG_DIR="$HOME/.gemini/config"
TARGET_DIR="$CONFIG_DIR/plugins/github"

mkdir -p "$CONFIG_DIR/plugins"
if [ "$SRC_DIR" != "$TARGET_DIR" ]; then
    rm -rf "$TARGET_DIR"
    mkdir -p "$TARGET_DIR"
    cp -Rf "$SRC_DIR"/. "$TARGET_DIR"/
fi

chmod 0755 \
    "$TARGET_DIR/install-plugin.sh" \
    "$TARGET_DIR/mcp/bin/start-mcp.sh" \
    "$TARGET_DIR/mcp/bin/github-mcp-server" \
    "$TARGET_DIR/mcp/bin/github-mcp-setup"

WRAP_DIR="$PREFIX/bin"
mkdir -p "$WRAP_DIR" 2>/dev/null || true

# Clean up any legacy wrappers left in $HOME/runtime/bin (managed by host app)
rm -f "$HOME/runtime/bin/github-mcp-server" "$HOME/runtime/bin/github-mcp-setup" 2>/dev/null || true

TMP_SRV="$WRAP_DIR/.github-mcp-server.$$.tmp"
cat > "$TMP_SRV" <<EOF
#!/system/bin/sh
export HOME="$HOME"
export PREFIX="$PREFIX"
export TMPDIR="\${TMPDIR:-$PREFIX/tmp}"
export LD_LIBRARY_PATH="$PREFIX/lib\${LD_LIBRARY_PATH:+:\$LD_LIBRARY_PATH}"
[ -f "$PREFIX/lib/libagy-go-dns.so" ] && export LD_PRELOAD="$PREFIX/lib/libagy-go-dns.so\${LD_PRELOAD:+:\$LD_PRELOAD}"
[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem"
if [ -x "$PREFIX/bin/env" ]; then
    exec "$PREFIX/bin/env" "$TARGET_DIR/mcp/bin/github-mcp-server" "\$@"
fi
exec "$TARGET_DIR/mcp/bin/github-mcp-server" "\$@"
EOF
chmod 0755 "$TMP_SRV"
mv -f "$TMP_SRV" "$WRAP_DIR/github-mcp-server"

TMP_SETUP="$WRAP_DIR/.github-mcp-setup.$$.tmp"
cat > "$TMP_SETUP" <<EOF
#!/system/bin/sh
export HOME="$HOME"
export PREFIX="$PREFIX"
exec "$TARGET_DIR/mcp/bin/github-mcp-setup" "\$@"
EOF
chmod 0755 "$TMP_SETUP"
mv -f "$TMP_SETUP" "$WRAP_DIR/github-mcp-setup"

# Pre-configure Bionic Git TLS & template paths if git is already installed
if [ -x "$PREFIX/bin/git" ]; then
    GIT_CONFIG_NOSYSTEM=1 "$PREFIX/bin/git" config --global http.sslCAInfo "$PREFIX/etc/tls/cert.pem" 2>/dev/null || true
    GIT_CONFIG_NOSYSTEM=1 "$PREFIX/bin/git" config --global init.templateDir "$PREFIX/share/git-core/templates" 2>/dev/null || true
fi

echo "============================================================"
echo " GitHub Native ARM64 Plugin v2.1.2-android active!"
echo " Wrappers installed in $WRAP_DIR"
echo " Run 'github-mcp-setup' once if you haven't signed in yet."
echo "============================================================"
