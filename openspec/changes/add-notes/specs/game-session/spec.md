## ADDED Requirements

### Requirement: Notes Mode
The core SHALL keep a notes mode, on or off, that decides what `enter` does: off, it enters a digit;
on, it changes notes. A `toggle_notes_mode` intent SHALL switch it while `Playing` and SHALL be ignored
in any other status. It SHALL be off in a new game and after Restart.

#### Scenario: Switch it on
- **WHEN** the player toggles notes mode while `Playing` and then enters 4 into an empty cell
- **THEN** the cell has note 4, holds no digit, and mistakes are unchanged

#### Scenario: Off after Restart and New Game
- **WHEN** notes mode is on and the player restarts or starts a new game
- **THEN** notes mode is off

### Requirement: Notes
Every empty cell SHALL be able to hold notes: any set of the digits 1–9. With notes mode on, `enter`
SHALL add the digit to the selected cell's notes, or remove it if it is already there. Notes SHALL NOT
change mistakes, `last_error`, `error_seq`, the remaining counts or the status.

#### Scenario: Add and remove a note
- **WHEN** notes mode is on, an empty cell is selected, and the player enters 4, then 7, then 4 again
- **THEN** the cell's notes are 7 only, and mistakes are unchanged

#### Scenario: Notes are not judged
- **WHEN** notes mode is on, the row of the selected empty cell already holds a 6, and the player enters 6
- **THEN** the cell has note 6

### Requirement: When Notes Can Change
With notes mode on, `enter` SHALL be ignored (unchanged snapshot) when there is no selection, the cell
shows a given, a correct digit or a wrong digit, the digit is not 1–9, all nine of that digit are
placed, or the status is not `Playing`.

#### Scenario: No notes in a filled cell
- **WHEN** notes mode is on, the selected cell shows a given, a correct digit or a wrong digit, and the player enters a digit
- **THEN** nothing changes, and no mistake is counted

#### Scenario: Completed digit
- **WHEN** notes mode is on, all nine 6s are placed, and the player enters 6 into an empty cell
- **THEN** nothing changes

#### Scenario: Notes after losing
- **WHEN** the status is `Lost`, notes mode is on, and the player enters a digit
- **THEN** nothing changes, and the notes on the board stay visible

### Requirement: Tidying Notes
When a correct digit is entered, the core SHALL clear the notes of that cell and remove that digit
from the notes of every other cell in its row, column and box, also where a wrong digit hides them.
When all nine of a digit are placed, it SHALL be removed from every cell's notes. No other note SHALL change. A wrong digit SHALL NOT change any notes.

#### Scenario: Correct digit tidies
- **WHEN** a cell in the same row has notes 2, 6 and a cell outside the row, column and box has notes 6, 8, and the player enters a correct 6
- **THEN** the first cell has note 2 only, and the second still has 6 and 8

#### Scenario: Wrong digit hides notes
- **WHEN** a cell with notes 2, 4 gets a wrong 4 and the player then erases it
- **THEN** the cell is empty and shows notes 2, 4 again, and mistakes went up by 1

#### Scenario: Hidden notes are tidied
- **WHEN** a cell with notes 2, 6 holds a wrong 2, a correct 6 is entered in its row, and the wrong 2 is then erased
- **THEN** the cell shows note 2 only

#### Scenario: Last of a digit
- **WHEN** a cell still has note 6 and the player enters the ninth 6, in another row, column and box
- **THEN** no cell has note 6

### Requirement: Clearing Notes With the Game
Restart and New Game SHALL clear the notes in every cell.

#### Scenario: Restart clears notes
- **WHEN** the board has notes in 10 cells and the player restarts
- **THEN** the same puzzle is shown and no cell has notes

## MODIFIED Requirements

### Requirement: Digit Entry and Mistakes
When the player enters digit `d` while `Playing`, with notes mode off, into a non-given cell that is
empty or holds a wrong digit:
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

### Requirement: Erase
The core SHALL offer an `erase` intent. While `Playing`, it SHALL clear the wrong digit in the
selected cell, and the notes underneath SHALL show again. If the selected cell is empty and has notes,
it SHALL clear all of them. It SHALL be ignored (unchanged snapshot) when there is no selection, the
cell is empty without notes, a given or a correct digit, or the status is not `Playing`. Erasing SHALL
NOT change the mistake count, `last_error` or `error_seq`.

#### Scenario: Erase a wrong digit
- **WHEN** the selected cell holds a wrong 2 and the player erases
- **THEN** the cell is empty, its wrong flag is cleared, and mistakes are unchanged

#### Scenario: Erase notes
- **WHEN** the selected cell is empty with notes 2, 4, 7 and the player erases
- **THEN** the cell has no notes

#### Scenario: Erase never removes a correct digit
- **WHEN** the selected cell holds a correct digit or a given and the player erases
- **THEN** nothing changes

#### Scenario: Erase after losing
- **WHEN** the status is `Lost` and the player erases a wrong digit
- **THEN** nothing changes

### Requirement: Snapshot API
Every intent SHALL return an immutable `GameSnapshot` with the board (81 cell values showing
givens, correct digits and wrong digits; 81 given flags; 81 wrong flags; 81 sets of notes; the
optional selected cell), the notes mode, mistakes and max mistakes (3), status, available actions, error feedback
(`last_error`, `error_seq`), per-digit remaining counts, and the levels (`difficulty` of the current
game, `last_difficulty`, the last level picked). The remaining count for a digit SHALL count only
givens and correct digits. A cell that shows a digit SHALL report no notes. The snapshot SHALL NOT
expose the solution.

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

#### Scenario: Notes reported
- **WHEN** an empty cell has notes 2, 4 and another cell with notes holds a wrong digit
- **THEN** the snapshot reports 2, 4 for the first cell and no notes for the second

#### Scenario: Solution stays hidden
- **WHEN** the UI receives any snapshot
- **THEN** the values of empty cells are 0, and no field reveals the solution

#### Scenario: Difficulty reported
- **WHEN** a Medium game is in progress
- **THEN** every snapshot reports difficulty Medium
