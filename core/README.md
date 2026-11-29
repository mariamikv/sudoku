# Sudoku core (Rust)

Shared game logic for the Android (Jetpack Compose) and iOS (SwiftUI) apps.
Specs: [`add-mvp-sudoku-game`](../openspec/changes/add-mvp-sudoku-game/) and
[`add-difficulty-levels`](../openspec/changes/add-difficulty-levels/).

| Module | What it does |
|---|---|
| `board` | 9x9 grid with row/column/box bitmasks: O(1) placement checks |
| `solver` | DFS backtracking + MRV + naked singles; `solve`, `count_solutions(limit)` |
| `grader` | Human-style technique solver: grades a puzzle Easy / Medium / Hard by the hardest technique it needs |
| `generator` | Random full grid → dig to a minimal unique puzzle → fill back until the grade matches the level |
| `session` | Rules: Playing/Lost/Won, 3 mistakes, Restart/New Game availability, `GameSnapshot` |
| `store` | Versioned `game.json`, atomic write (tmp + fsync + rename), validation on load |
| `game` | `Game` = session + write-through save; the type the FFI layer will wrap |

## Crates

| Crate | Role |
|---|---|
| `sudoku-core` | Pure Rust logic (modules above) |
| `sudoku-ffi` | UniFFI wrapper: `GameController` (thread-safe) → `GameSnapshot`; builds `cdylib` (Android) + `staticlib` (iOS) |
| `uniffi-bindgen` | The bindgen CLI pinned to the same UniFFI version (`=0.33.0`) |

## Mobile API (generated)

```kotlin
// Kotlin: io.github.mariamikv.sudoku.core
val game = GameController(context.filesDir.absolutePath)
var s: GameSnapshot = game.select(40u)   // also: enter(d), restart(), newGame(Difficulty.HARD), snapshot()
```
```swift
// Swift (SudokuCore.swift + SudokuCore.xcframework)
let game = GameController(storageDir: appSupportURL.path)
var s = game.enter(digit: 5)
```
`GameSnapshot`: `cells`, `givens`, `selected`, `mistakes`, `maxMistakes`, `status`,
`actions`, `lastError`, `errorSeq`, `remaining`, `difficulty`, `lastDifficulty`. Call
`newGame(difficulty)` off the main thread (Hard can take up to ~300 ms on a slow phone).

## Building for mobile

```sh
scripts/build-android.sh [debug|release]     # Gradle builds the .so files + Kotlin bindings itself
scripts/build-ios.sh                         # macOS + Xcode → XCFramework + Swift bindings
scripts/gen-bindings.sh [kotlin|swift|all]   # bindings only, for reading or iOS (any OS)
```
Generated bindings, `.so` files and the XCFramework are git-ignored and rebuilt from the Rust sources.

## Commands

```sh
cargo test                                   # unit + integration + property tests
cargo test --release -- --ignored            # 1,000-seed checks per level + timing gate
cargo bench --bench engine                   # criterion benchmarks
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Measured (desktop, release)

| | Measured | Spec budget |
|---|---|---|
| Generate Easy puzzle | p95 1.9 ms | < 12 ms on CI (< 50 ms on a phone) |
| Generate Medium puzzle | p95 18.5 ms | < 25 ms on CI (< 100 ms on a phone) |
| Generate Hard puzzle | p95 26 ms | < 75 ms on CI (< 300 ms on a phone) |
| Grade a puzzle | p95 0.15 ms | < 0.25 ms on CI (< 1 ms on a phone) |
| Solve a puzzle | p95 18 µs | < 0.25 ms on CI (< 1 ms on a phone) |

## Windows note

On the `x86_64-pc-windows-gnu` toolchain, keep the pinned dev-dependency
versions in `Cargo.lock` (see the comment in `Cargo.toml`). The library itself
has no such issue, and Android/iOS builds are unaffected.
