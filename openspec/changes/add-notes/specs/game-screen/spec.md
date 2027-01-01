## ADDED Requirements

### Requirement: Notes Button
While the status is `Playing`, the game screen SHALL show a **Notes** button that sends
`toggle_notes_mode` and shows the mode from the snapshot. The number keys SHALL send `enter` in both
modes; the core decides what it does. On Android the N key SHALL switch the mode too.

#### Scenario: Write notes
- **WHEN** an empty cell is selected, Notes is on, and the player taps 2, 4 and 7
- **THEN** the cell shows the notes 2, 4, 7, and mistakes are unchanged

#### Scenario: Back to digits
- **WHEN** the player turns Notes off and taps 4
- **THEN** 4 is entered as a digit

#### Scenario: Quick taps
- **WHEN** the player taps Notes and then 4 before the screen has updated
- **THEN** 4 is written as a note

#### Scenario: Kept when leaving the app
- **WHEN** Notes is on, the system closes the app in the background, and the player opens it and taps Resume
- **THEN** Notes is still on

### Requirement: Notes Mode Is Visible
Notes mode SHALL be recognisable without relying on colour. Off, the button SHALL be outlined and read
"Notes". On, it SHALL be filled with `primary` and read "Notes on", and the digits on the number keys
SHALL be drawn smaller and in `textEntry`. The key size, the "n left" line and completed keys SHALL
NOT change.

#### Scenario: Turn notes on
- **WHEN** the player taps Notes
- **THEN** the button is filled and reads "Notes on", and the number keys show small digits

### Requirement: Notes on the Board
An empty cell's notes SHALL be drawn small in a fixed 3 × 3 arrangement (1, 2, 3 in the top row; 7, 8,
9 in the bottom row), in `textEntry`, never mirrored. When the selected cell holds a given or a correct
digit, that digit SHALL be highlighted in the notes of every cell, with a pill behind it and a heavier
weight.

#### Scenario: Fixed places
- **WHEN** a cell has the single note 9
- **THEN** the 9 is drawn in the bottom right corner of the cell

#### Scenario: Highlight matching notes
- **WHEN** the player selects a cell holding a correct 6
- **THEN** every 6 among the notes has a pill behind it, and other notes do not

#### Scenario: Nothing highlighted from an empty cell
- **WHEN** the selected cell is empty
- **THEN** no note is highlighted

### Requirement: Notes and Screen Readers
An empty cell with notes SHALL read its notes after "empty". With notes mode on, a number key that is
not completed SHALL read "Note <digit>", and a tap that changes the notes SHALL be announced as "Note <digit> added" or
"Note <digit> removed". Erasing several notes at once SHALL be announced as "Notes cleared". The Notes button SHALL be exposed as a switch with its state. On iOS a cell's
Large Content Viewer SHALL show its notes.

#### Scenario: Cell with notes
- **WHEN** TalkBack or VoiceOver focuses an empty cell with notes 2, 4, 7
- **THEN** it reads "Row 3, column 5, empty, notes 2, 4, 7"

#### Scenario: Note announced
- **WHEN** Notes is on and the player activates the 4 key for an empty cell without notes
- **THEN** the screen reader says "Note 4 added"

#### Scenario: Several notes erased
- **WHEN** the selected empty cell has notes 2, 4, 7 and the player activates Erase
- **THEN** the screen reader says "Notes cleared"

#### Scenario: Nothing to announce
- **WHEN** Notes is on, a given is selected, and the player activates the 4 key
- **THEN** nothing changes and nothing is announced

### Requirement: Restart in the Level Sheet
While the status is `Playing`, the level sheet SHALL show a "Restart this puzzle" row above the
replace warning, with the line "Clears your numbers and notes." Tapping it SHALL close the sheet,
restart the same puzzle at once and show the game screen. In any other status the row SHALL NOT be
shown.

#### Scenario: Restart mid-game
- **WHEN** the player taps New Game while playing and then Restart this puzzle
- **THEN** the sheet closes and the same puzzle is shown with mistakes = 0, no entries, no wrong digits and no notes

#### Scenario: Restart from Home
- **WHEN** a game is in progress and the player taps New Game on Home and then Restart this puzzle
- **THEN** the game screen opens with the same puzzle reset

#### Scenario: After losing
- **WHEN** the level sheet is opened from the Out of mistakes sheet
- **THEN** it has no Restart this puzzle row

## MODIFIED Requirements

### Requirement: Number Pad
The number pad SHALL be a 5-column grid: digits 1–5 on the first row, 6–9 and **Erase** on the
second. Each digit key SHALL show how many of that digit are still needed ("4 left"), taken
from `snapshot.remaining`. **Erase** SHALL always show its word and send the `erase` intent.
The pad SHALL keep the 1→9 order in right-to-left layouts.

#### Scenario: Count shown
- **WHEN** four more 5s are needed
- **THEN** the 5 key shows "4 left", and reads "Enter 5, 4 left" with notes mode off and "Note 5" with it on

### Requirement: Level Sheet
New Game (on Home, during play, or on the end-of-game sheet) SHALL open a modal bottom sheet titled "Choose
difficulty" with one row per level, each with a name and a one-line description, plus
**Cancel**. While the status is `Playing` the sheet SHALL show, above the levels, the Restart this
puzzle row (see Restart in the Level Sheet) and then a warning that a new game replaces the saved
one. No row SHALL be preselected. Picking a level SHALL close the sheet and start a new game at that
level, showing the game screen. The UI SHALL only forward the choice.

#### Scenario: Level descriptions
- **WHEN** the level sheet opens
- **THEN** it lists Easy "Plenty of clues. A gentle warm-up.", Medium "Fewer clues. Some steps need planning." and Hard "Sparse clues. Slow, careful logic.", with none selected

#### Scenario: Pick Hard from Home
- **WHEN** the player taps New Game on Home and picks Hard
- **THEN** the sheet closes, the game screen shows the progress indicator, and a Hard game appears with "Hard" in the header

#### Scenario: Replace warning
- **WHEN** a Medium game is in progress and the player opens the level sheet
- **THEN** the sheet shows "Starting a new game replaces your saved Medium game."

### Requirement: Game Screen Layout
The game screen SHALL show, top to bottom: a header with a back button to Home, the current
level as the title (from `snapshot.difficulty`) and the mistakes indicator; the square 9x9
board; and, while playing, the number pad with **Notes** and **New Game** below it. When the
game has ended, the number pad and buttons SHALL be replaced by an end-of-game sheet.

#### Scenario: Header shows the level
- **WHEN** a Hard game is in progress
- **THEN** the header title is "Hard"

#### Scenario: Back to Home
- **WHEN** the player taps the back button during play
- **THEN** Home is shown and the game stays saved, so Resume continues it

### Requirement: Game Actions During Play
While the status is `Playing`, the **Notes** button and a **New Game** tonal button SHALL be shown
side by side below the number pad. New Game SHALL open the level sheet, which offers Restart and
shows its replace warning. The game screen SHALL NOT show a Restart button during play.

#### Scenario: New Game mid-game
- **WHEN** the player taps New Game while playing
- **THEN** the level sheet opens with Restart this puzzle and the warning that a new game replaces the current one

#### Scenario: No Restart beside Notes
- **WHEN** a game is in progress
- **THEN** the buttons below the number pad are Notes and New Game only

### Requirement: Accessibility and Layout
Every element SHALL carry the spoken label from the design's accessibility spec, for example
"Row 3, column 5, 7, given", "Row 3, column 5, empty", "Row 5, column 5, 5, selected",
"Row 7, column 6, 2, incorrect", "Enter 5, 4 left". The board SHALL be one focus stop in which
arrow keys or the D-pad move the selection. Focus order on the game screen SHALL be: back,
level heading, mistakes, board, keys 1–9, Erase, Notes, New Game. When the puzzle is solved
the UI SHALL announce "Puzzle solved. <level>, <n> mistake(s)." and move focus to New Game.
The layout SHALL fit portrait phone screens from 320 pt / 360 dp wide (iPhone SE included)
and support light and dark themes. In landscape the board SHALL sit on one side and the header,
number pad and buttons on the other, as today. In portrait on a short screen the board SHALL get
narrower, while the number pad and buttons keep the full width.

#### Scenario: Landscape
- **WHEN** the phone is rotated to landscape during play
- **THEN** the whole board and the number pad are visible without scrolling, and the game state is unchanged

#### Scenario: Smallest phone
- **WHEN** the game screen is shown on an iPhone SE (320 × 568 pt)
- **THEN** the header, the whole board, the number pad and the buttons fit without overlapping

#### Scenario: Button labels on a short phone
- **WHEN** the game screen is shown at 360 × 640 dp with the normal text size
- **THEN** "Notes on" and "New Game" each stay on one line

#### Scenario: Screen reader
- **WHEN** TalkBack or VoiceOver focuses an empty cell without notes
- **THEN** it reads the row, column and "empty"

#### Scenario: Keyboard moves the selection
- **WHEN** the board has focus and the player presses the right arrow
- **THEN** the selection moves one cell to the right

#### Scenario: Solved announcement
- **WHEN** the player solves a Medium puzzle with 1 mistake
- **THEN** the screen reader says "Puzzle solved. Medium, 1 mistake." and focus is on New Game
