#!/usr/bin/env bash
set -euo pipefail

# Pure-Rust (Leptos + WASM + Trunk) build script for Vercel build containers.
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"

if ! command -v rustup >/dev/null 2>&1; then
  echo "Installing rustup + stable toolchain..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

echo "Ensuring wasm32-unknown-unknown target..."
rustup target add wasm32-unknown-unknown

if ! command -v trunk >/dev/null 2>&1; then
  echo "Installing Trunk v0.22.3 (static musl build)..."
  mkdir -p "$HOME/.local/bin"
  curl -fsSL https://github.com/trunk-rs/trunk/releases/download/v0.22.3/trunk-x86_64-unknown-linux-musl.tar.gz \
    | tar -xz -C "$HOME/.local/bin"
  chmod +x "$HOME/.local/bin/trunk"
fi

echo "Building WASM storefront with Trunk..."
trunk --version
trunk build --release

echo "Prerendering static SEO route shells & sitemap.xml..."
cargo run --release --package xtask -- prerender

echo "Build complete. Output directory: dist/"
ls -lh dist/
