## Purpose

The rules of one game: the Playing / Lost / Won states, the three-mistake limit, which actions (Restart, New Game) are available, and the snapshot the apps render. The apps hold no rules of their own.

## ADDED Requirements

### Requirement: Game State Machine
A game session SHALL always be in exactly one of three statuses:
`Playing`, `Lost` (mistake limit reached) or `Won` (board completed).
Only `Playing` accepts digit entries.

#### Scenario: Fresh game
- **WHEN** a new game starts
- **THEN** the status is `Playing`, mistakes = 0, and only the givens are filled

### Requirement: Cell Selection
The player SHALL be able to select any cell. Selecting a cell SHALL NOT change the
mistake count or the status.

#### Scenario: Select a given
- **WHEN** the player selects a given cell
- **THEN** it becomes the selected cell, and entering a digit into it is ignored

### Requirement: Digit Entry and Mistakes
When the player enters digit `d` into an empty, non-given cell while `Playing`:
- If `d` equals the solution digit, the cell SHALL be filled and locked. Correct entries cannot be changed.
- Otherwise the cell SHALL stay empty, the mistake counter SHALL go up by 1, and the
  snapshot SHALL report the last wrong entry (cell + digit) so the UI can flash it.

The maximum number of mistakes SHALL be 3.

#### Scenario: Correct entry
- **WHEN** the player enters the solution digit into an empty cell
- **THEN** the cell is filled, it can no longer be changed, and mistakes are unchanged

#### Scenario: Wrong entry
- **WHEN** the player enters a digit that differs from the solution digit
- **THEN** the cell stays empty, mistakes go up by 1, and `last_error` names that cell and digit

#### Scenario: Entry into a filled cell
- **WHEN** the player enters a digit into a given or an already-correct cell
- **THEN** nothing changes and no mistake is counted

### Requirement: Available Actions per Status
The core SHALL report which actions are available, based only on the status:

| Status | Available actions |
|---|---|
| `Playing` | `Restart` |
| `Lost` | `Restart`, `NewGame` |
| `Won` | `NewGame` |

Calling an intent that is not available in the current status SHALL be ignored and return
the unchanged snapshot.

#### Scenario: New Game is blocked during play
- **WHEN** `new_game` is called while `Playing`
- **THEN** the puzzle, entries and mistakes are unchanged

### Requirement: Losing
When the mistake counter reaches 3, the status SHALL become `Lost`. The board SHALL then
reject all entries, and the available actions SHALL be **Restart** and **New Game**.

#### Scenario: Third mistake
- **WHEN** the player makes a wrong entry while mistakes = 2
- **THEN** mistakes = 3, the status is `Lost`, and the available actions are `Restart` and `NewGame`

### Requirement: Restart
Restart SHALL be available while `Playing` and while `Lost`. It SHALL reset the **same puzzle**:
all player entries are cleared, mistakes are set to 0, the selection is cleared, and the
status becomes `Playing`. The givens and the solution are unchanged.

#### Scenario: Restart after losing
- **WHEN** the player taps Restart while `Lost`
- **THEN** the board shows the same givens with no entries, mistakes = 0, and the status is `Playing`

#### Scenario: Restart during play
- **WHEN** the player taps Restart while `Playing` with 15 entries and 2 mistakes
- **THEN** the board shows the same givens with no entries, mistakes = 0, and the status is `Playing`

### Requirement: Winning
When every cell is filled, the status SHALL become `Won`. Because only correct digits are
ever placed, a full board is always a correct board. The board SHALL then reject all entries,
and the only available action SHALL be **New Game** (Restart is not offered once the puzzle is solved).

#### Scenario: Last cell filled
- **WHEN** the player correctly fills the last empty cell
- **THEN** the status is `Won` and the available action is `NewGame`

### Requirement: New Game
New Game SHALL be available only while `Won` or `Lost`, never while `Playing`. It SHALL
generate a fresh Medium puzzle (see sudoku-engine) and replace the current session:
mistakes = 0, status `Playing`, no selection.

#### Scenario: New game after winning
- **WHEN** the player taps New Game while `Won`
- **THEN** a different puzzle is shown with mistakes = 0 and status `Playing`

#### Scenario: New game after losing
- **WHEN** the player taps New Game while `Lost`
- **THEN** a different puzzle is shown with mistakes = 0 and status `Playing`

### Requirement: Snapshot API
Every intent SHALL return an immutable `GameSnapshot` containing: 81 cell values,
81 given flags, the selected cell (optional), mistakes, max mistakes (3), status,
available actions, `last_error` (optional), `error_seq` (a counter that goes up on every
wrong entry, so the UI can fire feedback once per mistake), and per-digit remaining counts (to dim
completed digits on the keypad). The snapshot SHALL NOT expose the solution.

#### Scenario: Solution stays hidden
- **WHEN** the UI receives any snapshot
- **THEN** the values of empty cells are 0, and no field reveals the solution
