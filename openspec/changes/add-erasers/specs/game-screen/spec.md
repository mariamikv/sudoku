## ADDED Requirements

### Requirement: Eraser in the Out of Mistakes Sheet
When the core offers `UseEraser`, the Out of mistakes sheet SHALL show **Use an eraser**, with how many are
left, as its primary button, and **Restart** as a secondary button under it. Otherwise the sheet SHALL say
in one muted line how to earn an eraser, or that one was already used in this game. The same actions SHALL
show below the board when the sheet is dismissed.

#### Scenario: One to use
- **WHEN** an ordinary game is lost and the player has 2 erasers, none used in this game
- **THEN** the sheet shows Use an eraser "2 left" (primary), then Restart, Home and New Game (secondary)

#### Scenario: Carry on
- **WHEN** the player taps Use an eraser
- **THEN** the sheet closes, the number pad is back, the mistakes indicator shows 2/3 and screen readers hear "Eraser used. 2 of 3 mistakes."

#### Scenario: None left
- **WHEN** a game is lost and the player has no erasers
- **THEN** Restart is the primary button and the sheet says "Solve a daily puzzle to earn an eraser"

#### Scenario: Already used
- **WHEN** a game is lost again after an eraser was used in it
- **THEN** Restart is the primary button and the sheet says "You've used an eraser in this game"

## MODIFIED Requirements

### Requirement: End-of-Game Sheet
When the game ends, the number pad and buttons SHALL go away and a modal bottom sheet SHALL open
over the board, showing a status mark, a title, the level and mistake count, and buttons. In an ordinary
game the buttons SHALL be those for the core's available actions plus **Home**. In a solved daily game
they SHALL be **Calendar** (primary) and **Home**, and the sheet SHALL say how many days of that month are
solved. In a lost daily game they SHALL be **Restart** (primary), **Home** and **Change level**. When the core offers `UseEraser`, **Use
an eraser** SHALL be the primary button instead, with Restart secondary under it. The board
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
- **WHEN** the status becomes `Lost` in an ordinary Medium game and the core does not offer `UseEraser`
- **THEN** a bottom sheet with an "x" mark in `error`, the title "Out of mistakes" and "Medium · 3 mistakes" opens with Restart (primary), Home (secondary) and New Game (secondary)

#### Scenario: Daily out of mistakes
- **WHEN** the status becomes `Lost` in a daily game and the core does not offer `UseEraser`
- **THEN** the sheet opens with Restart (primary), Home (secondary) and Change level (secondary)

#### Scenario: Restart from the sheet
- **WHEN** the player taps Restart in the Out of mistakes sheet
- **THEN** the sheet closes and the same puzzle starts again with the number pad shown

#### Scenario: New game, then Cancel
- **WHEN** the player taps New Game in the end-of-game sheet and then Cancel in the level sheet
- **THEN** the end-of-game sheet opens again
