## Purpose

A puzzle for every day at every level, the same on every phone and made offline, with a calendar that keeps a mark for each solved day.

## ADDED Requirements

### Requirement: Daily Puzzles
Every open day SHALL have one Easy, one Medium and one Hard puzzle, made on the phone from the date and
the level alone. The same date and level SHALL give the same puzzle on every phone and in every version
of the app, on 32-bit and 64-bit processors alike. Each puzzle SHALL have exactly one solution, grade at
exactly its level and hold a clue count inside that level's range.

#### Scenario: Two phones
- **WHEN** a 32-bit Android phone and an iPhone open the Hard puzzle of 13 January 2027
- **THEN** both show the same clues

#### Scenario: Exact level
- **WHEN** the first attempt for a date and level misses its level or clue range
- **THEN** the next attempt for that date and level is used, and the puzzle is exactly at its level

#### Scenario: Ten years
- **WHEN** every puzzle from 2027 to 2036 is made
- **THEN** all are exactly at their level, no two at the same level are equal, and their fingerprint matches the recorded one

### Requirement: Open Days
A day SHALL be a Gregorian date, and today SHALL be the phone's local date. Days from 1 January 2027 up
to and including today SHALL be open. Later days SHALL be closed and SHALL NOT be playable. A daily game
that is open when the date changes SHALL keep its own day.

#### Scenario: Past day
- **WHEN** today is 13 January 2027 and the player picks 5 January
- **THEN** any of its three puzzles can be played

#### Scenario: Future day
- **WHEN** today is 13 January 2027 and a daily game is requested for 14 January
- **THEN** nothing opens and nothing is saved

#### Scenario: Across midnight
- **WHEN** the player starts the puzzle of 13 January and solves it at 00:10 on 14 January
- **THEN** 13 January is marked and 14 January is not

### Requirement: Marks
Solving any level of a day SHALL mark that day. A day SHALL have at most one mark, and a mark SHALL
never be removed. A day solved late, after a Restart or after running out of mistakes SHALL get the same
mark as one solved on its day at the first try.

#### Scenario: First solve
- **WHEN** the player solves Medium on 13 January and that day has no mark
- **THEN** 13 January is marked

#### Scenario: Second level
- **WHEN** 13 January is marked and the player also solves its Hard puzzle
- **THEN** it still has one mark, and both levels show as solved

#### Scenario: Played again
- **WHEN** the player plays a solved level again and runs out of mistakes
- **THEN** the day keeps its mark, and the level shows "Solved · out of mistakes" and opens that board

### Requirement: Separate Saved Games
A daily game SHALL NOT replace or change the ordinary game, and New Game SHALL NOT replace or change a
daily game. Each day and level SHALL keep its own unfinished game, saved after every change like the
ordinary game and removed once it is solved. A daily game SHALL follow every rule of `game-session`,
except that it SHALL NOT offer New Game.

#### Scenario: Ordinary game kept
- **WHEN** a Hard ordinary game has 38 cells filled and the player opens and solves today's puzzle
- **THEN** Resume still continues the Hard game with 38 cells filled

#### Scenario: Two unfinished days
- **WHEN** the player leaves 12 January Hard and 13 January Medium unfinished and closes the app
- **THEN** both continue later with their digits, wrong digits, notes and mistakes

#### Scenario: Opened but not touched
- **WHEN** the player opens a daily puzzle and goes back without changing anything
- **THEN** no game is saved for it and its day does not show as started

#### Scenario: Out of mistakes
- **WHEN** a daily game is lost and the player returns to it
- **THEN** the board and its wrong digits are still there and Restart is offered

### Requirement: Daily Level
Today's puzzle SHALL use the last daily level the player opened. Before the first one it SHALL use the
last level of the ordinary game, or Medium if there is none.

#### Scenario: Remembered
- **WHEN** the player opens today's Easy puzzle and returns the next day
- **THEN** Today's puzzle offers Easy

#### Scenario: First time
- **WHEN** the player has only played ordinary Hard games
- **THEN** Today's puzzle offers Hard

### Requirement: Daily Storage
Marks and the daily level SHALL be stored in `daily/daily.json` with an integer `version` (1), and each
unfinished game in its own file beside it, in the format of `game.json`. Every write SHALL be atomic. The
mark SHALL be stored before the solved game's file is removed. An unreadable game file SHALL be deleted.
An unreadable `daily.json` SHALL be renamed to `daily.json.bad` and the calendar SHALL start empty. None
of this SHALL cause a crash or affect `game.json`.

#### Scenario: Killed right after solving
- **WHEN** the app is killed after the mark is stored and before the game file is removed
- **THEN** on next launch the day is marked and the level shows as solved

#### Scenario: Unreadable marks
- **WHEN** `daily.json` contains invalid JSON at launch
- **THEN** it is renamed to `daily.json.bad`, the calendar is empty and the ordinary game opens as usual

#### Scenario: Unreadable daily game
- **WHEN** the file of an unfinished daily game is invalid
- **THEN** it is deleted, that puzzle can be started again and all marks are kept

### Requirement: Calendar Screen
The Calendar SHALL show one month at a time as a grid of days, starting the week on the phone's first day
of the week, with the month's name and how many of its days are solved. Marked, started, open and closed
days and today SHALL look different, and not by colour alone. Buttons SHALL turn the page between January
2027 and the current month. Tapping an open day SHALL open its day sheet.

#### Scenario: Month with marks
- **WHEN** nine days of January 2027 are marked and the Calendar opens on 13 January
- **THEN** it shows "January 2027", nine filled days, a ring around the 13th and "9 of 31 solved"

#### Scenario: Started day
- **WHEN** 12 January has an unfinished game and no mark
- **THEN** it shows a small dot and reads "Tuesday 12 January, started"

#### Scenario: Limits
- **WHEN** the Calendar shows the current month
- **THEN** there is no way to turn to the next month

#### Scenario: Date changes
- **WHEN** the Calendar is open at midnight
- **THEN** the new day becomes today and opens without leaving the screen

### Requirement: Day Sheet
The day sheet SHALL be a modal bottom sheet titled with the date, with a row for Easy, Medium and Hard
and **Cancel**. Picking a level SHALL close the sheet and continue its kept game, or start it. Opened from
a daily game in play, the sheet SHALL show "Restart this puzzle" above the levels.

#### Scenario: Continue
- **WHEN** the player picks the level with 38 cells filled
- **THEN** the sheet closes and that board opens as it was left

#### Scenario: Change level during play
- **WHEN** the player taps Change level in a daily Medium game and picks Hard
- **THEN** the day's Hard puzzle opens and the Medium game stays saved

### Requirement: Where Each Level Stands
In the day sheet the line under each level SHALL be its description when not started, "38 of 81 filled"
when in progress and "Out of mistakes" when lost. A level that was ever solved SHALL have a check mark and
say "Solved" before that, or "Solved · play again" when no game is kept.

#### Scenario: Mixed day
- **WHEN** Easy is solved, Medium has 38 cells filled and Hard is not started on 13 January
- **THEN** the sheet titled "Wednesday 13 January" shows "Solved · play again", "38 of 81 filled" and Hard's description

#### Scenario: Replay left unfinished
- **WHEN** the player solved Easy, played it again and left with 50 cells filled
- **THEN** Easy shows a check mark and "Solved · 50 of 81 filled", and picking it continues that board
