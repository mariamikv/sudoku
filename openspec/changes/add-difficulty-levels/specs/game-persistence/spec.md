## ADDED Requirements

### Requirement: Save Format Migration
The core SHALL load a version 1 save as a Medium game: puzzle, solution, entries, mistakes
and status are kept, and `difficulty` and `last_difficulty` are set to Medium. The next save
SHALL write version 2.

#### Scenario: Update mid-game
- **WHEN** the app updates while a v1 save holds a game with 20 cells filled and 1 mistake
- **THEN** on launch the same game is shown with 20 cells filled, 1 mistake and level Medium

#### Scenario: Rewritten as v2
- **WHEN** a v1 save is loaded and the player makes a move
- **THEN** `game.json` contains `"version": 2` and `"difficulty": "medium"`

## MODIFIED Requirements

### Requirement: First Launch and Corrupt Data
If no save file exists, or it cannot be parsed or fails validation (wrong length, givens
not matching the solution, unknown version, unknown difficulty), the core SHALL start a
fresh game and overwrite the bad file. The fresh game SHALL use the file's `last_difficulty`
if that field can be read, otherwise Medium. A bad file SHALL NOT cause a crash.

#### Scenario: Corrupt file
- **WHEN** `game.json` contains invalid JSON
- **THEN** a new Medium game starts and a valid `game.json` replaces the invalid one

#### Scenario: First launch
- **WHEN** no save file exists
- **THEN** a new Medium game starts

### Requirement: Versioned Format
The save file SHALL contain an integer `version` field (currently 2). Puzzle, solution
and entries SHALL be stored as compact 81-character digit strings. Version 2 adds
`difficulty` and `last_difficulty` as lowercase strings (`easy`, `medium`, `hard`).

#### Scenario: Version present
- **WHEN** a game is saved
- **THEN** the JSON contains `"version": 2`, three 81-character strings, and `difficulty` and `last_difficulty` fields
