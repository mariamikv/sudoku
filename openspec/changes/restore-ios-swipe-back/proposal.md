# Change: swipe back from the game screen on iOS

## Why
Swiping from the left edge of the game screen does nothing on iOS. The `app-shell` spec asks for it
("System back on Game"), and iPhone users expect it in every app. The redesign lost it: the game
screen draws its own header and hides the system navigation bar, and iOS turns its swipe back off
when the bar or its back button is hidden (`redesign-paper-and-ink` task 5.2).

## What Changes
- **app-shell (iOS):** the system's swipe back works on the game screen again. The screen follows the
  finger, letting go early puts it back, and in right-to-left layouts it starts at the right edge.
- **VoiceOver:** the escape gesture (two-finger Z) on the game screen goes Home too.
- The navigation bar stays hidden and the header looks the same.

### Out of scope
- Swiping back from the middle of the screen, which iOS 26 added for apps with a visible bar. A drag
  that starts on the board should not leave the game.
- Android, which got its back swipe in `slide-between-screens`.

## Impact
- Affected specs: `app-shell` (one requirement added).
- Affected code: new `ios/Sudoku/Components/SwipeBack.swift`, `ios/Sudoku/GameView.swift`, new
  `ios/SudokuTests/SwipeBackTests.swift`, `ios/SudokuUITests/FlowTests.swift` and its helpers. No core,
  FFI or Android changes, no new dependencies.
- Sequencing: builds on the specs added by `redesign-paper-and-ink`, so archive that change first.
