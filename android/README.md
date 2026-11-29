# Sudoku — Android (Jetpack Compose)

Levels: Easy / Medium / Hard (picked from New Game), 3 mistakes. All game rules live in the Rust core
(`../core`). This app renders `GameSnapshot`s and forwards taps.

## Build & run

The Gradle build compiles the Rust core for `arm64-v8a`, `armeabi-v7a` and `x86_64`
(tasks `cargoNdk<Variant>`) and generates the Kotlin bindings (`uniffi-bindgen<Variant>`).
Android Studio's **Run** button does everything.

One-time setup:
```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk
# Android SDK platform 37.2 and NDK 30.0.16248370 (Studio → SDK Manager, or sdkmanager)
```

```sh
./gradlew :app:assembleDebug                 # or: ../scripts/build-android.sh
./gradlew :app:installDebug
./gradlew :app:testDebugUnitTest             # ViewModel tests (fake engine)
./gradlew :app:connectedDebugAndroidTest     # UI flow test on a device/emulator (real Rust core)
../scripts/device-timing.sh                   # puzzle generation timing on the connected device (phone budgets)
./gradlew :app:lintDebug
```
Debug builds use Rust's fast-compiling `dev` profile. Release builds use LTO and size
optimisation (~0.3–0.5 MB per ABI).

## Structure

| File | Role |
|---|---|
| `SudokuApplication.kt` | Owns the process-wide `GameController(filesDir)` (Rust) |
| `GameViewModel.kt` | Runs intents on one serial background worker → `StateFlow<GameUiState>` |
| `ui/GameScreen.kt` | Layout (portrait column / landscape side-by-side), header, popups, error feedback |
| `ui/Board.kt` | 9×9 grid, highlights, red wrong-digit flash, accessibility labels |
| `ui/NumberPad.kt` | 1–9 keys with remaining counts |
| `ui/Haptics.kt` | `REJECT` haptic on a mistake, a 150 ms buzz on the third |

## Behaviour (spec: `openspec/changes/add-mvp-sudoku-game/specs/game-screen`)

- **Restart** is shown while playing.
- On the third mistake, a blocking **Game over** popup offers **Restart** / **New Game**.
- Solving the puzzle shows a **Puzzle solved!** popup with **New Game**.
- A wrong digit shows in red for 0.8 s, the mistakes counter turns red, and the phone vibrates.
- Every move is saved by the core (`files/game.json`). Killing the app never loses progress.
  A popup that was open comes back on relaunch.
