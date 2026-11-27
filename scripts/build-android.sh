#!/usr/bin/env bash
# Build the Android app. Gradle compiles the Rust core (cargo-ndk) and generates
# the Kotlin bindings itself (see android/app/build.gradle.kts, group "rust").
#
# One-time setup:
#   - Android SDK + NDK (ndkVersion in android/gradle/libs.versions.toml)
#   - rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   - cargo install cargo-ndk
#   - JAVA_HOME → JDK 17+ (Android Studio's bundled JBR works)
#
# Usage: scripts/build-android.sh [debug|release]   (default: debug)
# Output: android/app/build/outputs/apk/<variant>/
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VARIANT="${1:-debug}"

case "$VARIANT" in
  debug)   TASK=assembleDebug ;;
  release) TASK=assembleRelease ;;
  *) echo "usage: $0 [debug|release]" >&2; exit 2 ;;
esac

rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android >/dev/null
command -v cargo-ndk >/dev/null || { echo "cargo-ndk missing: cargo install cargo-ndk" >&2; exit 1; }

cd "$ROOT/android"
./gradlew ":app:$TASK"
ls -la "app/build/outputs/apk/$VARIANT/"
