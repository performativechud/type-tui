#!/usr/bin/env bash
# type-tui installer
# Usage: curl -fsSL https://raw.githubusercontent.com/performativechud/type-tui/master/scripts/install.sh | bash

set -euo pipefail

REPO="performativechud/type-tui"
BINARY="type-tui"
INSTALL_DIR="${HOME}/.local/bin"
GITHUB_API="https://api.github.com/repos/${REPO}"

# Detect OS and architecture
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"

case "${ARCH}" in
    x86_64) ARCH="x86_64" ;;
    aarch64|arm64) ARCH="aarch64" ;;
    *) echo "Unsupported architecture: ${ARCH}"; exit 1 ;;
esac

case "${OS}" in
    linux) TARGET="${ARCH}-unknown-linux-gnu" ;;
    darwin) TARGET="${ARCH}-apple-darwin" ;;
    *) echo "Unsupported OS: ${OS}"; exit 1 ;;
esac

echo "Installing ${BINARY} for ${TARGET}..."

# Create install directory
mkdir -p "${INSTALL_DIR}"

# Get latest release version
VERSION=$(curl -fsSL "${GITHUB_API}/releases/latest" | grep -o '"tag_name": *"[^"]*"' | cut -d'"' -f4)

if [[ -z "${VERSION}" ]]; then
    echo "Error: Could not fetch latest release. Falling back to building from source..."
    if command -v cargo >/dev/null 2>&1; then
        echo "Building from source..."
        TMPDIR="$(mktemp -d)"
        git clone --depth 1 "https://github.com/${REPO}.git" "${TMPDIR}/${REPO}"
        cd "${TMPDIR}/${REPO}"
        cargo build --release
        cp "target/release/${BINARY}" "${INSTALL_DIR}/${BINARY}"
        rm -rf "${TMPDIR}"
    else
        echo "Error: cargo not found. Please install Rust first: https://rustup.rs/"
        exit 1
    fi
else
    # Download pre-built binary (asset name is just the binary name, not target-specific)
    ASSET_NAME="${BINARY}"
    DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${VERSION}/${ASSET_NAME}"

    echo "Downloading ${DOWNLOAD_URL}..."
    if curl -fsSL "${DOWNLOAD_URL}" -o "${INSTALL_DIR}/${BINARY}"; then
        chmod +x "${INSTALL_DIR}/${BINARY}"
    else
        echo "Error: Download failed. Falling back to building from source..."
        if command -v cargo >/dev/null 2>&1; then
            echo "Building from source..."
            TMPDIR="$(mktemp -d)"
            git clone --depth 1 "https://github.com/${REPO}.git" "${TMPDIR}/${REPO}"
            cd "${TMPDIR}/${REPO}"
            cargo build --release
            cp "target/release/${BINARY}" "${INSTALL_DIR}/${BINARY}"
            rm -rf "${TMPDIR}"
        else
            echo "Error: cargo not found. Please install Rust first: https://rustup.rs/"
            exit 1
        fi
    fi
fi

# Verify installation
if [[ ":${PATH}:" != *":${INSTALL_DIR}:"* ]]; then
    echo ""
    echo "⚠️  ${INSTALL_DIR} is not in your PATH."
    echo "Add this to your shell config (~/.bashrc, ~/.zshrc, etc.):"
    echo "    export PATH=\"\${HOME}/.local/bin:\${PATH}\""
fi

echo ""
echo "✅ ${BINARY} installed to ${INSTALL_DIR}/${BINARY}"
echo "Run: ${BINARY}"