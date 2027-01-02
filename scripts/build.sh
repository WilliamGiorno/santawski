#!/bin/sh
# Builds the Worker. Runs locally and on Cloudflare Workers Builds, whose
# image may not ship Rust: install a minimal toolchain there if it's missing.
set -eu

if ! command -v cargo >/dev/null 2>&1; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --target wasm32-unknown-unknown
fi
export PATH="$HOME/.cargo/bin:$PATH"

# worker-build must follow the `worker` version in Cargo.toml (currently 0.9):
# another minor version refuses to build the Worker.
worker_build=$(command -v worker-build || true)
version=$("$worker_build" --version 2>/dev/null || true)
case "${version#worker-build }" in
  0.9.*) ;;
  *)
    root="${CARGO_HOME:-$HOME/.cargo}"
    cargo install -q --force --root "$root" 'worker-build@^0.9'
    worker_build="$root/bin/worker-build"
    ;;
esac
"$worker_build" --release
