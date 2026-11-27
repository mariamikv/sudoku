#!/usr/bin/env bash
# Generate the Kotlin and/or Swift bindings for sudoku-ffi.
#
# Usage: scripts/gen-bindings.sh [kotlin|swift|all]
#
# Bindings come from an unstripped host build of sudoku_ffi (library mode).
# They are identical for every target, so the release .so/.a files (which are
# stripped) are not used here.
#
# Output (git-ignored, regenerate after changing the FFI):
#   kotlin → android/app/build/uniffi-preview/ (for reading only; the app build
#            generates its own copy via Gradle)
#   swift  → ios/Generated/{SudokuCore.swift, SudokuCoreFFI.h, SudokuCoreFFI.modulemap}
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CORE="$ROOT/core"
WHICH="${1:-all}"

case "$WHICH" in
  kotlin|swift|all) ;;
  *) echo "usage: $0 [kotlin|swift|all]" >&2; exit 2 ;;
esac

cd "$CORE"
cargo build --quiet -p sudoku-ffi

case "$(uname -s)" in
  Darwin)               LIB="target/debug/libsudoku_ffi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) LIB="target/debug/sudoku_ffi.dll" ;;
  *)                    LIB="target/debug/libsudoku_ffi.so" ;;
esac
[ -f "$LIB" ] || { echo "host library not found: $CORE/$LIB" >&2; exit 1; }

gen() {
  local lang="$1" out="$2"
  mkdir -p "$out"
  cargo run --quiet -p uniffi-bindgen -- generate --library "$LIB" --language "$lang" --out-dir "$out" --no-format
  echo "✓ $lang bindings → ${out#"$ROOT"/}"
}

if [ "$WHICH" = kotlin ] || [ "$WHICH" = all ]; then
  gen kotlin "$ROOT/android/app/build/uniffi-preview"
fi
if [ "$WHICH" = swift ] || [ "$WHICH" = all ]; then
  gen swift "$ROOT/ios/Generated"
fi
