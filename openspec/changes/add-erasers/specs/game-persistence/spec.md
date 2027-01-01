## MODIFIED Requirements

### Requirement: Versioned Format
The save file SHALL contain an integer `version` field (currently 5). Puzzle, solution, entries
and wrong digits SHALL be stored as compact 81-character digit strings (`0` = none). Version 2
added `difficulty` and `last_difficulty` as lowercase strings (`easy`, `medium`, `hard`);
version 3 added `wrong`; version 4 added `notes`, an array of 81 numbers in which bit `d - 1` stands
for digit `d` (`0` = no notes), and `notes_mode`, true or false; version 5 adds `eraser_used`, true or
false, and `last_wrong`, the cell of the latest mistake from 0 to 80, or null.

#### Scenario: Version present
- **WHEN** a game is saved
- **THEN** the JSON contains `"version": 5`, four 81-character strings (`puzzle`, `solution`, `entries`, `wrong`), `notes` with 81 numbers from 0 to 511, `notes_mode`, `eraser_used`, `last_wrong`, and `difficulty` and `last_difficulty` fields

#### Scenario: Lost game reopened
- **WHEN** a game is lost, the app is killed and reopened, and the player uses an eraser
- **THEN** the digit of the third mistake is the one removed

### Requirement: Save Format Migration
The core SHALL load older saves: a version 1 save as a Medium game (`difficulty` and
`last_difficulty` set to Medium), version 1 and 2 saves with no wrong digits, version 1 to 3 saves with no
notes and notes mode off, and version 1 to 4 saves with no eraser used and no last wrong cell. Puzzle,
solution, entries, mistakes, status and, from the version that has them, wrong digits, notes and notes mode
are kept. The next save SHALL write version 5.

#### Scenario: Update mid-game
- **WHEN** the app updates while a v1 save holds a game with 20 cells filled and 1 mistake
- **THEN** on launch the same game is restored with 20 cells filled, 1 mistake and level Medium

#### Scenario: Update from v2
- **WHEN** the app updates while a v2 save holds a Hard game with 1 mistake
- **THEN** on launch the same Hard game is restored with 1 mistake and no wrong digits

#### Scenario: Update from v3
- **WHEN** the app updates while a v3 save holds a game with a wrong 2 on the board
- **THEN** on launch the same game is restored with the wrong 2, no notes, and notes mode off

#### Scenario: Update from v4
- **WHEN** the app updates while a v4 save holds a lost game with notes, and the player later uses an eraser on it
- **THEN** the game returns to play with 2 mistakes and its notes, and the wrong digits stay until erased

#### Scenario: Rewritten as v5
- **WHEN** a v1 to v4 save is loaded and the player makes a move
- **THEN** `game.json` contains `"version": 5`, an `eraser_used` field and a `last_wrong` field
