## MODIFIED Requirements

### Requirement: Game Screen Layout
The game screen SHALL show, top to bottom: a header with a back button, the current level as the title
(from `snapshot.difficulty`) and the mistakes indicator; the square 9x9 board; and, while playing, the
number pad with **Notes** and, beside it, **New Game** in an ordinary game or **Change level** in a daily
game. A daily game SHALL also show its date under the title. When the game has ended, the number pad and
buttons SHALL be replaced by an end-of-game sheet.

#### Scenario: Header shows the level
- **WHEN** an ordinary Hard game is in progress
- **THEN** the header title is "Hard", with no date

#### Scenario: Header of a daily game
- **WHEN** the Medium puzzle of 13 January is in progress
- **THEN** the header shows "Medium" with "13 January" under it

#### Scenario: Back to Home
- **WHEN** the player opened an ordinary game from Home and taps the back button during play
- **THEN** Home is shown and the game stays saved, so Resume continues it

### Requirement: Game Actions During Play
While the status is `Playing`, the **Notes** button and one tonal button SHALL be shown side by side
below the number pad. In an ordinary game that button SHALL be **New Game**, which opens the level sheet
with Restart and its replace warning. In a daily game it SHALL be **Change level**, which opens the day
sheet with Restart and no warning. The game screen SHALL NOT show a Restart button during play.

#### Scenario: New Game mid-game
- **WHEN** the player taps New Game while playing an ordinary game
- **THEN** the level sheet opens with Restart this puzzle and the warning that a new game replaces the current one

#### Scenario: Change level in a daily game
- **WHEN** the player taps Change level while playing the puzzle of 13 January
- **THEN** the day sheet of 13 January opens with Restart this puzzle and the three levels

#### Scenario: No Restart beside Notes
- **WHEN** a game is in progress
- **THEN** the buttons below the number pad are Notes and New Game, or Notes and Change level, only

### Requirement: End-of-Game Sheet
When the game ends, the number pad and buttons SHALL go away and a modal bottom sheet SHALL open
over the board, showing a status mark, a title, the level and mistake count, and buttons. In an ordinary
game the buttons SHALL be those for the core's available actions plus **Home**. In a solved daily game
they SHALL be **Calendar** (primary) and **Home**, and the sheet SHALL say how many days of that month are
solved. In a lost daily game they SHALL be **Restart** (primary), **Home** and **Change level**. The board
SHALL stay visible behind it and SHALL NOT accept input. New Game SHALL open the level sheet without the
replace warning, and Change level the day sheet; Cancel there SHALL bring the end-of-game sheet back.
Home SHALL go back to Home. Calendar SHALL open the Calendar on that day's month.

#### Scenario: Solved sheet
- **WHEN** the status becomes `Won` in an ordinary Medium game with 1 mistake
- **THEN** a bottom sheet with a check mark in `success`, the title "Solved" and "Medium · 1 mistake" opens over the board with New Game (primary) and Home (secondary), and the board no longer accepts input

#### Scenario: Solved daily
- **WHEN** the player solves the puzzle of 13 January and it is the tenth marked day of the month
- **THEN** the sheet shows "Solved", "10 of 31 solved in January", Calendar (primary) and Home (secondary)

#### Scenario: Calendar from the sheet
- **WHEN** the player taps Calendar in the solved sheet
- **THEN** the Calendar opens on January with the 13th marked, and Back from it goes to Home

#### Scenario: Out-of-mistakes sheet
- **WHEN** the status becomes `Lost` in an ordinary Medium game
- **THEN** a bottom sheet with an "x" mark in `error`, the title "Out of mistakes" and "Medium · 3 mistakes" opens with Restart (primary), Home (secondary) and New Game (secondary)

#### Scenario: Daily out of mistakes
- **WHEN** the status becomes `Lost` in a daily game
- **THEN** the sheet opens with Restart (primary), Home (secondary) and Change level (secondary)

#### Scenario: Restart from the sheet
- **WHEN** the player taps Restart in the Out of mistakes sheet
- **THEN** the sheet closes and the same puzzle starts again with the number pad shown

#### Scenario: New game, then Cancel
- **WHEN** the player taps New Game in the end-of-game sheet and then Cancel in the level sheet
- **THEN** the end-of-game sheet opens again

### Requirement: End-of-Game Sheet Dismissal
A swipe down, a tap on the scrim or Back SHALL close the end-of-game sheet and leave the board on
screen with the same actions as the sheet in place of the number pad.

#### Scenario: Look at the board
- **WHEN** the player swipes the Out of mistakes sheet of an ordinary game down
- **THEN** the sheet closes, the board with its wrong digits stays visible, and Restart, New Game and Home are shown below it

#### Scenario: Look at a solved daily
- **WHEN** the player swipes the solved sheet of a daily game down
- **THEN** the board stays visible with Calendar and Home below it

### Requirement: Accessibility and Layout
Every element SHALL carry the spoken label from the design's accessibility spec, for example
"Row 3, column 5, 7, given", "Row 3, column 5, empty", "Row 5, column 5, 5, selected",
"Row 7, column 6, 2, incorrect", "Enter 5, 4 left". The board SHALL be one focus stop in which
arrow keys or the D-pad move the selection. Focus order on the game screen SHALL be: back,
level heading, mistakes, board, keys 1–9, Erase, Notes, and then
New Game or, in a daily game, Change level. When the puzzle is solved
the UI SHALL announce "Puzzle solved. <level>, <n> mistake(s)." and move focus to the
sheet's primary button: New Game, or Calendar in a daily game.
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
- **THEN** "Notes on" and "New Game", or "Notes on" and "Change level", each stay on one line

#### Scenario: Screen reader
- **WHEN** TalkBack or VoiceOver focuses an empty cell without notes
- **THEN** it reads the row, column and "empty"

#### Scenario: Keyboard moves the selection
- **WHEN** the board has focus and the player presses the right arrow
- **THEN** the selection moves one cell to the right

#### Scenario: Solved announcement
- **WHEN** the player solves an ordinary Medium puzzle with 1 mistake
- **THEN** the screen reader says "Puzzle solved. Medium, 1 mistake." and focus is on New Game

#### Scenario: Solved daily announcement
- **WHEN** the player solves a daily Medium puzzle with no mistakes
- **THEN** the screen reader says "Puzzle solved. Medium, 0 mistakes." and focus is on Calendar
