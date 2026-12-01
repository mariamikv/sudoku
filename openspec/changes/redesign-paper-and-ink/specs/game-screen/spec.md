## ADDED Requirements

### Requirement: Game Screen Layout
The game screen SHALL show, top to bottom: a header with a back button to Home, the current
level as the title (from `snapshot.difficulty`) and the mistakes indicator; the square 9x9
board; and, while playing, the number pad with **Restart** and **New Game** below it. When the
game has ended, the number pad and buttons SHALL be replaced by an end-of-game card.

#### Scenario: Header shows the level
- **WHEN** a Hard game is in progress
- **THEN** the header title is "Hard"

#### Scenario: Back to Home
- **WHEN** the player taps the back button during play
- **THEN** Home is shown and the game stays saved, so Resume continues it

### Requirement: Mistakes Indicator
The header SHALL show the mistakes as a pill with one dot per allowed mistake (filled in `error`
for each mistake made, outlined otherwise) followed by `n/3`. Its accessibility label SHALL be
"Mistakes: n of 3" and it SHALL be announced politely when it changes.

#### Scenario: One mistake
- **WHEN** the player has made 1 mistake
- **THEN** the pill shows one filled and two outlined dots and "1/3", and reads "Mistakes: 1 of 3"

### Requirement: Number Pad
The number pad SHALL be a 5-column grid: digits 1–5 on the first row, 6–9 and **Erase** on the
second. Each digit key SHALL show how many of that digit are still needed ("4 left"), taken
from `snapshot.remaining`. **Erase** SHALL always show its word and send the `erase` intent.
The pad SHALL keep the 1→9 order in right-to-left layouts.

#### Scenario: Count shown
- **WHEN** four more 5s are needed
- **THEN** the 5 key shows "4 left" and reads "Enter 5, 4 left"

### Requirement: Completed Digit Key
When a digit's remaining count is 0, its key SHALL show the completed state (dashed outline, no
fill, a check mark instead of the count) and do nothing when tapped, while staying focusable.

#### Scenario: Completed digit
- **WHEN** all nine 6s are placed correctly
- **THEN** the 6 key shows a check mark, reads "6, all placed", and tapping it changes nothing

#### Scenario: Erase
- **WHEN** the selected cell holds a wrong digit and the player taps Erase
- **THEN** the cell becomes empty

### Requirement: Game Actions During Play
While the status is `Playing`, a **Restart** text button and a **New Game** tonal button SHALL
be shown side by side below the number pad. Restart SHALL restart the same puzzle at once.
New Game SHALL open the level sheet with its replace warning.

#### Scenario: Restart mid-game
- **WHEN** the player taps Restart while playing
- **THEN** the same puzzle is reset with mistakes = 0 and no wrong digits

#### Scenario: New Game mid-game
- **WHEN** the player taps New Game while playing
- **THEN** the level sheet opens with the warning that a new game replaces the current one

### Requirement: End-of-Game Cards
When the game is lost, a card SHALL replace the number pad and buttons, inside the screen (not
a modal popup), showing a status mark, a title, the level and mistake count, and the buttons for
the core's available actions plus **Home**. The board SHALL stay visible and SHALL NOT accept
input. New Game on the card SHALL open the level sheet without the replace warning; Home SHALL
go back to Home.

#### Scenario: Out-of-mistakes card
- **WHEN** the status becomes `Lost` in a Medium game
- **THEN** a card with an "x" mark in `error`, the title "Out of mistakes" and "Medium · 3 mistakes" appears with Restart (primary), New Game (secondary) and Home (text), and the wrong digits stay visible on the board

#### Scenario: Restart from the card
- **WHEN** the player taps Restart on the Out of mistakes card
- **THEN** the card goes away and the same puzzle starts again with the number pad shown

### Requirement: Solved Sheet
When the game is won, the number pad and buttons SHALL go away and a modal bottom sheet SHALL
open over the solved board, showing a check mark in `success`, the title "Solved", the level and
mistake count, **New Game** (primary) and **Home** (text). The board SHALL stay visible behind
it and SHALL NOT accept input. New Game SHALL open the level sheet; Cancel there SHALL bring the
Solved sheet back.

#### Scenario: Solved sheet
- **WHEN** the status becomes `Won` in a Medium game with 1 mistake
- **THEN** a bottom sheet titled "Solved" with "Medium · 1 mistake", New Game and Home opens over the board, and the board no longer accepts input

#### Scenario: New game from the Solved sheet
- **WHEN** the player taps New Game in the Solved sheet and then Cancel in the level sheet
- **THEN** the Solved sheet opens again

### Requirement: Solved Sheet Dismissal
A swipe down, a tap on the scrim or Back SHALL close the Solved sheet and leave the solved board
on screen with **New Game** and **Home** buttons in place of the number pad.

#### Scenario: Look at the solved board
- **WHEN** the player swipes the Solved sheet down
- **THEN** the sheet closes, the solved board stays visible, and New Game and Home are shown below it

### Requirement: Level Sheet
New Game (on Home, during play, on the Solved sheet or the card) SHALL open a modal bottom sheet titled "Choose
difficulty" with one row per level, each with a name and a one-line description, plus
**Cancel**. While the status is `Playing` the sheet SHALL first show a warning that a new game
replaces the saved one. No row SHALL be preselected. Picking a row SHALL close the sheet and
start a new game at that level, showing the game screen. The UI SHALL only forward the choice.

#### Scenario: Level descriptions
- **WHEN** the level sheet opens
- **THEN** it lists Easy "Plenty of clues. A gentle warm-up.", Medium "Fewer clues. Some steps need planning." and Hard "Sparse clues. Slow, careful logic.", with none selected

#### Scenario: Pick Hard from Home
- **WHEN** the player taps New Game on Home and picks Hard
- **THEN** the sheet closes, the game screen shows the progress indicator, and a Hard game appears with "Hard" in the header

#### Scenario: Replace warning
- **WHEN** a Medium game is in progress and the player opens the level sheet
- **THEN** the sheet shows "Starting a new game replaces your saved Medium game."

### Requirement: Level Sheet Dismissal
Cancel, a tap on the scrim, a swipe down, Back or Escape SHALL close the level sheet without
changing the game and return focus to the button that opened it.

#### Scenario: Cancel
- **WHEN** the player opens the level sheet from the Out of mistakes card and taps Cancel
- **THEN** the sheet closes and the card is shown again with Restart, New Game and Home

## MODIFIED Requirements

### Requirement: Board Rendering
The board SHALL tell apart, each with a cue that is not colour alone: givens (bold, ink),
correct entries (regular, `textEntry`), the selected cell (fill plus an inset outline), cells in
the selected cell's row, column and box (peer tint), givens and correct digits equal to the
selected cell's digit (a round pill behind the digit), wrong digits (`error` colour, an
underline bar and diagonal hatching), and the keyboard-focused cell (a double ring distinct from
selection). The board SHALL never be mirrored in right-to-left layouts.

#### Scenario: Selection highlight
- **WHEN** the player selects a cell holding 7
- **THEN** its row, column and box are tinted, and every other given or correct 7 on the board has a pill behind it

#### Scenario: Wrong digit drawn
- **WHEN** a cell holds a wrong 2
- **THEN** the 2 is drawn in the error colour with an underline bar and hatching, and reads "Row 7, column 6, 2, incorrect"

### Requirement: Wrong Entry Feedback
When `error_seq` changes, the UI SHALL give feedback once: a short error haptic, a small shake
of the cell (skipped with Reduce Motion), and the announcement "<digit> entered. Incorrect.".
The wrong digit SHALL stay drawn in the cell (see Board Rendering) until it is erased or
replaced. Haptics SHALL respect the system setting.

#### Scenario: Wrong entry
- **WHEN** the player enters a wrong digit
- **THEN** the device vibrates briefly, the cell shakes, and the digit stays in the cell marked wrong

#### Scenario: Correct entry has no error feedback
- **WHEN** the player enters a correct digit
- **THEN** the digit shows in the normal entry colour and there is no error vibration

#### Scenario: Platform haptics
- **WHEN** a wrong digit is entered
- **THEN** Android uses `HapticFeedbackConstants.REJECT` (API 30+), falling back to a ~50 ms `Vibrator` one-shot, and iOS uses `UINotificationFeedbackGenerator().notificationOccurred(.error)`

#### Scenario: Haptics turned off
- **WHEN** the device has haptics turned off and a wrong digit is entered
- **THEN** there is no vibration, and the wrong digit still shows

### Requirement: Third Mistake Feedback
The third mistake SHALL use a stronger haptic than other mistakes, played before the
Out of mistakes card appears.

#### Scenario: Third mistake
- **WHEN** the player makes the third mistake
- **THEN** Android plays a long-press (~150 ms) haptic and iOS a `.heavy` impact, and then the Out of mistakes card appears

### Requirement: Non-blocking New Game
Puzzle generation SHALL run off the main thread (Kotlin `Dispatchers.Default`, Swift
`Task.detached`). The UI SHALL show a progress indicator over the board while it runs. This
covers every level, including Hard, which may take a few hundred milliseconds on slower phones.

#### Scenario: Pick a level
- **WHEN** the player picks a level in the level sheet
- **THEN** the sheet closes, the UI stays responsive, and the new board appears when generation finishes

### Requirement: Accessibility and Layout
Every element SHALL carry the spoken label from the design's accessibility spec, for example
"Row 3, column 5, 7, given", "Row 3, column 5, empty", "Row 5, column 5, 5, selected",
"Row 7, column 6, 2, incorrect", "Enter 5, 4 left". The board SHALL be one focus stop in which
arrow keys or the D-pad move the selection. Focus order on the game screen SHALL be: back,
level heading, mistakes, board, keys 1–9, Erase, Restart, New Game. When the puzzle is solved
the UI SHALL announce "Puzzle solved. <level>, <n> mistake(s)." and move focus to New Game.
The layout SHALL fit portrait phone screens from 320 pt / 360 dp wide (iPhone SE included)
and support light and dark themes. In landscape the board SHALL sit on one side and the header,
number pad, buttons and cards on the other, as today.

#### Scenario: Landscape
- **WHEN** the phone is rotated to landscape during play
- **THEN** the whole board and the number pad are visible without scrolling, and the game state is unchanged

#### Scenario: Smallest phone
- **WHEN** the game screen is shown on an iPhone SE (320 × 568 pt)
- **THEN** the header, the whole board, the number pad and the buttons fit without overlapping

#### Scenario: Screen reader
- **WHEN** TalkBack or VoiceOver focuses an empty cell
- **THEN** it reads the row, column and "empty"

#### Scenario: Keyboard moves the selection
- **WHEN** the board has focus and the player presses the right arrow
- **THEN** the selection moves one cell to the right

#### Scenario: Solved announcement
- **WHEN** the player solves a Medium puzzle with 1 mistake
- **THEN** the screen reader says "Puzzle solved. Medium, 1 mistake." and focus is on New Game

## REMOVED Requirements

### Requirement: Single Game Screen
**Reason**: The app now has Home, Game and Privacy Policy screens plus two sheets.
**Migration**: The game screen's contents are in Game Screen Layout; the other screens and
navigation are in the new app-shell capability.

### Requirement: End-of-Game Popups
**Reason**: The design ends a game with cards inside the screen, not modal popups, and relaunch
now always opens Home.
**Migration**: See End-of-Game Cards. A restored `Lost` or `Won` game is no longer shown on
launch; Home offers New Game.

### Requirement: Restart Button During Play
**Reason**: New Game is now allowed during play and shown next to Restart.
**Migration**: See Game Actions During Play.

### Requirement: Level Picker
**Reason**: The sheet now opens from Home, during play and from the cards, adds descriptions and
a replace warning, and no longer preselects the last level.
**Migration**: See Level Sheet. `snapshot.last_difficulty` stays in the core but the UI no
longer uses it.
