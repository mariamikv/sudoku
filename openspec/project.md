# Project Context

## Purpose
A minimal, offline Sudoku mobile game for Android and iOS. The MVP has one difficulty
(Medium) and one screen: a 9x9 board, a number pad, a mistakes counter, and two
contextual buttons, **Restart** and **New Game**. Game progress survives the app being closed.

## Tech Stack
- **Core logic:** Rust (stable, edition 2021). One shared crate holds the puzzle
  generator, solver, rules, game state machine and persistence.
- **Bindings:** [UniFFI](https://mozilla.github.io/uniffi-rs/) generates the Kotlin and Swift APIs from the Rust crate.
- **Android:** Kotlin, Jetpack Compose (Material 3), `ViewModel` + `StateFlow`, minSdk 26.
  Native library built with `cargo-ndk` (arm64-v8a, armeabi-v7a, x86_64).
- **iOS:** Swift 5.9+, SwiftUI, `@Observable` / `ObservableObject`, iOS 16+.
  Native library shipped as an XCFramework (aarch64-apple-ios, aarch64-apple-ios-sim, x86_64-apple-ios).
- **Serialization:** `serde` + `serde_json` (versioned save format).
- **RNG:** `rand` with `SmallRng`; seedable, so generation can be reproduced in tests.

## Repository Layout
```
sudoku/
├── openspec/                 # specs and change proposals (this folder)
├── core/                     # Cargo workspace
│   ├── sudoku-core/          # pure Rust: board, solver, generator, game, store
│   ├── sudoku-ffi/           # UniFFI wrapper (cdylib + staticlib)
│   └── uniffi-bindgen/       # bindgen CLI pinned to the same UniFFI version
├── android/                  # Gradle project, :app module (Compose)
├── ios/                      # Xcode project (SwiftUI)
├── server/                   # counter for the optional play counts (Cloudflare Worker + D1)
└── scripts/                  # build-android.sh, build-ios.sh, gen-bindings.sh
```

## Project Conventions

### Code Style
- Rust: `rustfmt` defaults, `clippy -D warnings`. No `unsafe` in `sudoku-core`.
- Kotlin: ktlint / official Kotlin style. Swift: swift-format defaults.
- UI layers hold **no game rules**. Every rule decision happens in Rust; the UIs only
  render a `GameSnapshot` and forward user intents.

### Architecture Patterns
- **Shared core, thin native shells.** Rust exposes one `GameController` object.
  Every intent (`select`, `enter`, `restart`, `new_game`) returns a fresh immutable
  `GameSnapshot` for the UI to render.
- **Unidirectional data flow** on both platforms: intent → core → snapshot → UI state.
- **Persist on every state change** (write-through, atomic file replace). The app keeps
  no separate in-memory-only state that a process kill could lose.

### Testing Strategy
- Rust unit tests for the solver, generator (uniqueness, clue count), rules and serialization.
- Property tests (`proptest`): every generated puzzle has exactly one solution and its
  givens agree with that solution.
- Benchmarks (`criterion`): generation and solve times measured against the performance targets.
- Android: ViewModel unit tests, plus Compose UI tests for the button visibility rules.
- iOS: XCTest for the view model, plus a basic XCUITest for the same flows.

### Git Workflow
- Trunk-based development: short-lived feature branches named after the OpenSpec change id
  (e.g. `add-mvp-sudoku-game`).
- A change is archived (`openspec archive <id>`) only after it ships.

## Domain Context
- Board: 81 cells in 9 rows, 9 columns and 9 boxes (3x3). Each row, column and box
  holds each of the digits 1–9 exactly once.
- **Given** = pre-filled clue cell (read-only). **Entry** = digit the player placed.
- A valid puzzle has **exactly one** solution. So "correct digit" means "equals the
  stored solution digit".
- **Medium** in this project means 30–34 givens (47–51 blanks) and a unique solution.

## Important Constraints
- The game works fully offline. No accounts, no ads, no identifiers.
- The only network use is the optional play counts: off until the player turns them on, sent to
  our own counter, which keeps daily totals only. Anything more needs a new decision by the owner
  and a Privacy Policy change before release.
- Generating a new puzzle must not block the UI thread.
- The save file is small (< 4 KB) and has a version field for future migrations.

## External Dependencies
At runtime only the play counter (`server/`, Cloudflare), and only for players who share play counts.
Build tooling: Rust toolchain + targets, `cargo-ndk`, Android NDK,
Xcode, `uniffi-bindgen`.

## Reference
- Alfany et al., *Completing Sudoku Games Using the Depth First Search Algorithm*,
  JAIS 9(1) 2024, pp. 88–100. Its baseline DFS/backtracking solver and its
  "fill the grid, then remove cells by difficulty quota" generator are the starting
  point. `changes/add-mvp-sudoku-game/design.md` describes how this project improves on them.
