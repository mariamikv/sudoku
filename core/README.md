# Sudoku core (Rust)

Shared game logic for the Android (Jetpack Compose) and iOS (SwiftUI) apps.
Spec: [`openspec/changes/add-mvp-sudoku-game`](../openspec/changes/add-mvp-sudoku-game/).

| Module | What it does |
|---|---|
| `board` | 9x9 grid with row/column/box bitmasks: O(1) placement checks |
| `solver` | DFS backtracking + MRV + naked singles; `solve`, `count_solutions(limit)` |
| `generator` | Random full grid → symmetric dig keeping a unique solution; Medium = 30–34 givens |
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
var s: GameSnapshot = game.select(40u)   // also: enter(d), restart(), newGame(), snapshot()
```
```swift
// Swift (SudokuCore.swift + SudokuCore.xcframework)
let game = GameController(storageDir: appSupportURL.path)
var s = game.enter(digit: 5)
```
`GameSnapshot`: `cells`, `givens`, `selected`, `mistakes`, `maxMistakes`, `status`,
`actions`, `lastError`, `errorSeq`, `remaining`. Call `newGame()` off the main thread.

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
cargo test --release -- --ignored            # 1,000-seed clue-range check + timing gate
cargo bench --bench engine                   # criterion benchmarks
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Measured (desktop, release)

| | p95 / mean | Spec budget |
|---|---|---|
| Generate Medium puzzle | p95 0.19 ms, mean 78 µs | < 12 ms on CI (< 50 ms on a phone) |
| Solve Medium puzzle | p95 10 µs, mean 5.6 µs | < 0.25 ms on CI (< 1 ms on a phone) |

## Windows note

On the `x86_64-pc-windows-gnu` toolchain, keep the pinned dev-dependency
versions in `Cargo.lock` (see the comment in `Cargo.toml`). The library itself
has no such issue, and Android/iOS builds are unaffected.
