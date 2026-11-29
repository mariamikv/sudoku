## Purpose

The single game screen in the Android (Jetpack Compose) and iOS (SwiftUI) apps: what it shows, how it reacts to taps and mistakes, and how it stays accessible.

## ADDED Requirements

### Requirement: Single Game Screen
Both apps (Jetpack Compose on Android, SwiftUI on iOS) SHALL show one screen containing,
top to bottom:
- a header with the title, "Medium", and a mistakes indicator `Mistakes: n/3`;
- a square 9x9 board with thicker lines between 3x3 boxes;
- a 1–9 number pad;
- a **Restart** button, visible while playing;
- a modal popup for game over (Restart / New Game) and for a win (New Game).

There SHALL be no navigation, menus, or other screens in the MVP.

#### Scenario: App launch
- **WHEN** the app opens
- **THEN** the game screen is shown directly with the restored or new game

### Requirement: Board Rendering
The board SHALL visually tell apart: givens (bold / primary color), player entries
(regular / accent color), the selected cell, cells in the selected cell's row, column and
box (subtle highlight), and cells holding the same digit as the selected cell.

#### Scenario: Selection highlight
- **WHEN** the player selects a cell holding 7
- **THEN** its row, column and box are lightly highlighted, and every other 7 on the board is highlighted

### Requirement: Wrong Entry Feedback
When the snapshot carries `last_error`, the UI SHALL at once draw the wrong digit in the
target cell in the theme's error color (red), fade it out after ~800 ms leaving the cell
empty, briefly turn the mistakes counter the same red, and play a short error haptic.
Haptics SHALL respect the system setting.

#### Scenario: Wrong entry
- **WHEN** the player enters a wrong digit
- **THEN** the device vibrates briefly, and the digit shows in red in the cell, then disappears

#### Scenario: Correct entry has no error feedback
- **WHEN** the player enters a correct digit
- **THEN** the digit shows in the normal entry color and there is no error vibration

#### Scenario: Platform haptics
- **WHEN** a wrong digit is entered
- **THEN** Android uses `HapticFeedbackConstants.REJECT` (API 30+), falling back to a ~50 ms `Vibrator` one-shot, and iOS uses `UINotificationFeedbackGenerator().notificationOccurred(.error)`

#### Scenario: Haptics turned off
- **WHEN** the device has haptics turned off and a wrong digit is entered
- **THEN** there is no vibration, and the red digit still shows

### Requirement: Third Mistake Feedback
The third mistake SHALL use a stronger haptic than other mistakes, played before the
game-over popup appears.

#### Scenario: Third mistake
- **WHEN** the player makes the third mistake
- **THEN** Android plays a long-press (~150 ms) haptic and iOS a `.heavy` impact, and then the game-over popup appears

### Requirement: Restart Button During Play
While the status is `Playing`, a **Restart** button SHALL be visible below the number pad.
No **New Game** button SHALL be shown while playing.

#### Scenario: Restart mid-game
- **WHEN** the player taps Restart while playing
- **THEN** the same puzzle is reset with mistakes = 0

### Requirement: End-of-Game Popups
The UI SHALL show a modal popup when the game ends. The popup cannot be dismissed
by tapping outside it or by the back gesture.
- `Lost`: title "Game over", text "You made 3 mistakes", buttons **Restart** and **New Game**.
- `Won`: title "Puzzle solved!", button **New Game**.

While a popup is shown, the board and number pad SHALL be disabled. The popup SHALL also
appear when the app is reopened in the `Lost` or `Won` state.

#### Scenario: Lost popup
- **WHEN** the status becomes `Lost`
- **THEN** a popup with Restart and New Game appears and the number pad is disabled

#### Scenario: Won popup
- **WHEN** the status becomes `Won`
- **THEN** a popup with only New Game appears and the number pad is disabled

#### Scenario: Popup survives relaunch
- **WHEN** the app is closed while the game-over popup is shown, then reopened
- **THEN** the same game-over popup is shown again

### Requirement: Non-blocking New Game
Puzzle generation SHALL run off the main thread (Kotlin `Dispatchers.Default`, Swift
`Task.detached`). The UI SHALL show a progress indicator over the board while it runs.

#### Scenario: Tap New Game
- **WHEN** the player taps New Game in a popup
- **THEN** the popup closes, the UI stays responsive, and the new board appears when generation finishes

### Requirement: Accessibility and Layout
Every cell SHALL have an accessibility label such as "Row 3, column 5, 7, given" or
"Row 3, column 5, empty". The layout SHALL fit portrait phone screens from 320 pt / 360 dp
wide, and it SHALL support light and dark themes.

#### Scenario: Screen reader
- **WHEN** TalkBack or VoiceOver focuses an empty cell
- **THEN** it reads the row, column and "empty"
