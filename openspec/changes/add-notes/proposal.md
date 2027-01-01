# Change: Pencil notes

## Why
The owner wants the app to win loyal daily players (2027-01-01), through things to do in the game,
reasons to return and good reviews. Notes are the first step; a daily puzzle follows as its own change.

Today a player has nowhere to write "this cell is 4 or 7". Hard puzzles can need X-Wing, Swordfish or
XY-Wing, which are very difficult to spot without notes, and a guess costs one of three mistakes.

## What Changes
- **game-session (core):** each empty cell can hold notes, any of the digits 1–9. A new notes mode
  decides whether `enter` writes a digit or a note. Notes never count as mistakes. A correct digit removes the notes it rules out in its
  row, column and box. Erase also clears notes. Restart and New Game clear them all.
- **game-persistence (core):** save format **v4** adds the notes and the notes mode. Older saves load
  with no notes and the mode off.
- **game-screen (Android and iOS):**
  - A **Notes** button takes Restart's place beside New Game. While it is on, the number keys write
    notes instead of digits.
  - Notes are drawn small, each digit always in the same spot of its cell. Selecting a digit also
    highlights that digit in the notes.
  - **Restart** moves into the level sheet as "Restart this puzzle". It clears the board at once, so
    it should not sit beside a button players tap all the time.
- **Store listing and README:** describe notes, in the release that has them.

### Decided by the owner (2027-01-01)
- The app tidies notes after a correct digit. It does not write notes for the player.
- Notes takes Restart's place, and Restart moves into the New Game sheet.

### Out of scope
- A button that fills in every possible note. Worth a look later if players ask for it.
- Undo, hints, coloured or corner notes, and notes in several cells at once.
- The daily puzzle.
- A choice to turn tidying off.

## Impact
- Affected specs: `game-session`, `game-persistence`, `game-screen`.
- Affected code: `sudoku-core` (`session.rs`, `game.rs`, `store.rs`), `sudoku-ffi`, and on each
  platform the board, number pad, game screen, level sheet and view model. Tests that tap Restart on
  the game screen change with it.
- **BREAKING (FFI):** new `GameSnapshot.notes`, `GameSnapshot.notes_mode` and
  `GameController.toggle_notes_mode`. Both apps ship with
  the core, so nothing outside this repository breaks.
- No new dependencies and no new permissions.
- Sequencing: modifies specs from `redesign-paper-and-ink`, so archive that change first.
  `add-play-counts` is being built at the same time and edits some of the same files (`game.rs`,
  `store.rs`, the FFI, `GameViewModel.kt`, `SudokuApp.kt`). Neither needs the other; whichever merges
  second rebases. It keeps its data in its own file and leaves `game.json` at v3 (checked 2027-01-01),
  so v4 is free for notes. Check again before merging.
