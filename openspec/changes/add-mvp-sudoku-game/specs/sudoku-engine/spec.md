## Purpose

The puzzle engine shared by both apps: the board model and its constraint checks, the solver that proves a puzzle has exactly one solution, and the generator that creates puzzles.

## ADDED Requirements

### Requirement: Board Model
The engine SHALL represent a puzzle as 81 cells indexed 0..80 (row-major). Each cell holds
a value 0..9, where 0 means empty. The engine SHALL mark each cell as either a given (clue)
or player-editable.

#### Scenario: Index mapping
- **WHEN** a cell at row `r` and column `c` (both 0..8) is addressed
- **THEN** its index is `r * 9 + c` and its box is `(r / 3) * 3 + c / 3`

### Requirement: Constraint Validation
The engine SHALL report whether placing digit `d` at a cell is consistent with the
Sudoku constraints (no repeat of `d` in the cell's row, column or 3x3 box). The check
SHALL take constant time, using per-row, per-column and per-box bitmasks.

#### Scenario: Conflict in box
- **WHEN** digit 5 already appears in box 4 and the player checks placing 5 in another cell of box 4
- **THEN** the engine reports the placement as conflicting

### Requirement: Solver
The engine SHALL provide a depth-first backtracking solver that:
- keeps candidate bitmasks for rows, columns and boxes;
- branches on the empty cell with the fewest candidates (MRV heuristic);
- fills forced cells (exactly one candidate) without branching;
- can stop early once it has found a configurable number of solutions (`limit`).

#### Scenario: Solve a valid puzzle
- **WHEN** the solver runs on a Medium puzzle with a unique solution
- **THEN** it returns that solution, and the solution satisfies every row, column and box constraint

#### Scenario: Detect multiple solutions
- **WHEN** `count_solutions(board, limit = 2)` runs on a grid that has more than one solution
- **THEN** it returns 2 and stops searching

#### Scenario: Detect no solution
- **WHEN** the solver runs on a contradictory grid
- **THEN** it returns 0 solutions without panicking

### Requirement: Puzzle Generation
The engine SHALL generate a puzzle in two phases: **fill** a complete, valid grid with
randomized DFS, then **dig** clues out in random order while the puzzle keeps exactly one
solution, until the target clue count is reached. The generator SHALL accept an optional
seed so tests are deterministic.

#### Scenario: Randomized fill
- **WHEN** a grid is filled
- **THEN** candidate digits are shuffled at each DFS step, and the three diagonal boxes may be filled first from random permutations, because they are independent

#### Scenario: Removal keeps the solution unique
- **WHEN** a clue (or its 180°-symmetric pair) is removed while digging
- **THEN** the removal is kept only if `count_solutions(limit = 2) == 1` still holds afterwards

#### Scenario: Unique solution guaranteed
- **WHEN** a puzzle is generated
- **THEN** `count_solutions(puzzle, limit = 2)` returns exactly 1

#### Scenario: Givens match the solution
- **WHEN** a puzzle and its solution are generated together
- **THEN** every given cell's value equals the solution value at the same index

#### Scenario: Deterministic with seed
- **WHEN** two puzzles are generated with the same seed
- **THEN** both puzzles and both solutions are identical

### Requirement: Medium Difficulty
The engine SHALL produce Medium puzzles with between 30 and 34 givens, inclusive. If digging
stops above 34 givens (every remaining removal would break uniqueness), the generator SHALL
retry with a new grid. It SHALL try at most 5 times and then accept the best result found.

#### Scenario: Clue count in range
- **WHEN** 1,000 Medium puzzles are generated with different seeds
- **THEN** at least 99% have 30–34 givens and 100% have 36 givens or fewer

### Requirement: Performance
The engine SHALL meet these targets in release builds on a mid-range phone (~2020 class).
The CI benchmark checks the same targets on desktop, with a 4x safety factor.
- Solving a Medium puzzle: p95 under 1 ms.
- Generating a Medium puzzle (fill + dig): p95 under 50 ms.

#### Scenario: Benchmark gate
- **WHEN** the `criterion` benchmarks run in CI
- **THEN** p95 generation time is under 12 ms and p95 solve time is under 0.25 ms on the CI runner, or the build fails
