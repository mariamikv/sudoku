Prerequisite: `add-daily-puzzle` is built on this branch or merged, and archived before this change is.

Tests come first in every task.

## 1. Record the change
- [x] 1.1 Proposal, design, spec deltas and tasks; `openspec validate add-erasers --strict` passes. The owner approved the design on 2027-01-01

## 2. Core
- [ ] 2.1 `Session`: using an eraser on a lost game, once until Restart or New Game. Tests for every scenario under "Using an Eraser", and that notes, other wrong digits and entries do not change
- [ ] 2.2 Save format v5, also for daily games. Fixture for v4; tests for each corrupt case in design §3
- [ ] 2.3 Erasers earned with a mark, at most three, stored with it; used from both handles. Tests for "Earning Erasers" and "Storing Erasers", including an app killed between the two writes
- [ ] 2.4 If `add-play-counts` has merged: nothing after an eraser is counted in that try. Add the rule to its spec and a test (design §7). If not, leave a note in its `tasks.md`
- [ ] 2.5 `sudoku-ffi`: `GameAction.UseEraser`, `GameSnapshot.erasers`, `use_eraser` on both handles, and what a solved daily earned, with tests. Test fakes on both platforms updated

## 3. Android
- [ ] 3.1 Out of mistakes sheet and the actions below the board, with the announcement. Device tests for every scenario in `game-screen`
- [ ] 3.2 Erasers on the Today card and in the solved sheet, and Back to game on Home. Device tests, including the whole rescue: lose, go Home, solve today, come back, use the eraser

## 4. iOS
- [ ] 4.1 As 3.1, with XCTest and XCUITest
- [ ] 4.2 As 3.2; iOS CI green

## 5. Check
- [ ] 5.1 Full verification commands from `CLAUDE.md` pass
- [ ] 5.2 Screenshots of the sheets and the card: light and dark, 360 × 640 dp, iPhone SE, 200 % text and right to left
- [ ] 5.3 **Owner:** lose a game on purpose and use an eraser, on a real phone

## 6. Release
- [ ] 6.1 README and `store/google-play/listing.md`: erasers, and that they are never sold. The "THREE MISTAKES" text changes with them
- [ ] 6.2 Released with the daily puzzle, or as the next version after it
