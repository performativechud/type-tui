#!/usr/bin/env pwsh
# type-tui installer for Windows
# Usage: iwr -useb https://raw.githubusercontent.com/performativechud/type-tui/master/scripts/install.ps1 | iex

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$REPO = "performativechud/type-tui"
$BINARY = "type-tui"
$INSTALL_DIR = "$env:USERPROFILE\.local\bin"
$GITHUB_API = "https://api.github.com/repos/$REPO"

# Detect architecture
$ARCH = switch ($env:PROCESSOR_ARCHITECTURE) {
    "AMD64" { "x86_64" }
    "ARM64" { "aarch64" }
    default { Write-Error "Unsupported architecture: $env:PROCESSOR_ARCHITECTURE"; exit 1 }
}

$TARGET = "${ARCH}-pc-windows-msvc"

Write-Host "Installing $BINARY for $TARGET..."

# Create install directory
New-Item -ItemType Directory -Force -Path $INSTALL_DIR | Out-Null

# Get latest release version
try {
    $RELEASE = Invoke-RestMethod -Uri "$GITHUB_API/releases/latest" -ErrorAction Stop
    $VERSION = $RELEASE.tag_name
}
catch {
    Write-Warning "Could not fetch latest release. Falling back to building from source..."
    $VERSION = $null
}

if ($null -eq $VERSION) {
    # Build from source
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Write-Host "Building from source..."
        $TMPDIR = [System.IO.Path]::GetTempPath() + "type-tui-build"
        if (Test-Path $TMPDIR) { Remove-Item $TMPDIR -Recurse -Force }
        New-Item -ItemType Directory -Path $TMPDIR | Out-Null
        git clone --depth 1 "https://github.com/$REPO.git" "$TMPDIR/$REPO"
        Set-Location "$TMPDIR/$REPO"
        cargo build --release
        Copy-Item "target/release/$BINARY.exe" "$INSTALL_DIR/$BINARY.exe"
        Remove-Item $TMPDIR -Recurse -Force
    }
    else {
        Write-Error "cargo not found. Please install Rust first: https://rustup.rs/"
        exit 1
    }
}
else {
    # Download pre-built binary
    $ASSET_NAME = "$BINARY.exe"
    $DOWNLOAD_URL = "https://github.com/$REPO/releases/download/$VERSION/$ASSET_NAME"

    Write-Host "Downloading $DOWNLOAD_URL..."
    try {
        Invoke-WebRequest -Uri $DOWNLOAD_URL -OutFile "$INSTALL_DIR/$ASSET_NAME" -ErrorAction Stop
    }
    catch {
        Write-Warning "Download failed. Falling back to building from source..."
        if (Get-Command cargo -ErrorAction SilentlyContinue) {
            Write-Host "Building from source..."
            $TMPDIR = [System.IO.Path]::GetTempPath() + "type-tui-build"
            if (Test-Path $TMPDIR) { Remove-Item $TMPDIR -Recurse -Force }
            New-Item -ItemType Directory -Path $TMPDIR | Out-Null
            git clone --depth 1 "https://github.com/$REPO.git" "$TMPDIR/$REPO"
            Set-Location "$TMPDIR/$REPO"
            cargo build --release
            Copy-Item "target/release/$BINARY.exe" "$INSTALL_DIR/$BINARY.exe"
            Remove-Item $TMPDIR -Recurse -Force
        }
        else {
            Write-Error "cargo not found. Please install Rust first: https://rustup.rs/"
            exit 1
        }
    }
}

# Verify installation
$env:PATH = "$INSTALL_DIR;$env:PATH"
if (Get-Command $BINARY -ErrorAction SilentlyContinue) {
    Write-Host ""
    Write-Host "✅ $BINARY installed to $INSTALL_DIR\$BINARY.exe"
    Write-Host "Run: $BINARY"
}
else {
    Write-Warning "$INSTALL_DIR is not in your PATH."
    Write-Host "Add this to your shell config (PowerShell profile, cmd, etc.):"
    Write-Host "    \$env:PATH = \"$INSTALL_DIR;\$env:PATH\""
}