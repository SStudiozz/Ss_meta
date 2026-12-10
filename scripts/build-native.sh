#!/usr/bin/env bash
# Build the Rust native library for the two supported Android ABIs
# and place the .so files where the Android project expects them.
#
# Prerequisites:
#   rustup target add aarch64-linux-android armv7-linux-androideabi
#   cargo install cargo-ndk
#   ANDROID_NDK_HOME set (or cargo-ndk will try to discover it)

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
RUST_DIR="$ROOT/rust"
OUT_DIR="$ROOT/app/src/main/jniLibs"

mkdir -p "$OUT_DIR"

echo "==> Building ssmeta_native for arm64-v8a"
(cd "$RUST_DIR" && cargo ndk -t arm64-v8a -o "$OUT_DIR" build --release)

echo "==> Building ssmeta_native for armeabi-v7a"
(cd "$RUST_DIR" && cargo ndk -t armeabi-v7a -o "$OUT_DIR" build --release)

echo "==> Native libraries:"
find "$OUT_DIR" -name "*.so" -print

echo "Done."
