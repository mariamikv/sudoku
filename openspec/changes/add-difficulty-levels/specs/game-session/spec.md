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
Every intent SHALL return an immutable `GameSnapshot` containing: 81 cell values,
81 given flags, the selected cell (optional), mistakes, max mistakes (3), status,
available actions, `last_error` (optional), `error_seq` (a counter that goes up on every
wrong entry, so the UI can fire feedback once per mistake), per-digit remaining counts (to dim
completed digits on the keypad), `difficulty` (the current game's level) and
`last_difficulty` (the level to preselect for the next New Game). The snapshot SHALL NOT
expose the solution.

#### Scenario: Solution stays hidden
- **WHEN** the UI receives any snapshot
- **THEN** the values of empty cells are 0, and no field reveals the solution

#### Scenario: Difficulty reported
- **WHEN** a Medium game is in progress
- **THEN** every snapshot reports difficulty Medium
