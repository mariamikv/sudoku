Prerequisite: `redesign-paper-and-ink` is archived before this change is archived (this change
modifies its specs).

Tests come first in every task.

## 1. Record the change
- [x] 1.1 Proposal, design, spec deltas and tasks; `openspec validate add-notes --strict` passes. The owner approved the design on 2027-01-01

## 2. Core
- [x] 2.1 `Session`: notes per cell, `notes_mode`, and `enter` writing notes while it is on. Tests for every scenario under "Notes Mode", "Notes" and "When Notes Can Change" in `game-session`
- [x] 2.2 Tidying after a correct digit, including notes hidden under a wrong digit, and everywhere once a digit is complete. Property test: a correct digit removes only that digit, and only in its row, column and box (plus its own cell), until the ninth one is placed
- [x] 2.3 Erase clears notes; Restart and New Game clear all notes and turn the mode off; neither can change once the game has ended
- [x] 2.4 Save format v4, and v1, v2 and v3 saves load with no notes and the mode off. Fixture for v3; tests for each corrupt case in design §4
- [x] 2.5 `sudoku-ffi`: `toggle_notes_mode`, `GameSnapshot.notes` and `GameSnapshot.notes_mode`, with tests. Kotlin and Swift bindings build; test fakes on both platforms updated.

## 3. Android
- [x] 3.1 `GameViewModel` forwards `toggle_notes_mode`. Unit tests, including a quick tap on Notes and then on a digit
- [x] 3.2 Board: notes grid, highlighting, focus ring and spoken labels. `cellLook` unit tests, then device tests
- [x] 3.3 Notes button in Restart's place, number keys in notes mode, announcements, N key. Device tests
- [x] 3.4 "Restart this puzzle" in the level sheet, also from Home. `GameFlowTest` and `ScreenSlideTest` updated

## 4. iOS
- [~] 4.1 `GameModel`: as 3.1, with XCTest. **Remaining (4.1 to 4.4):** the code and tests are written but have never been compiled or run, because that needs macOS. Push the branch and get iOS CI green
- [~] 4.2 Board: as 3.2, plus the Large Content Viewer
- [~] 4.3 Notes button, number keys and announcements: as 3.3, without the N key
- [~] 4.4 "Restart this puzzle" in the level sheet: as 3.4. XCUITests updated; iOS CI green

## 5. Check
- [~] 5.1 Full verification commands from `CLAUDE.md` pass. **Done:** Rust and Android. **Remaining:** `scripts/build-ios.sh` (macOS)
- [~] 5.2 Screenshots of a board full of notes: light and dark, 360 × 640 dp, 393 pt, iPhone SE normal and zoomed, landscape, 200 % text, right to left, and the keyboard focus ring on a cell with notes. Every note can be read; if not, stop and ask the owner (design §6). **Done:** Android, also at 320 × 568 dp; every note can be read. **Remaining:** the iPhone sizes, from `testCellsFullOfNotes` in iOS CI
- [ ] 5.3 **Owner:** play one Hard puzzle with notes on a real phone, and try TalkBack or VoiceOver on a cell with notes

## 6. Release
- [ ] 6.1 README features and screenshots; `store/google-play/listing.md` gets notes, including one screenshot
- [ ] 6.2 Version code and name raised; signed release build; update tested over an installed version with a game in progress
