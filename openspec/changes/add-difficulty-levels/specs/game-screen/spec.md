## ADDED Requirements

### Requirement: Level Picker
Tapping **New Game** in a popup SHALL open a modal level sheet with three choices, **Easy**,
**Medium** and **Hard**, plus **Cancel**. The choice matching `snapshot.last_difficulty`
SHALL be visibly preselected. Picking a level SHALL close the sheet and start a new game at
that level (see Non-blocking New Game). Cancel SHALL return to the popup it came from. The
UI SHALL NOT decide or store the level itself; it SHALL only render the snapshot fields and
forward the choice.

#### Scenario: Pick Hard after winning
- **WHEN** the player taps New Game in the win popup and picks Hard
- **THEN** the sheet closes, the progress indicator shows, and a Hard game appears with "Hard" in the header

#### Scenario: Last level preselected
- **WHEN** the last game was Easy and the player taps New Game
- **THEN** Easy is shown as selected in the level sheet

#### Scenario: Cancel
- **WHEN** the player opens the level sheet from the game-over popup and taps Cancel
- **THEN** the game-over popup is shown again with Restart and New Game

## MODIFIED Requirements

### Requirement: Single Game Screen
Both apps (Jetpack Compose on Android, SwiftUI on iOS) SHALL show one screen containing,
top to bottom:
- a header with the title, the current level (`Easy`, `Medium` or `Hard` from
  `snapshot.difficulty`), and a mistakes indicator `Mistakes: n/3`;
- a square 9x9 board with thicker lines between 3x3 boxes;
- a 1–9 number pad;
- a **Restart** button, visible while playing;
- a modal popup for game over (Restart / New Game) and for a win (New Game);
- a modal level sheet opened from New Game (see Level Picker).

There SHALL be no navigation, menus, or other screens.

#### Scenario: App launch
- **WHEN** the app opens
- **THEN** the game screen is shown directly with the restored or new game, and the header shows its level

### Requirement: Non-blocking New Game
Puzzle generation SHALL run off the main thread (Kotlin `Dispatchers.Default`, Swift
`Task.detached`). The UI SHALL show a progress indicator over the board while it runs. This
covers every level, including Hard, which may take a few hundred milliseconds on slower phones.

#### Scenario: Tap New Game
- **WHEN** the player picks a level in the level sheet
- **THEN** the sheet and popup close, the UI stays responsive, and the new board appears when generation finishes
