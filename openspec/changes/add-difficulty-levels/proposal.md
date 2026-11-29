# Change: Add Easy / Medium / Hard difficulty levels with technique-based grading

## Why
The MVP sets "Medium" by clue count alone (30–34 givens). The MVP design already lists this
as a known weakness: two 32-clue puzzles can differ a lot in how hard they feel. One can be
solvable with singles, while another needs pairs or an X-Wing. Players also can't choose a level.

This change grades each puzzle the way a person solves it: by the hardest solving technique it
*needs*. Players can pick Easy, Medium or Hard when starting a new game. The same technique
solver can later power a hint feature.

## What Changes
- **sudoku-engine**
  - New human-style technique solver (`grader`). It always applies the easiest technique that
    makes progress, and returns the puzzle's grade: the hardest technique tier it used.
  - New `Difficulty` enum (`Easy`, `Medium`, `Hard`) mapped to technique tiers. The grade must
    match exactly: a Medium puzzle needs at least one Medium technique, and a Hard puzzle needs
    at least one Hard technique.
  - The generator grades while digging and accepts only puzzles whose grade equals the target.
    Puzzles that need guessing (beyond the Hard tier) are never produced.
  - **BREAKING (internal API):** `generate_medium` becomes `generate(difficulty, rng)`. The
    "Medium = 30–34 givens" requirement is replaced by per-level clue ranges plus the technique grade.
  - Performance targets are now per level. Hard gets a larger budget.
- **game-session:** New Game takes a `Difficulty`. The snapshot carries the current game's difficulty.
- **game-persistence:** save format v2 stores the game's difficulty and the last level picked.
  A v1 save loads as a Medium game with its progress kept.
- **game-screen:** the header shows the current level, not a fixed "Medium". **New Game** in the
  win and game-over popups opens a level sheet (Easy / Medium / Hard) with the last pick preselected.
- **FFI:** `Difficulty` enum exposed through UniFFI. `GameController.new_game(difficulty)`, and
  `GameSnapshot.difficulty` / `last_difficulty`.

### Out of scope
Hint button, Expert level / chain techniques, showing a technique breakdown to the player,
statistics per level, a bundled puzzle bank.

## Impact
- Affected specs: `sudoku-engine`, `game-session`, `game-persistence`, `game-screen` (all modified).
- Affected code: `core/sudoku-core` (new `grader.rs`, `generator.rs`, `session.rs`, `store.rs`,
  `game.rs`, benches, tests), `core/sudoku-ffi`, the Android `GameViewModel` and `ui/GameScreen.kt`,
  and the iOS views (task 7.x of `add-mvp-sudoku-game`).
- Sequencing: depends on `add-mvp-sudoku-game`. The spec deltas here modify that change's
  requirements, so archive `add-mvp-sudoku-game` first, or apply the two together.
- Risks: Hard generation time on slow phones. The p95 benchmark gate is the guard against this
  (see design). Grader correctness: a wrong technique would make an Easy puzzle feel harder than
  Easy. The guard is per-technique unit tests on known reference grids.
