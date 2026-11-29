## ADDED Requirements

### Requirement: Technique Grader
The engine SHALL provide a human-style solver that works on per-cell candidate masks and
never guesses. It SHALL repeatedly apply the easiest technique that places a digit or
removes a candidate, restarting from the easiest technique after each step. Techniques
and their tiers:
- **Easy:** naked single, hidden single;
- **Medium:** locked candidates (pointing and claiming), naked pair, hidden pair;
- **Hard:** naked triple, hidden triple, X-Wing, Swordfish, XY-Wing.

The grade of a puzzle SHALL be the highest tier used to solve it. A puzzle the grader
cannot finish SHALL be graded *Unrated*. The grader SHALL also return the ordered list
of steps (technique and affected cells).

#### Scenario: Singles-only puzzle
- **WHEN** a puzzle that naked and hidden singles alone can solve is graded
- **THEN** its grade is Easy and every step is a single

#### Scenario: Puzzle needing a pair
- **WHEN** a puzzle that gets stuck after singles but is solved once a naked pair elimination is applied is graded
- **THEN** its grade is Medium and the steps include a naked pair

#### Scenario: Puzzle needing an X-Wing
- **WHEN** a reference puzzle that needs an X-Wing (and no harder technique) is graded
- **THEN** its grade is Hard

#### Scenario: Puzzle beyond Hard
- **WHEN** a puzzle that cannot be finished with the listed techniques is graded
- **THEN** its grade is Unrated and the grader returns without panicking

#### Scenario: Easiest step first
- **WHEN** a hidden single and an X-Wing are both available
- **THEN** the grader applies the hidden single first

### Requirement: Difficulty Levels
The engine SHALL offer three levels, `Easy`, `Medium` and `Hard`, which map to the grader
tiers of the same name. A generated puzzle for a level SHALL have a grade equal to that
level, a unique solution, and a clue count inside the level's range (starting values:
Easy 36–45, Medium 30–35, Hard 25–31). The generator SHALL never return an Unrated
puzzle or one graded above the requested level. If no attempt within the retry limit
(Easy and Medium 5, Hard 20) reaches the exact grade, it SHALL return the attempt
graded closest below the requested level.

#### Scenario: Exact grade
- **WHEN** 1,000 puzzles per level are generated with different seeds
- **THEN** for each level at least 99% are graded exactly at that level, and 100% are graded at or below it

#### Scenario: Never too hard
- **WHEN** any Easy puzzle is generated
- **THEN** the grader solves it with singles only

#### Scenario: Deterministic per level
- **WHEN** two puzzles are generated with the same level and seed
- **THEN** both puzzles and solutions are identical

### Requirement: Grading During Generation
The dig phase SHALL grade the board after each removal that keeps the solution unique. It
SHALL undo a removal that makes the grade Unrated or higher than the target level. It SHALL
stop as soon as the grade equals the target and the clue count is in the level's range.

#### Scenario: Overshoot rolled back
- **WHEN** removing a clue while generating an Easy puzzle would make the board need a pair
- **THEN** that clue is put back and digging continues with other cells

## MODIFIED Requirements

### Requirement: Puzzle Generation
The engine SHALL generate a puzzle for a requested `Difficulty` in two phases:
1. **Fill:** build a complete, valid grid with randomized DFS. Candidate digits are shuffled
   at each step. As a shortcut, the three diagonal boxes may be filled first from random
   permutations, because they are independent.
2. **Dig:** visit cells in random order and remove each clue (or its 180°-symmetric pair)
   only if `count_solutions(limit = 2) == 1` still holds afterwards, and only if the
   grade stays at or below the target (see Grading During Generation). Stop when the
   target grade and clue range are reached.

The generator SHALL accept an optional seed so tests are deterministic. The returned
puzzle SHALL carry the difficulty it was generated for.

#### Scenario: Unique solution guaranteed
- **WHEN** a puzzle of any level is generated
- **THEN** `count_solutions(puzzle, limit = 2)` returns exactly 1

#### Scenario: Givens match the solution
- **WHEN** a puzzle and its solution are generated together
- **THEN** every given cell's value equals the solution value at the same index

#### Scenario: Deterministic with seed
- **WHEN** two puzzles are generated with the same level and seed
- **THEN** both puzzles and both solutions are identical

### Requirement: Performance
The engine SHALL meet these targets in release builds on a mid-range phone (~2020 class).
The CI benchmark checks the same targets on desktop, with a 4x safety factor.
- Solving a puzzle: p95 under 1 ms.
- Grading a puzzle: p95 under 1 ms.
- Generating an Easy or Medium puzzle (fill + dig + grading): p95 under 50 ms.
- Generating a Hard puzzle: p95 under 300 ms.

#### Scenario: Benchmark gate
- **WHEN** the `criterion` benchmarks run in CI
- **THEN** p95 times are under 0.25 ms for solving and grading, 12 ms for Easy and Medium generation, and 75 ms for Hard generation on the CI runner, or the build fails

## REMOVED Requirements

### Requirement: Medium Difficulty
**Reason**: Clue count alone does not reflect how hard a puzzle feels. It is replaced by
Difficulty Levels, which use the technique grade plus a clue range for each level.
**Migration**: `generate_medium(rng)` becomes `generate(Difficulty::Medium, rng)`. Medium
puzzles may now have up to 35 givens, and they always need at least one Medium technique.
