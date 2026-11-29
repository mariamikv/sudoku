# Design: add-difficulty-levels

## Context
`solver.rs` is a fast backtracking solver (bitmasks + MRV + naked singles). It is the right tool
to prove a puzzle has exactly one solution. It says nothing about how hard the puzzle is for a
person. `generator.rs` digs clues at random down to 30–34 givens and calls the result "Medium".

## Goals / Non-goals
- **Goals:** a reliable level for each puzzle, chosen by the player; generation on the device
  that stays within budget; no lost games when the app updates.
- **Non-goals:** a full SE-style numeric rating, chain or coloring techniques, hints in the UI.

## Decisions

### 1. Technique tiers
| Tier | Techniques (applied in this order inside a tier) |
|---|---|
| Easy | naked single, hidden single |
| Medium | locked candidates (pointing, claiming), naked pair, hidden pair |
| Hard | naked triple, hidden triple, X-Wing, Swordfish, XY-Wing |
| *Unrated* | anything still unsolved after all of the above → rejected by the generator |

The **grade** is the highest tier the solver used. `Difficulty` maps one-to-one to the first
three tiers. Naked and hidden *quads* are left out on purpose. They are rare and hard to spot,
so a puzzle that needs one is rejected rather than labelled Hard.

### 2. Grader algorithm
- State: the `Board` plus a `[u16; 81]` candidate mask per cell. Eliminations (from pairs,
  X-Wing and so on) are stored in this mask; they are not derived from the board.
- Loop: try the techniques from easiest to hardest. Apply the **first** one that places a
  digit or removes a candidate, record its tier, then restart from the easiest technique. Stop
  when the board is solved (graded) or nothing applies (Unrated).
- This "always use the easiest step" rule is what makes the grade reflect a human solve path.
- Output: `Grade { difficulty: Option<Difficulty>, steps: Vec<Step> }`. `steps` (technique +
  affected cells) is kept so hints can reuse it later. Tests also use it to check each
  technique fires where expected.
- The grader never guesses. It assumes a unique solution, and the generator guarantees one
  through `count_solutions` before grading.

### 3. Generation: grading while digging
```
loop (max N attempts per level):
    grid  = random_full_grid()
    order = shuffled cells (180°-symmetric pairs where possible, as today)
    for cell(s) in order:
        remove; if count_solutions(limit=2) != 1 → put back; continue
        g = grade(board)
        if g is Unrated or g > target → put back; continue
        if g == target and givens in range(target) → accept
    keep the best attempt (grade == target, givens closest to range)
```
- Per-level clue ranges (a soft second guard; the grade decides the level):
  Easy 36–45, Medium 30–35, Hard 25–31. These are starting values, tuned by the property tests.
- Max attempts: Easy and Medium 5 (as today), Hard 20. If no attempt reaches the exact grade,
  return the attempt whose grade is closest **below** the target. Never return one above the
  target or Unrated. The property test bounds how often this fallback happens.
- Cost: one grade per accepted removal (~50 per puzzle). Each grade is microseconds, so the
  cost is dominated by retries for Hard.

**Alternatives considered:** a bundled puzzle bank (instant, exact, but repeats over time and
adds a build step). Hybrid live + bank (two code paths). Both were rejected in brainstorming in
favour of generating everything on the device.

### 4. Performance targets (release, ~2020 mid-range phone; CI gate = 4x stricter)
| | Phone p95 | CI p95 |
|---|---|---|
| Generate Easy | < 50 ms | < 12 ms |
| Generate Medium | < 50 ms | < 12 ms |
| Generate Hard | < 300 ms | < 75 ms |
| Grade one puzzle | < 1 ms | < 0.25 ms |
| Solve (unchanged) | < 1 ms | < 0.25 ms |

If Hard misses its target, the first fix to try is incremental candidate updates in the grader.
A second option is grading only after every k-th removal once givens are above the range.

### 5. API and FFI
- `sudoku_core::Difficulty { Easy, Medium, Hard }` (serde: lowercase strings).
- `generator::generate(difficulty, &mut rng) -> Puzzle`. `generate_seeded(difficulty, seed)`.
  `Puzzle` gains a `difficulty` field.
- `Game::new_game(difficulty)`. `GameSnapshot { difficulty, last_difficulty, .. }`.
- UniFFI: `enum Difficulty`, `GameController.new_game(difficulty: Difficulty)`, and the new
  snapshot fields. The UIs receive `last_difficulty` for preselection and never compute it.

### 6. Save format v2
```json
{"version":2,"difficulty":"hard","last_difficulty":"hard",
 "puzzle":"…","solution":"…","entries":"…","mistakes":1,"status":"playing"}
```
- Loading `version: 1` → same fields, `difficulty = last_difficulty = medium`. The file is
  rewritten as v2 on the next save.
- Unknown versions (> 2) still count as corrupt (existing rule): start a fresh game at
  `medium`, or at `last_difficulty` when that field is readable.

### 7. UI
- Header: the title, then the level name from `snapshot.difficulty`, then `Mistakes: n/3`.
- **New Game** (only in the Lost and Won popups, per the existing action table) opens a modal
  level sheet with three buttons, the `last_difficulty` one highlighted, plus Cancel (back to
  the popup). Picking a level starts generation under the existing progress overlay.
- Android: a `ModalBottomSheet`. iOS: a `.confirmationDialog` or sheet, built as part of task 7.x.

## Risks / Trade-offs
- **Grader bugs make puzzles harder than their label.** Mitigation: per-technique tests on
  reference grids, and a property test that every Easy puzzle is solved by singles alone.
- **Hard is slow on old phones.** Mitigation: the CI gate, the fallback rule, and the progress overlay.
- **Clue ranges may fight the grade** (e.g. a Hard puzzle at 33 givens). The grade wins, and
  the ranges get tuned from the 1,000-seed property run.

## Open Questions
- Exact clue ranges per level: settled during implementation from the property-test distribution.
