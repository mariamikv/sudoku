## MODIFIED Requirements

### Requirement: Available Actions per Status
The core SHALL report which actions are available:

| Status | Available actions |
|---|---|
| `NoGame` | `NewGame` |
| `Playing` | `Restart`, `NewGame` |
| `Lost` | `UseEraser` when the player has one and used none in this game, `Restart`, `NewGame` |
| `Won` | `NewGame` |

A daily game SHALL report the same actions without `NewGame`. Calling an intent that is not available
SHALL be ignored and return the unchanged snapshot.

#### Scenario: New Game during play
- **WHEN** `new_game` is called while `Playing`
- **THEN** the current game is replaced by a new puzzle with mistakes = 0 and status `Playing`

#### Scenario: Restart is blocked after winning
- **WHEN** `restart` is called while `Won`
- **THEN** the snapshot is unchanged

#### Scenario: Lost with an eraser
- **WHEN** an ordinary game is lost, the player has 1 eraser and used none in this game
- **THEN** the available actions are `UseEraser`, `Restart` and `NewGame`

### Requirement: Losing
When the mistake counter reaches 3, the status SHALL become `Lost`. The board SHALL then
reject all entries and erasing, and keep its wrong digits visible. The available actions SHALL
be those listed for `Lost`. Only using an eraser or Restart SHALL return the game to `Playing`.

#### Scenario: Third mistake
- **WHEN** the player makes a wrong entry while mistakes = 2 and has no erasers
- **THEN** mistakes = 3, the status is `Lost`, the wrong digit stays on the board, and the available actions are `Restart` and `NewGame`
