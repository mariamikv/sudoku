#!/usr/bin/env bash
# Build SudokuCore.xcframework (device + simulator) and generate the Swift bindings.
# macOS + Xcode only.
#
# Usage: scripts/build-ios.sh
# Output: ios/SudokuCore.xcframework, ios/Generated/SudokuCore.swift
#   In Xcode, add both to the app target (the framework under
#   "Frameworks, Libraries, and Embedded Content", set to "Do Not Embed").
set -euo pipefail

[ "$(uname -s)" = Darwin ] || { echo "build-ios.sh must run on macOS with Xcode" >&2; exit 1; }

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/ios"
GEN="$OUT/Generated"
TARGETS=(aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios)
export IPHONEOS_DEPLOYMENT_TARGET=16.0

rustup target add "${TARGETS[@]}"

cd "$ROOT/core"
for t in "${TARGETS[@]}"; do
  cargo build --release -p sudoku-ffi --target "$t"
done

"$ROOT/scripts/gen-bindings.sh" swift

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/include"
cp "$GEN/SudokuCoreFFI.h" "$WORK/include/"
cp "$GEN/SudokuCoreFFI.modulemap" "$WORK/include/module.modulemap"

# One simulator slice holding both arm64 and x86_64.
lipo -create \
  target/aarch64-apple-ios-sim/release/libsudoku_ffi.a \
  target/x86_64-apple-ios/release/libsudoku_ffi.a \
  -output "$WORK/libsudoku_ffi_sim.a"

rm -rf "$OUT/SudokuCore.xcframework"
xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/libsudoku_ffi.a -headers "$WORK/include" \
  -library "$WORK/libsudoku_ffi_sim.a" -headers "$WORK/include" \
  -output "$OUT/SudokuCore.xcframework"

echo "✓ ios/SudokuCore.xcframework"
