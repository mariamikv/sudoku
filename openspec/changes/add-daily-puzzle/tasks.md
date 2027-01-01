Prerequisites: `add-notes` is merged into `develop` and this branch is rebased on it.
`redesign-paper-and-ink`, `restore-ios-swipe-back`, `slide-between-screens` and `add-notes` are archived
before this change is archived.

Tests come first in every task.

## 1. Record the change
- [x] 1.1 Proposal, design, spec deltas and tasks; `openspec validate add-daily-puzzle --strict` passes. The owner approved the design on 2027-01-01

## 2. Core
- [x] 2.1 `generate` and the randomised solver take any random source and choose through our own `below` and `shuffle`. Ordinary games keep `SmallRng`; the timing gate still passes. The level gate now checks 4,000 Hard seeds: about 1 in 200 misses its level (45 in 10,000 before this change, 55 after), so 1,000 seeds could fail by chance
- [~] 2.2 Daily puzzles from date, level and attempt (design §1). Tests: January 2027 in the normal run, and all of 2027 to 2036 with their fingerprint in the release run. `rust.yml` also runs both on a 32-bit target (`i686-unknown-linux-gnu`). Fingerprints recorded on 64-bit; waits for the 32-bit run
- [ ] 2.3 `Store` takes a file name. Marks, daily level and unfinished games in `daily/` (design §3, §4). Tests for every scenario under "Marks", "Separate Saved Games", "Daily Level" and "Daily Storage"
- [ ] 2.4 Opening, continuing and replaying a daily puzzle, and the state of days and levels. Tests for "Open Days" and the states in design §5
- [ ] 2.5 `sudoku-ffi`: `DailyController` from `GameController.daily()`, sharing its lock, with tests. Kotlin and Swift bindings build; test fakes on both platforms updated

## 3. Android
- [ ] 3.1 View model for the daily, on the same worker as `GameViewModel`; the date from the phone, read again on return to the front and at midnight. Unit tests with a fake clock
- [ ] 3.2 Today card, and Resume and New Game below it. Device tests for every state in design §6
- [ ] 3.3 Calendar screen and day sheet, with navigation and the slide. Device tests, including a week that starts on Sunday
- [ ] 3.4 Daily game on the game screen and its end-of-game sheets. Device tests, including that Resume still opens the untouched ordinary game

## 4. iOS
- [ ] 4.1 Model for the daily: as 3.1, with XCTest
- [ ] 4.2 Today card and Home buttons: as 3.2
- [ ] 4.3 Calendar screen and day sheet: as 3.3, including swipe back from a game to the Calendar
- [ ] 4.4 Daily game and its sheets: as 3.4. XCUITests updated; iOS CI green

## 5. Play counts
- [ ] 5.1 If `add-play-counts` has merged: daily games count nothing while sharing is on. Add the rule to its spec and a test (design §11). If not, leave a note in its `tasks.md`

## 6. Check
- [ ] 6.1 Full verification commands from `CLAUDE.md` pass
- [ ] 6.2 Screenshots of Home, Calendar, day sheet and both daily end sheets: light and dark, 360 × 640 dp, iPhone SE, landscape, 200 % text and right to left. Home fits without scrolling where design §6 says so
- [ ] 6.3 Android: back up, uninstall, install and restore on an emulator; the marks are back
- [ ] 6.4 **Owner:** use the daily for three days on a real phone, including one missed day

## 7. Release
- [ ] 7.1 README features and screenshots; `store/google-play/listing.md` gets the daily puzzle, including one screenshot
- [ ] 7.2 Version code and name raised; signed release build; update tested over an installed version with a game in progress
