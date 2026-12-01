# Change: Redesign the apps ("paper and ink") with Home, Settings and persistent wrong digits

## Why
The apps are one Material screen with modal popups. A full design now exists (Design canvas
"Sudoku — Mobile UI & Design System": colour tokens, type, buttons, components, icon, splash,
every screen in light and dark on Android and iPhone, accessibility, 200% font scale, RTL).
It adds a Home screen, a Settings sheet with a theme choice, a Privacy Policy screen, a new
board and number pad, in-screen end-of-game cards, an app icon and a splash screen.

Five parts of the design change game rules, not only the look: wrong digits stay on the board
until erased, New Game is allowed during play, the app can be in a "no game yet" state, the
game ends in cards rather than popups, and the level sheet no longer preselects a level.

## What Changes
- **game-session (core)**
  - A wrong digit now **stays** in its cell, marked wrong, and still counts as a mistake.
    Typing another digit into that cell replaces it (counting again if it is wrong too).
    Correct digits stay locked.
  - New **Erase** intent: clears a wrong digit from the selected cell. It never removes a
    given or a correct digit, and never gives a mistake back.
  - **New Game is available in every status**, including `Playing`.
  - New `NoGame` status: the core can exist without a game (first launch, unreadable save).
    Only New Game is available in it.
  - Snapshot gains `wrong` (81 flags). `cells` shows wrong digits too. `remaining` counts only
    givens and correct digits.
  - **BREAKING (FFI):** `GameStatus::NoGame`, `GameController.erase()`, `GameSnapshot.wrong`;
    `actions` for `Playing` is now `[Restart, NewGame]`.
- **game-persistence (core)**
  - Save format **v3** adds the wrong digits. v1 and v2 saves still load, with no wrong digits.
  - First launch and an unreadable save no longer create a game. The core starts in `NoGame`
    and removes the unreadable file.
  - Relaunch always opens Home, so the restored status is no longer shown as a popup.
- **game-screen**
  - New header (back to Home, level title, a mistakes pill with dots), new board cell states
    (selected outline, peer tint, same-digit pill, wrong digit with underline and hatching,
    keyboard focus ring), and a 5×2 number pad with per-digit counts, a completed state and Erase.
  - **Restart and New Game** are both shown during play. New Game opens the level sheet, which
    warns that it replaces the current game.
  - The win and game-over **popups are replaced**: a Solved bottom sheet (New Game, Home) over the board,
    and an in-screen Out of mistakes card (Restart, New Game, Home).
  - The level sheet shows a short description per level and no preselection.
- **app-shell (new capability)**: Home screen (Resume / New Game), navigation between Home,
  Game and Privacy Policy, Settings sheet (theme System / Light / Dark, Privacy Policy link),
  the theme preference, splash screen and app icon on both platforms.
- **visual-design (new capability)**: colour tokens for light and dark with checked contrast,
  bundled Inter and Fraunces fonts, spacing and corner radius scales, motion with Reduce Motion
  fallbacks, font scaling to 200%, and right-to-left layout rules.

### Out of scope
Pencil marks / notes, hints, undo, timers and statistics, tablet layouts and new landscape
designs (landscape keeps today's side-by-side arrangement with the new components), localisation beyond the RTL layout rules (strings stay English for now), and the
final Privacy Policy wording (`[DATE]` and `[CONTACT EMAIL]` are filled in before release).

## Impact
- Affected specs: `game-session`, `game-persistence`, `game-screen` (modified); `app-shell`,
  `visual-design` (new). `sudoku-engine` is unchanged.
- Affected code: `core/sudoku-core` (`session.rs`, `game.rs`, `store.rs`, tests),
  `core/sudoku-ffi`, the whole Android `ui/` package, `GameViewModel`, `MainActivity`,
  resources (fonts, icon, splash theme), and every iOS view, `GameModel`, the asset catalog
  and `Info.plist`. Compose UI tests and XCUITests are rewritten for the new flows.
- New dependencies: `androidx.navigation:navigation-compose`, `androidx.core:core-splashscreen`,
  `androidx.datastore:datastore-preferences` (theme). Fonts: Inter and Fraunces (SIL OFL 1.1),
  bundled with their licence files.
- Removed: Android wallpaper (dynamic) colours and the `playerEntryColor` workaround, since the
  design uses a fixed palette.
- Sequencing: depends on `add-mvp-sudoku-game` and `add-difficulty-levels`. Their specs are the
  base for this change's deltas, so archive both (MVP first) before this one.
- Risks: the wrong-digit rule changes how the game feels and touches the save format (guarded
  by migration fixtures for v1 and v2); a larger UI surface on two platforms (guarded by
  ViewModel / GameModel tests and UI tests per flow).
