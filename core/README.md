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
