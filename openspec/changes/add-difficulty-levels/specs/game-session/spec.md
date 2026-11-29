## MODIFIED Requirements

### Requirement: New Game
New Game SHALL be available only while `Won` or `Lost`, never while `Playing`. It SHALL take
a `Difficulty`, generate a fresh puzzle of that level (see sudoku-engine) and replace the
current session: mistakes = 0, status `Playing`, no selection. The chosen level SHALL become
the session's `difficulty` and the remembered `last_difficulty`.

#### Scenario: New game after winning
- **WHEN** the player starts a New Game at Hard while `Won`
- **THEN** a different puzzle is shown with mistakes = 0, status `Playing` and difficulty Hard

#### Scenario: New game after losing
- **WHEN** the player starts a New Game at Easy while `Lost`
- **THEN** a different puzzle is shown with mistakes = 0, status `Playing` and difficulty Easy

#### Scenario: Level remembered
- **WHEN** the player starts a New Game at Hard and later wins
- **THEN** the snapshot's `last_difficulty` is Hard

### Requirement: Snapshot API
Every intent SHALL return an immutable `GameSnapshot` with the board (81 cell values,
81 given flags, the optional selected cell), mistakes and max mistakes (3), status,
available actions, error feedback (`last_error`, `error_seq`), per-digit remaining counts,
and the levels (`difficulty` of the current game, `last_difficulty` to preselect for the
next New Game). The snapshot SHALL NOT expose the solution.

#### Scenario: One feedback per mistake
- **WHEN** the player enters the same wrong digit twice in a row
- **THEN** `error_seq` goes up each time, so the UI fires the feedback once per mistake

#### Scenario: Completed digits
- **WHEN** all nine 5s are on the board
- **THEN** the remaining count for 5 is 0, so the keypad can dim it

#### Scenario: Solution stays hidden
- **WHEN** the UI receives any snapshot
- **THEN** the values of empty cells are 0, and no field reveals the solution

#### Scenario: Difficulty reported
- **WHEN** a Medium game is in progress
- **THEN** every snapshot reports difficulty Medium
