#!/usr/bin/env bash
# Run the Rust timing gate on a connected Android device or emulator, against
# the phone budgets (p95: Easy 50 ms, Medium 100 ms, Hard 300 ms; solve and grade
# 1 ms). This is the "measure on a mid-range phone" check of add-difficulty-levels
# task 7.2. The real generator runs natively on the device; no app needed.
#
# Usage: scripts/device-timing.sh [adb-serial]
# Needs: adb on PATH (or ANDROID_HOME), cargo-ndk, ANDROID_NDK_HOME, and the
# Rust Android targets (see android/README.md).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ADB="${ADB:-$(command -v adb || echo "${ANDROID_HOME:-$HOME/Android/Sdk}/platform-tools/adb")}"
[ -n "${1:-}" ] && ADB="$ADB -s $1"
export MSYS_NO_PATHCONV=1 # keep /data/local/tmp intact in Git Bash on Windows

abi="$($ADB shell getprop ro.product.cpu.abi | tr -d '\r')"
model="$($ADB shell getprop ro.product.model | tr -d '\r')"
case "$abi" in
  arm64-v8a)   target=aarch64-linux-android ;;
  armeabi-v7a) target=armv7-linux-androideabi ;;
  x86_64)      target=x86_64-linux-android ;;
  *) echo "unsupported ABI: $abi" >&2; exit 1 ;;
esac
echo "Device: $model ($abi)"
case "$model" in
  *sdk_gphone*|*Emulator*|*emulator*)
    echo "Note: an emulator runs near desktop speed; use a real phone for the task 7.2 figure." ;;
esac

cd "$ROOT/core"
cargo ndk -t "$abi" test --release -p sudoku-core --test generator_properties --no-run
# cargo-ndk hides cargo's "Executable ..." line, so take the newest test binary.
bin="$(find "target/$target/release" -type f -name 'generator_properties-*' ! -name '*.d' \
        -printf '%T@ %p\n' | sort -n | tail -1 | cut -d' ' -f2-)"
[ -n "$bin" ] || { echo "test binary for $target not built" >&2; exit 1; }

remote=/data/local/tmp/sudoku-timing
$ADB push "$bin" "$remote" >/dev/null
$ADB shell chmod 755 "$remote"
$ADB shell "cd /data/local/tmp && SUDOKU_BUDGET_SCALE=4 $remote --ignored --nocapture --test-threads=1 performance_budget"
$ADB shell rm -f "$remote"
