# Sudoku

[![Rust core](https://github.com/mariamikv/sudoku/actions/workflows/rust.yml/badge.svg)](https://github.com/mariamikv/sudoku/actions/workflows/rust.yml)
[![iOS](https://github.com/mariamikv/sudoku/actions/workflows/ios.yml/badge.svg)](https://github.com/mariamikv/sudoku/actions/workflows/ios.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

An offline Sudoku game for **Android** and **iOS**. All game rules live in one shared
**Rust** core; the two apps (Jetpack Compose and SwiftUI) only draw what the core
reports and forward taps.

Puzzles come in **Easy, Medium and Hard**, and the level is not guessed from the
number of clues: every generated puzzle is solved by a *human-style* grader, and its
level is the hardest technique a person needs.

| Home | Game | New game | Out of mistakes |
|---|---|---|---|
| ![Home with Resume](docs/screenshots/android-home.png) | ![Game with a wrong digit and the 6s highlighted](docs/screenshots/android-game.png) | ![Level sheet warning that a new game replaces the saved one](docs/screenshots/android-level-sheet.png) | ![Out of mistakes sheet over the board](docs/screenshots/android-out-of-mistakes.png) |

| iOS: game | iOS: solved | iOS: iPhone SE, dark | iOS: Settings, dark |
|---|---|---|---|
| ![iOS game with a wrong digit](docs/screenshots/ios-game.png) | ![iOS Solved sheet over the board](docs/screenshots/ios-solved.png) | ![iOS dark mode on iPhone SE](docs/screenshots/ios-dark-se.png) | ![iOS Settings sheet in dark mode](docs/screenshots/ios-settings-dark.png) |

Top row: Android (Pixel emulator). Bottom row: iOS simulator screenshots from CI.

## Features

- **Three graded levels.** Easy needs only singles; Medium needs pairs or locked
  candidates; Hard needs triples, X-Wing, Swordfish or XY-Wing. Puzzles that need
  guessing are never generated.
- **Exactly one solution**, checked for every puzzle, so "the right digit" is always
  well defined.
- **Three mistakes and you lose.** A wrong digit stays on the board, marked in red with
  an underline and hatching, until you erase or replace it; the third mistake ends the
  game. Restart (same puzzle) or start a new one at any level, also mid-game.
- **Never loses progress.** Every move is saved atomically; closing the app, a crash or
  an update keeps the game, wrong digits included. Old saves are migrated. Home offers
  Resume for a game in progress.
- **Light, dark or system theme**, chosen in Settings, on a fixed "paper and ink"
  palette with bundled Inter and Fraunces fonts.
- **Accessible.** Every cell has a spoken label (TalkBack / VoiceOver), every state has
  a cue besides colour, text scales to 200 %, right-to-left layouts mirror the chrome
  but not the board, and it works in portrait and landscape, down to the iPhone SE.
- **Private.** No accounts, no ads, no tracking, and the app sends nothing unless you turn
  on "Share anonymous play counts" in Settings. That sends the level, your mistakes, how
  each game goes, the app version and whether it is the Android or the iPhone app, and only
  daily totals are kept
  ([`server/`](server/)). Builds from this repository have no counter address, so they
  have no such switch and never connect to anything.
- **Easy to rate, share or write to us** (Android). Rows in Settings open Google Play,
  the system share sheet or an email draft. The app never asks for a rating on its own.

## How the difficulty is decided

The backtracking solver proves a puzzle has one solution, but says nothing about how
hard it feels. So the core also has a **technique grader** that solves the way a person
does, always using the easiest technique that makes progress:

| Level | Techniques it may need |
|---|---|
| Easy | naked single, hidden single |
| Medium | pointing, claiming, naked pair, hidden pair |
| Hard | naked/hidden triple, X-Wing, Swordfish, XY-Wing |

The generator digs a random full grid down to a minimal puzzle (usually too hard),
then puts single clues back until the grade lands exactly on the requested level.
Over 1,000 seeds per level, 100% / 100% / 99.8% of Easy / Medium / Hard puzzles grade
exactly at their level (never harder), generated in 2 / 19 / 26 ms (p95, desktop).

For comparison, the first version picked "Medium" by clue count alone: 92% of those
puzzles turned out to be solvable with singles only. The full reasoning and
measurements are in [the design notes](openspec/changes/add-difficulty-levels/design.md).

## Architecture

```
            ┌──────────── Rust (core/) ─────────────┐
            │ board · solver · grader · generator   │
            │ session (rules) · store (save file)   │
            └──────────────┬────────────────────────┘
                           │ UniFFI: GameController → GameSnapshot
             ┌─────────────┴─────────────┐
     Kotlin bindings              Swift bindings
             │                           │
   Android (android/)               iOS (ios/)
   Jetpack Compose,                 SwiftUI,
   GameViewModel                    GameModel
```

The apps hold no game rules. Each tap calls the core, which returns an immutable
`GameSnapshot` (cells, mistakes, status, available actions, level) for the UI to
render. The solution never leaves the core.

## Repository layout

| Path | What's there |
|---|---|
| [`core/`](core/) | Rust workspace: `sudoku-core` (logic), `sudoku-ffi` (UniFFI API), pinned `uniffi-bindgen` |
| [`android/`](android/) | Android app (Kotlin, Jetpack Compose) |
| [`ios/`](ios/) | iOS app (Swift, SwiftUI); Xcode project generated with XcodeGen |
| [`openspec/`](openspec/) | Requirements, designs and task lists ([OpenSpec](https://github.com/Fission-AI/OpenSpec)) |
| [`server/`](server/) | The counter for the optional play counts (Cloudflare Worker, TypeScript) |
| [`scripts/`](scripts/) | Build the Android libraries, the iOS XCFramework and the bindings |

## Building and testing

**Rust core** (any OS; needs a stable Rust toolchain):

```sh
cd core
cargo test                          # unit, property and integration tests
cargo test --release -- --ignored   # 1,000-seed level checks and timing gate
cargo clippy --all-targets -- -D warnings
```

**Android** (Android Studio, NDK, `cargo-ndk`): see [`android/README.md`](android/README.md).

```sh
cd android
./gradlew testDebugUnitTest          # ViewModel tests
./gradlew connectedDebugAndroidTest  # UI tests on a device or emulator
```

**iOS** (macOS, Xcode, XcodeGen): see [`ios/README.md`](ios/README.md).

```sh
scripts/build-ios.sh                 # XCFramework + Swift bindings
cd ios && xcodegen generate          # then open Sudoku.xcodeproj
```

**Play counter** (Node.js): see [`server/README.md`](server/README.md).

```sh
cd server && npm install && npm test
```

CI runs the Rust checks and the counter's tests on Linux and the iOS unit and UI tests on
macOS simulators (including an iPhone SE in dark mode).

## How it was built

Requirements and tasks are written first as [OpenSpec](openspec/) changes: the
[MVP](openspec/changes/add-mvp-sudoku-game/) and
[difficulty levels](openspec/changes/add-difficulty-levels/). Each task in a
`tasks.md` is one commit, implemented test-first.

## License

[MIT](LICENSE)
