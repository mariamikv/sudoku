## MODIFIED Requirements

### Requirement: Write-Through Save
The core SHALL save the full session state (puzzle, solution, givens, entries, wrong digits, notes,
notes mode, mistakes, status, levels) to a single JSON file after **every** state-changing intent (correct
entry, wrong entry, note added or removed, notes mode switched, erase, restart, new game). Saves SHALL be atomic: write to
`game.json.tmp`, flush, then rename over `game.json`. Nothing SHALL be saved while the status is
`NoGame`.

#### Scenario: Process killed mid-game
- **WHEN** the player makes a move and the OS kills the app right after
- **THEN** on next launch the board shows that move and the same mistake count

#### Scenario: Wrong digit survives a restart of the app
- **WHEN** the player leaves a wrong 2 on the board and the app is killed
- **THEN** on next launch the cell still shows 2 marked wrong

#### Scenario: Notes survive a restart of the app
- **WHEN** a cell has notes 2, 4, another has notes under a wrong digit, and the app is killed
- **THEN** on next launch the first cell shows 2, 4, and erasing the wrong digit shows the second cell's notes

#### Scenario: Notes mode survives a restart of the app
- **WHEN** notes mode is on and the app is killed
- **THEN** on next launch notes mode is still on

#### Scenario: Crash during write
- **WHEN** the process dies while the temp file is being written
- **THEN** the previous `game.json` is still intact and loads successfully

### Requirement: First Launch and Corrupt Data
If no save file exists, the core SHALL start in `NoGame` without generating a puzzle. If the
file cannot be parsed or fails validation (wrong length, givens not matching the solution,
unknown version, unknown difficulty, invalid wrong digits, invalid or missing notes or notes mode), the core SHALL delete it
and start in `NoGame`, with `last_difficulty` taken from the file if that field can be read, otherwise
Medium. A bad file SHALL NOT cause a crash.

#### Scenario: Corrupt file
- **WHEN** `game.json` contains invalid JSON
- **THEN** the status is `NoGame` and the invalid file is gone

#### Scenario: Invalid notes
- **WHEN** a version 4 file has notes on a given cell
- **THEN** the status is `NoGame` and the invalid file is gone

#### Scenario: First launch
- **WHEN** no save file exists
- **THEN** the status is `NoGame` and no save file is written

### Requirement: Versioned Format
The save file SHALL contain an integer `version` field (currently 4). Puzzle, solution, entries
and wrong digits SHALL be stored as compact 81-character digit strings (`0` = none). Version 2
added `difficulty` and `last_difficulty` as lowercase strings (`easy`, `medium`, `hard`);
version 3 added `wrong`; version 4 adds `notes`, an array of 81 numbers in which bit `d - 1` stands
for digit `d` (`0` = no notes), and `notes_mode`, true or false.

#### Scenario: Version present
- **WHEN** a game is saved
- **THEN** the JSON contains `"version": 4`, four 81-character strings (`puzzle`, `solution`, `entries`, `wrong`), `notes` with 81 numbers from 0 to 511, `notes_mode`, and `difficulty` and `last_difficulty` fields

### Requirement: Save Format Migration
The core SHALL load older saves: a version 1 save as a Medium game (`difficulty` and
`last_difficulty` set to Medium), version 1 and 2 saves with no wrong digits, and version 1, 2 and 3
saves with no notes and notes mode off. Puzzle, solution, entries, mistakes, status and, from version 3, wrong digits are
kept. The next save SHALL write version 4.

#### Scenario: Update mid-game
- **WHEN** the app updates while a v1 save holds a game with 20 cells filled and 1 mistake
- **THEN** on launch the same game is restored with 20 cells filled, 1 mistake and level Medium

#### Scenario: Update from v2
- **WHEN** the app updates while a v2 save holds a Hard game with 1 mistake
- **THEN** on launch the same Hard game is restored with 1 mistake and no wrong digits

#### Scenario: Update from v3
- **WHEN** the app updates while a v3 save holds a game with a wrong 2 on the board
- **THEN** on launch the same game is restored with the wrong 2, no notes, and notes mode off

#### Scenario: Rewritten as v4
- **WHEN** a v1, v2 or v3 save is loaded and the player makes a move
- **THEN** `game.json` contains `"version": 4`, a `notes` field and a `notes_mode` field
