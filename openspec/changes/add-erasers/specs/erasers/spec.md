## Purpose

A second chance after the third mistake, earned by solving daily puzzles.

## ADDED Requirements

### Requirement: Earning Erasers
A day that gets its mark SHALL earn one eraser. Solving another level of a marked day, or solving a level
again, SHALL earn nothing. A player SHALL hold at most three. Erasers SHALL NOT be sold or earned in any
other way.

#### Scenario: First solve of a day
- **WHEN** the player has 1 eraser and solves today's first puzzle
- **THEN** the day is marked and the player has 2 erasers

#### Scenario: Second level
- **WHEN** today is marked and the player also solves its Hard puzzle
- **THEN** the number of erasers does not change

#### Scenario: Three already
- **WHEN** the player has 3 erasers and marks another day
- **THEN** the day is marked and the player still has 3

#### Scenario: Past day
- **WHEN** the player has no erasers and solves a day from last week that has no mark
- **THEN** the player has 1 eraser

### Requirement: Using an Eraser
When a game is lost, the player has an eraser and none was used in this game, the core SHALL offer
`UseEraser`. Using it SHALL remove the digit of the last mistake, set mistakes to 2, return the game to
`Playing` and take one eraser away. Everything else on the board SHALL stay as it was. It SHALL work in
ordinary and daily games alike.

#### Scenario: Back in the game
- **WHEN** a Hard game is lost with 60 cells filled and the player uses one of 2 erasers
- **THEN** the last wrong digit is gone, mistakes are 2 of 3, the 60 cells are still filled and 1 eraser is left

#### Scenario: Once per game
- **WHEN** the player used an eraser in this game and makes another mistake
- **THEN** the game is lost and `UseEraser` is not offered, even with erasers left

#### Scenario: After Restart
- **WHEN** the player then restarts the puzzle and loses again with an eraser left
- **THEN** `UseEraser` is offered

#### Scenario: Not available
- **WHEN** `use_eraser` is called while `Playing`, or while `Lost` without an eraser
- **THEN** nothing changes

#### Scenario: Daily mark
- **WHEN** the player uses an eraser in a daily game and then solves it
- **THEN** the day is marked and earns an eraser as usual

### Requirement: Storing Erasers
The number of erasers SHALL be stored in `daily/daily.json` in the same write as the mark that earned it.
A file without it SHALL mean none. When an eraser is used, the game SHALL be saved before the number.

#### Scenario: Killed while using one
- **WHEN** the app is killed after the game is saved and before the number is
- **THEN** on next launch the game is in play with 2 mistakes and no eraser was lost

#### Scenario: Update from the first daily version
- **WHEN** `daily.json` has marks and no eraser count
- **THEN** all marks are kept and the player has no erasers

### Requirement: Showing Erasers
While the player has any erasers, the Today card SHALL show how many. The solved sheet of a
daily game SHALL say when its mark earned an eraser, or that three is the most, and nothing if the day
was already marked. The app SHALL NOT show any other message about erasers outside the end-of-game sheets.

#### Scenario: Earned
- **WHEN** solving today's puzzle brings the player from 1 eraser to 2
- **THEN** the solved sheet says "You earned an eraser. You have 2." and the Today card shows "2 erasers"

#### Scenario: None
- **WHEN** the player has no erasers
- **THEN** the Today card does not mention erasers
