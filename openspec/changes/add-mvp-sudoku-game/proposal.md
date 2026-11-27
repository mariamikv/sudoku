# Change: Add MVP Sudoku game (Rust core + Compose + SwiftUI)

## Why
We want a small, polished Sudoku game on Android and iOS that shares one fast, well-tested
logic core. The reference study (Alfany et al., JAIS 2024) shows that DFS/backtracking can
both generate and check Sudoku on Android. It uses a naive solver, Java-only code, several
difficulty levels, and solution/hint buttons. Our MVP keeps the proven DFS approach,
makes it efficient (bitmasks + MRV), moves it into a shared Rust core, and cuts the
game down to its essentials.

## What Changes
- **sudoku-engine** (new): bitmask board, MRV backtracking solver with solution counting,
  randomized fill-and-dig generator that guarantees a unique solution, Medium difficulty (30–34 givens).
- **game-session** (new): state machine `Playing / Lost / Won`, 3-mistake limit, correct entries lock.
  Restart (same puzzle) is available while playing and after losing. New Game is available
  only after the game ends (lost or won).
- **game-persistence** (new): atomic write-through JSON save after every move. Restored on launch,
  so closing the app never resets the game.
- **game-screen** (new): one screen in Jetpack Compose and SwiftUI. Board, number pad,
  mistakes counter, and a Restart button while playing. A game-over popup (Restart / New Game)
  and a win popup (New Game). A wrong digit triggers a vibration and is shown in red.
- Rust core exposed to both platforms via UniFFI. Build scripts produce Android `.so` files and an iOS XCFramework.

### Explicitly out of scope (MVP)
Difficulty selection, timer, notes/pencil marks, undo, hints / auto-solve button,
statistics, leaderboard, sound, settings (including a haptics toggle), multiplayer.

## Impact
- Affected specs: `sudoku-engine`, `game-session`, `game-persistence`, `game-screen` (all new).
- Affected code: new `core/`, `android/`, `ios/`, `scripts/` trees (greenfield repo).
- Risks: building cross-platform native libraries (NDK / Xcode toolchains), and the
  UniFFI version needing to match across the generated bindings.
