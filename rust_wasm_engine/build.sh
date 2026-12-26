#!/usr/bin/env bash
set -euo pipefail

# Requires Rust nightly + wasm32-unknown-unknown + rust-src + wasm-pack.
rustup run nightly wasm-pack build --release --target web --out-dir pkg --features parallel
echo "Built multi-threaded WASM engine in ./pkg"
echo "Serve with COOP/COEP headers for SharedArrayBuffer:"
echo "  python3 serve_coop.py"
