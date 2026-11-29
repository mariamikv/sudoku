## Purpose

How the current game survives the app being closed, killed or updated: one versioned save file, written atomically after every change and restored on launch.

## ADDED Requirements

### Requirement: Write-Through Save
The core SHALL save the full session state (puzzle, solution, givens, entries, mistakes,
status) to a single JSON file after **every** state-changing intent (correct entry,
wrong entry, restart, new game). Saves SHALL be atomic: write to `game.json.tmp`, flush,
then rename over `game.json`.

#### Scenario: Process killed mid-game
- **WHEN** the player makes a move and the OS kills the app right after
- **THEN** on next launch the board shows that move and the same mistake count

#### Scenario: Crash during write
- **WHEN** the process dies while the temp file is being written
- **THEN** the previous `game.json` is still intact and loads successfully

### Requirement: Restore on Launch
On startup the core SHALL load `game.json` from the directory the platform provides
(Android `Context.filesDir`, iOS Application Support). Closing and reopening the app
SHALL NOT start a new game or reset the current one. The restored status is shown as saved:
- `Playing` → the game continues,
- `Lost` → the board is locked and the game-over popup (Restart / New Game) is shown,
- `Won` → the board is locked and the win popup (New Game) is shown.

#### Scenario: Reopen during play
- **WHEN** the player closes the app with 20 cells filled and 1 mistake, then reopens it
- **THEN** the same puzzle is shown with those 20 cells filled and 1 mistake

#### Scenario: Reopen after losing
- **WHEN** the app was closed while `Lost`
- **THEN** on reopen the status is `Lost` and the available actions are Restart and New Game

### Requirement: First Launch and Corrupt Data
If no save file exists, or it cannot be parsed or fails validation (wrong length, givens
not matching the solution, unknown version), the core SHALL start a fresh Medium game and
overwrite the bad file. A bad file SHALL NOT cause a crash.

#### Scenario: Corrupt file
- **WHEN** `game.json` contains invalid JSON
- **THEN** a new game starts and a valid `game.json` replaces the invalid one

### Requirement: Versioned Format
The save file SHALL contain an integer `version` field (starting at 1). Puzzle, solution
and entries SHALL be stored as compact 81-character digit strings.

#### Scenario: Version present
- **WHEN** a game is saved
- **THEN** the JSON contains `"version": 1` and three 81-character strings
