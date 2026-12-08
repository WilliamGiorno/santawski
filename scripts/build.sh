#!/bin/sh
# Builds the Worker. Runs locally and on Cloudflare Workers Builds, whose
# image may not ship Rust: install a minimal toolchain there if it's missing.
set -eu

if ! command -v cargo >/dev/null 2>&1; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --target wasm32-unknown-unknown
fi
export PATH="$HOME/.cargo/bin:$PATH"

command -v worker-build >/dev/null 2>&1 || cargo install -q worker-build
worker-build --release
