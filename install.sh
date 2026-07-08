#!/usr/bin/env bash
set -euo pipefail

REPO="Alex-Momotov/cs"
BIN_NAME="cs"
INSTALL_DIR="${CS_INSTALL_DIR:-$HOME/.local/bin}"

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
    Darwin) platform="darwin" ;;
    Linux)  platform="linux" ;;
    *) echo "error: unsupported OS: $os" >&2; exit 1 ;;
esac

case "$arch" in
    arm64|aarch64) arch="arm64" ;;
    x86_64|amd64)  arch="x86_64" ;;
    *) echo "error: unsupported architecture: $arch" >&2; exit 1 ;;
esac

asset="cs-${platform}-${arch}"
url="https://github.com/${REPO}/releases/latest/download/${asset}"

mkdir -p "$INSTALL_DIR"
echo "Downloading ${asset}..."
curl -fsSL "$url" -o "$INSTALL_DIR/$BIN_NAME"
chmod +x "$INSTALL_DIR/$BIN_NAME"

echo "Installed to $INSTALL_DIR/$BIN_NAME"

case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        echo ""
        echo "note: $INSTALL_DIR is not on your PATH. Add it, e.g.:"
        echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
        ;;
esac
