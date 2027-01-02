#!/system/bin/sh
# start-mcp.sh — Bionic-safe stdio launcher for the Bloodshot plugin (Node MCP server).
# Resolves Node from the DSH/Termux runtime, then execs payload/mcp/server.mjs.
set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(/system/bin/dirname -- "$0")" && pwd)"
PLUGIN_DIR="$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)"

if [ -z "${HOME:-}" ]; then
    case "$PLUGIN_DIR" in
        */.gemini/*) HOME="${PLUGIN_DIR%%/.gemini/*}" ;;
        *) HOME="/data/user/0/com.dsh/files" ;;
    esac
fi
PREFIX="${PREFIX:-$HOME/usr}"
export HOME PREFIX
export TMPDIR="${TMPDIR:-$PREFIX/tmp}"
/system/bin/mkdir -p "$TMPDIR" 2>/dev/null || true

# Android on-device Bloodshot runtime: point the MCP server at the checkout
# and the isolated-glibc launcher unless the caller chose its own.
if [ -z "${BLOODSHOT_PROJECT:-}" ] && [ -d "$HOME/bloodshot-work/bs" ]; then
    export BLOODSHOT_PROJECT="$HOME/bloodshot-work/bs"
fi
if [ -z "${BLOODSHOT_BIN:-}" ] && [ -x "$PREFIX/bin/bloodshot-cli" ]; then
    export BLOODSHOT_BIN="$PREFIX/bin/bloodshot-cli"
fi

# Self-heal CLI wrappers in $PREFIX/bin (never touch $HOME/runtime/bin).
/system/bin/mkdir -p "$PREFIX/bin" 2>/dev/null || true
BLOODSHOT_CLI="$PLUGIN_DIR/mcp/bin/bloodshot"
if [ -f "$BLOODSHOT_CLI" ] && [ ! -e "$PREFIX/bin/bloodshot" ]; then
    cat > "$PREFIX/bin/bloodshot" <<EOF
#!/system/bin/sh
exec /system/bin/sh "$BLOODSHOT_CLI" "\$@"
EOF
    /system/bin/chmod 0755 "$PREFIX/bin/bloodshot" 2>/dev/null || true
fi
if [ -f "$PLUGIN_DIR/mcp/bin/bloodshot-setup" ] && [ ! -e "$PREFIX/bin/bloodshot-setup" ]; then
    cat > "$PREFIX/bin/bloodshot-setup" <<EOF
#!/system/bin/sh
exec /system/bin/sh "$PLUGIN_DIR/mcp/bin/bloodshot-setup" "\$@"
EOF
    /system/bin/chmod 0755 "$PREFIX/bin/bloodshot-setup" 2>/dev/null || true
fi

[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem" && export CURL_CA_BUNDLE="$PREFIX/etc/tls/cert.pem"

if [ -f "$PREFIX/lib/libandroid-support.so" ]; then
    export PATH="$PREFIX/bin:$HOME/runtime/bin:/system/bin"
else
    export PATH="/system/bin:$HOME/runtime/bin:$PREFIX/bin"
fi

NODE_BIN=""
for cand in "$PREFIX/bin/node" "$HOME/runtime/bin/node" /data/user/0/com.dsh/files/usr/bin/node; do
    if [ -x "$cand" ]; then NODE_BIN="$cand"; break; fi
done
if [ -z "$NODE_BIN" ]; then
    NODE_BIN="$(command -v node 2>/dev/null || true)"
fi
if [ -z "$NODE_BIN" ]; then
    echo "bloodshot: Node.js not found; install nodejs or set NODE_BIN" >&2
    exit 127
fi

exec "$NODE_BIN" "$PLUGIN_DIR/mcp/server.mjs" "$@"
