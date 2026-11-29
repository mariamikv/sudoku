## MODIFIED Requirements

### Requirement: Write-Through Save
The core SHALL save the full session state (puzzle, solution, givens, entries, wrong digits,
mistakes, status, levels) to a single JSON file after **every** state-changing intent (correct
entry, wrong entry, erase, restart, new game). Saves SHALL be atomic: write to `game.json.tmp`,
flush, then rename over `game.json`. Nothing SHALL be saved while the status is `NoGame`.

#### Scenario: Process killed mid-game
- **WHEN** the player makes a move and the OS kills the app right after
- **THEN** on next launch the board shows that move and the same mistake count

#### Scenario: Wrong digit survives a restart of the app
- **WHEN** the player leaves a wrong 2 on the board and the app is killed
- **THEN** on next launch the cell still shows 2 marked wrong

#### Scenario: Crash during write
- **WHEN** the process dies while the temp file is being written
- **THEN** the previous `game.json` is still intact and loads successfully

### Requirement: Restore on Launch
On startup the core SHALL load `game.json` from the directory the platform provides
(Android `Context.filesDir`, iOS Application Support). Closing and reopening the app
SHALL NOT start a new game or reset the current one. The restored status SHALL be reported
as saved (`Playing`, `Lost` or `Won`), and the apps decide from it what Home offers
(see app-shell).

#### Scenario: Reopen during play
- **WHEN** the player closes the app with 20 cells filled and 1 mistake, then reopens it
- **THEN** the same puzzle is restored with those 20 cells filled and 1 mistake

#### Scenario: Reopen after losing
- **WHEN** the app was closed while `Lost`
- **THEN** on reopen the status is `Lost` and the available actions are Restart and New Game

### Requirement: First Launch and Corrupt Data
If no save file exists, the core SHALL start in `NoGame` without generating a puzzle. If the
file cannot be parsed or fails validation (wrong length, givens not matching the solution,
unknown version, unknown difficulty, invalid wrong digits), the core SHALL delete it and start
in `NoGame`, with `last_difficulty` taken from the file if that field can be read, otherwise
Medium. A bad file SHALL NOT cause a crash.

#### Scenario: Corrupt file
- **WHEN** `game.json` contains invalid JSON
- **THEN** the status is `NoGame` and the invalid file is gone

#### Scenario: First launch
- **WHEN** no save file exists
- **THEN** the status is `NoGame` and no save file is written

### Requirement: Versioned Format
The save file SHALL contain an integer `version` field (currently 3). Puzzle, solution, entries
and wrong digits SHALL be stored as compact 81-character digit strings (`0` = none). Version 2
added `difficulty` and `last_difficulty` as lowercase strings (`easy`, `medium`, `hard`);
version 3 adds `wrong`.

#### Scenario: Version present
- **WHEN** a game is saved
- **THEN** the JSON contains `"version": 3`, four 81-character strings (`puzzle`, `solution`, `entries`, `wrong`), and `difficulty` and `last_difficulty` fields

### Requirement: Save Format Migration
The core SHALL load older saves: a version 1 save as a Medium game (`difficulty` and
`last_difficulty` set to Medium), and version 1 and 2 saves with no wrong digits. Puzzle,
solution, entries, mistakes and status are kept. The next save SHALL write version 3.

#### Scenario: Update mid-game
- **WHEN** the app updates while a v1 save holds a game with 20 cells filled and 1 mistake
- **THEN** on launch the same game is restored with 20 cells filled, 1 mistake and level Medium

#### Scenario: Update from v2
- **WHEN** the app updates while a v2 save holds a Hard game with 1 mistake
- **THEN** on launch the same Hard game is restored with 1 mistake and no wrong digits

#### Scenario: Rewritten as v3
- **WHEN** a v1 or v2 save is loaded and the player makes a move
- **THEN** `game.json` contains `"version": 3` and a `wrong` field
