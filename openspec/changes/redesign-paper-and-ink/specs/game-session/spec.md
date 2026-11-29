## ADDED Requirements

### Requirement: Erase
The core SHALL offer an `erase` intent. While `Playing`, it SHALL clear the wrong digit in the
selected cell. It SHALL be ignored (unchanged snapshot) when there is no selection, the cell is
empty, a given or a correct digit, or the status is not `Playing`. Erasing SHALL NOT change the
mistake count, `last_error` or `error_seq`.

#### Scenario: Erase a wrong digit
- **WHEN** the selected cell holds a wrong 2 and the player erases
- **THEN** the cell is empty, its wrong flag is cleared, and mistakes are unchanged

#### Scenario: Erase never removes a correct digit
- **WHEN** the selected cell holds a correct digit or a given and the player erases
- **THEN** nothing changes

#### Scenario: Erase after losing
- **WHEN** the status is `Lost` and the player erases a wrong digit
- **THEN** nothing changes

## MODIFIED Requirements

### Requirement: Game State Machine
The core SHALL always be in exactly one of four statuses: `NoGame` (no game exists yet),
`Playing`, `Lost` (mistake limit reached) or `Won` (board completed). Only `Playing` accepts
digit entries, erasing and cell changes. In `NoGame`, selecting, entering, erasing and
restarting SHALL be ignored, and the snapshot SHALL show an empty board with no givens.

#### Scenario: Fresh game
- **WHEN** a new game starts
- **THEN** the status is `Playing`, mistakes = 0, and only the givens are filled

#### Scenario: No game yet
- **WHEN** the core starts with no saved game
- **THEN** the status is `NoGame`, all 81 cells are 0, and the only available action is `NewGame`

### Requirement: Digit Entry and Mistakes
When the player enters digit `d` while `Playing` into a non-given cell that is empty or holds a
wrong digit:
- If `d` equals the solution digit, the cell SHALL be filled with `d` and locked, and any wrong
  digit there SHALL be cleared. Correct entries cannot be changed.
- Otherwise the cell SHALL hold `d` marked as wrong (replacing any earlier wrong digit), the
  mistake counter SHALL go up by 1, and the snapshot SHALL report the last wrong entry
  (cell + digit) so the UI can give feedback.
- Entering the same digit that is already the cell's wrong digit SHALL be ignored.

The maximum number of mistakes SHALL be 3.

#### Scenario: Correct entry
- **WHEN** the player enters the solution digit into an empty cell
- **THEN** the cell is filled, it can no longer be changed, and mistakes are unchanged

#### Scenario: Wrong entry
- **WHEN** the player enters a digit that differs from the solution digit
- **THEN** the cell shows that digit marked wrong, mistakes go up by 1, and `last_error` names that cell and digit

#### Scenario: Correct digit over a wrong one
- **WHEN** a cell holds a wrong 2 and the player enters the solution digit
- **THEN** the cell holds the correct digit, is no longer marked wrong, and mistakes are unchanged

#### Scenario: Another wrong digit over a wrong one
- **WHEN** a cell holds a wrong 2 and the player enters a wrong 3
- **THEN** the cell shows 3 marked wrong and mistakes go up by 1

#### Scenario: Same wrong digit again
- **WHEN** a cell holds a wrong 2 and the player enters 2 again
- **THEN** nothing changes and no mistake is counted

#### Scenario: Entry into a filled cell
- **WHEN** the player enters a digit into a given or an already-correct cell
- **THEN** nothing changes and no mistake is counted

### Requirement: Available Actions per Status
The core SHALL report which actions are available, based only on the status:

| Status | Available actions |
|---|---|
| `NoGame` | `NewGame` |
| `Playing` | `Restart`, `NewGame` |
| `Lost` | `Restart`, `NewGame` |
| `Won` | `NewGame` |

Calling an intent that is not available in the current status SHALL be ignored and return
the unchanged snapshot.

#### Scenario: New Game during play
- **WHEN** `new_game` is called while `Playing`
- **THEN** the current game is replaced by a new puzzle with mistakes = 0 and status `Playing`

#### Scenario: Restart is blocked after winning
- **WHEN** `restart` is called while `Won`
- **THEN** the snapshot is unchanged

### Requirement: Losing
When the mistake counter reaches 3, the status SHALL become `Lost`. The board SHALL then
reject all entries and erasing, keep its wrong digits visible, and the available actions SHALL
be **Restart** and **New Game**.

#### Scenario: Third mistake
- **WHEN** the player makes a wrong entry while mistakes = 2
- **THEN** mistakes = 3, the status is `Lost`, the wrong digit stays on the board, and the available actions are `Restart` and `NewGame`

### Requirement: Restart
Restart SHALL be available while `Playing` and while `Lost`. It SHALL reset the **same puzzle**:
all player entries and wrong digits are cleared, mistakes are set to 0, the selection is
cleared, and the status becomes `Playing`. The givens and the solution are unchanged.

#### Scenario: Restart after losing
- **WHEN** the player taps Restart while `Lost`
- **THEN** the board shows the same givens with no entries and no wrong digits, mistakes = 0, and the status is `Playing`

#### Scenario: Restart during play
- **WHEN** the player taps Restart while `Playing` with 15 entries and 2 mistakes
- **THEN** the board shows the same givens with no entries, mistakes = 0, and the status is `Playing`

### Requirement: Winning
When every non-given cell holds its correct digit, the status SHALL become `Won`. Wrong digits
SHALL NOT count as filled. The board SHALL then reject all entries, and the only available
action SHALL be **New Game** (Restart is not offered once the puzzle is solved).

#### Scenario: Last cell filled
- **WHEN** the player correctly fills the last empty cell
- **THEN** the status is `Won` and the available action is `NewGame`

#### Scenario: Wrong digit blocks the win
- **WHEN** every cell is filled but one holds a wrong digit
- **THEN** the status is still `Playing`

### Requirement: New Game
New Game SHALL be available in every status: `NoGame`, `Playing`, `Lost` and `Won`. It SHALL
take a `Difficulty`, generate a fresh puzzle of that level (see sudoku-engine) and replace the
current session: mistakes = 0, no wrong digits, status `Playing`, no selection. The chosen level
SHALL become the session's `difficulty` and the remembered `last_difficulty`.

#### Scenario: New game after winning
- **WHEN** the player starts a New Game at Hard while `Won`
- **THEN** a different puzzle is shown with mistakes = 0, status `Playing` and difficulty Hard

#### Scenario: New game after losing
- **WHEN** the player starts a New Game at Easy while `Lost`
- **THEN** a different puzzle is shown with mistakes = 0, status `Playing` and difficulty Easy

#### Scenario: New game replaces a game in progress
- **WHEN** the player starts a New Game at Medium while `Playing` with 20 entries and 1 mistake
- **THEN** a different puzzle is shown with no entries, mistakes = 0 and status `Playing`

#### Scenario: First game
- **WHEN** the player starts a New Game while `NoGame`
- **THEN** a puzzle of the chosen level is shown with status `Playing`

#### Scenario: Level remembered
- **WHEN** the player starts a New Game at Hard and later wins
- **THEN** the snapshot's `last_difficulty` is Hard

### Requirement: Snapshot API
Every intent SHALL return an immutable `GameSnapshot` with the board (81 cell values showing
givens, correct digits and wrong digits; 81 given flags; 81 wrong flags; the optional selected
cell), mistakes and max mistakes (3), status, available actions, error feedback (`last_error`,
`error_seq`), per-digit remaining counts, and the levels (`difficulty` of the current game,
`last_difficulty`, the last level picked). The remaining count for a digit SHALL count only
givens and correct digits. The snapshot SHALL NOT expose the solution.

#### Scenario: One feedback per mistake
- **WHEN** the player enters two different wrong digits in a row into the same cell
- **THEN** `error_seq` goes up each time, so the UI fires the feedback once per mistake

#### Scenario: Completed digits
- **WHEN** all nine 5s are on the board as givens or correct digits
- **THEN** the remaining count for 5 is 0, so the keypad can show it as completed

#### Scenario: Wrong digits do not count as placed
- **WHEN** a wrong 5 is on the board and eight 5s are correct
- **THEN** the remaining count for 5 is 1

#### Scenario: Wrong digit flagged
- **WHEN** a cell holds a wrong 2
- **THEN** the snapshot's value for that cell is 2 and its wrong flag is true

#### Scenario: Solution stays hidden
- **WHEN** the UI receives any snapshot
- **THEN** the values of empty cells are 0, and no field reveals the solution

#### Scenario: Difficulty reported
- **WHEN** a Medium game is in progress
- **THEN** every snapshot reports difficulty Medium
