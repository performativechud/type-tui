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

build_from_source() {
    if ! command -v cargo >/dev/null 2>&1; then
        echo "Error: cargo not found. Please install Rust first: https://rustup.rs/"
        exit 1
    fi
    echo "Building from source..."
    local tmp
    tmp="$(mktemp -d)"
    if [[ -n "${1:-}" ]]; then
        git clone --depth 1 --branch "$1" "https://github.com/${REPO}.git" "${tmp}/${REPO}"
    else
        git clone --depth 1 "https://github.com/${REPO}.git" "${tmp}/${REPO}"
    fi
    (cd "${tmp}/${REPO}" && cargo build --release)
    cp "${tmp}/${REPO}/target/release/${BINARY}" "${INSTALL_DIR}/${BINARY}"
    rm -rf "${tmp}"
}

# Get latest release version
VERSION=$(curl -fsSL "${GITHUB_API}/releases/latest" | grep -o '"tag_name": *"[^"]*"' | cut -d'"' -f4 || true)

if [[ -z "${VERSION}" ]]; then
    echo "Error: Could not fetch latest release. Falling back to building from source..."
    build_from_source
else
    ASSET_NAME="${BINARY}-${TARGET}"
    BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"
    echo "Downloading ${BASE_URL}/${ASSET_NAME}..."
    SUMS_FILE="${INSTALL_DIR}/.type-tui-SHA256SUMS"
    if curl -fsSL "${BASE_URL}/${ASSET_NAME}" -o "${INSTALL_DIR}/${BINARY}" \
        && curl -fsSL "${BASE_URL}/SHA256SUMS" -o "${SUMS_FILE}"; then
        if command -v sha256sum >/dev/null 2>&1; then
            ACTUAL=$(sha256sum "${INSTALL_DIR}/${BINARY}" | awk '{print $1}')
        else
            ACTUAL=$(shasum -a 256 "${INSTALL_DIR}/${BINARY}" | awk '{print $1}')
        fi
        EXPECTED=$(awk -v a="${ASSET_NAME}" '$2 == a {print $1}' "${SUMS_FILE}")
        rm -f "${SUMS_FILE}"
        if [[ -z "${EXPECTED}" || "${ACTUAL}" != "${EXPECTED}" ]]; then
            rm -f "${INSTALL_DIR}/${BINARY}"
            echo "Error: checksum verification failed for ${ASSET_NAME}. Aborting."
            exit 1
        fi
        chmod +x "${INSTALL_DIR}/${BINARY}"
    else
        rm -f "${INSTALL_DIR}/${BINARY}" "${SUMS_FILE}"
        echo "Error: Download failed. Falling back to building from source..."
        build_from_source "${VERSION}"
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
