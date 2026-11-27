#!/usr/bin/env bash
# Build libsudoku_ffi.so for Android ABIs and generate the Kotlin bindings.
#
# Requirements:
#   - Android NDK, path in ANDROID_NDK_HOME (e.g. $ANDROID_HOME/ndk/<version>)
#   - cargo-ndk:  cargo install cargo-ndk
#
# Usage: scripts/build-android.sh [release|dev]   (default: release)
# Output: android/app/src/main/jniLibs/{arm64-v8a,armeabi-v7a,x86_64}/libsudoku_ffi.so
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE="${1:-release}"
MIN_SDK=26

: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to your Android NDK directory}"
command -v cargo-ndk >/dev/null || { echo "cargo-ndk missing: cargo install cargo-ndk" >&2; exit 1; }

rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

cd "$ROOT/core"
cargo ndk \
  -t arm64-v8a -t armeabi-v7a -t x86_64 \
  --platform "$MIN_SDK" \
  -o "$ROOT/android/app/src/main/jniLibs" \
  build --profile "$PROFILE" -p sudoku-ffi

"$ROOT/scripts/gen-bindings.sh" kotlin

echo
echo "Done. The app module also needs JNA:"
echo '  implementation("net.java.dev.jna:jna:5.17.0@aar")'
