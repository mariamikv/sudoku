# Design: redesign-paper-and-ink

## Context
The visual source of truth is the Design canvas "Sudoku — Mobile UI & Design System"
(https://claude.ai/code/artifact/8754ca37-d182-47f2-bb83-cf11c895f834). Its pages:
*Design system* (colour tokens, type / spacing / radii / elevation, buttons, component specs),
*Icon & splash*, *Screens* (Home, Difficulty sheet, Game, Settings sheet, Privacy Policy, each in
Android light/dark and iPhone light/dark), and *Accessibility* (labels, focus order, Reduce
Motion, colour-vision simulation, 200% font scale, RTL). This document records the decisions
that the canvas leaves open and the rule changes it implies. Pixel values come from the canvas.

## Goals / Non-goals
- **Goals:** match the canvas on both platforms; keep every rule in `sudoku-core`; keep old
  saves; meet the canvas's accessibility spec (labels, focus, contrast, 200%, RTL, Reduce Motion).
- **Non-goals:** notes, hints, undo, statistics, tablet layouts, translated strings.

## Decisions

### 1. Wrong digits stay on the board (core)
`Session` gets `wrong: [u8; 81]` (0 = none) next to `entries`.

`enter_at(i, d)` while `Playing`:
| Cell holds | `d` | Result |
|---|---|---|
| given or correct digit | any | `Ignored` |
| wrong digit `d` (same) | — | `Ignored`: no second mistake for the same digit |
| empty or a different wrong digit | solution digit | `Correct`: `entries[i] = d`, `wrong[i] = 0`, locked |
| empty or a different wrong digit | other digit | `Wrong`: `wrong[i] = d`, mistakes + 1, `last_error`, `error_seq` + 1 |

`erase()` clears `wrong[selected]` and returns true only if there was a wrong digit and the
status is `Playing`. It does not touch mistakes, `last_error` or `error_seq`. An erase is saved.

On `Lost` the board freezes with its wrong digits visible. Restart and New Game clear them.
Winning is unchanged: every non-given cell holds its correct digit (`empty_left == 0`); wrong
digits never count as filled.

Snapshot: `cells[i]` = given, correct or wrong digit (0 = empty); `wrong[i]` = true when the digit
is wrong. `remaining[d-1]` counts givens and correct digits only, so "4 left" means four more
correct 5s are needed and the key's completed state means all nine are placed correctly.
"38 of 81 filled" on Home is `81 − Σ remaining`, so no extra field is needed.

*Alternative considered:* keep the flash-and-vanish rule and drop Erase. Rejected: the canvas
draws persistent wrong cells (label "incorrect", underline, hatch) and an always-present Erase key.

### 2. New Game in every status (core)
`GameStatus::actions()`: `Playing → [Restart, NewGame]`, `Lost → [Restart, NewGame]`,
`Won → [NewGame]`, `NoGame → [NewGame]`. The UI's confirmation is the level sheet's warning
("Starting a new game replaces your saved Medium game."), shown when the status is `Playing`.
The core does not ask for confirmation.

### 3. `NoGame` status (core)
Chosen over `Option<GameSnapshot>` at the FFI boundary: one snapshot type keeps both UIs simple.
In `NoGame` the snapshot has 81 zeros, no givens, no selection, mistakes 0, `wrong` all false,
`remaining` all 9, `actions = [NewGame]`, and `difficulty` = `last_difficulty` = the readable
`last_difficulty` of an unreadable file, else Medium. `select`, `enter`, `erase` and `restart`
are ignored. Nothing is saved while in `NoGame`.

`Game::open`: no file → `NoGame`. Unreadable file → read the `last_difficulty` hint, delete
the file, `NoGame`. (Previously both generated a Medium game; generating at launch is no longer
needed because the player picks a level from Home.)

Home shows **Resume** only when the status is `Playing`. After `Won` or `Lost` it shows only
New Game; the finished game stays saved until a new one replaces it.

### 4. Save format v3 (core)
`SAVE_VERSION = 3`; new field `wrong`: an 81-character digit string (`0` = none), required in v3.
v1 and v2 load with `wrong` all zero (v1 also as Medium, as today). A v3 file whose `wrong` has
the wrong length, marks a given or correct cell, or holds a digit equal to the solution is
corrupt. The next save writes v3. Fixture files for v1 and v2 live in `tests/fixtures/`.

### 5. Screens and navigation
| | Android | iOS |
|---|---|---|
| Stack | `navigation-compose` with type-safe routes: `Home`, `Game` | `NavigationStack` with a `Route` enum |
| Sheets | `ModalBottomSheet` (difficulty, settings) | `.sheet` + `.presentationDetents([.medium, .large])` + `.presentationDragIndicator(.visible)` |
| Start | Splash → Home, always | Launch screen → Home, always |

Flows: Home → New Game → level sheet → Game (progress over the board while generating).
Home → Resume → Game. Home → gear → Settings sheet → Privacy Policy (opens
https://mariamikv.github.io/sudoku-privacy-policy/ in the browser; the sheet stays open). Game → back → Home (the game stays saved). Game → New Game (during play, or on the end-of-game sheet)
→ level sheet → new game in place. Cancel / scrim / swipe / Back closes a sheet and returns focus
to the button that opened it.

Hierarchy: Home has one primary button (Resume if `Playing`, else New Game). On the game screen
Restart is a text button and New Game a tonal button. Solved sheet: New Game primary, Home secondary.
Out-of-mistakes sheet: Restart primary, Home and New Game secondary. Secondary is one style everywhere
(changed at the user's request; the canvas drew it outlined): filled with `tonal`, `primary` label,
same shape and 56dp height as primary, so the sheets show just two button styles.

**Both results are bottom sheets** (changed after the first build, at the user's request; the
canvas drew an in-screen Solved card): when the game ends the pad and buttons go away and a
modal sheet (`ModalBottomSheet` / `.sheet`) opens over the frozen board. It is dismissible like
any sheet; once dismissed, the same actions take the pad's place (Won: Home text + New Game
tonal; Lost: Restart text + New Game tonal, Home text below) so the player can study the board
and still go on. Opening the level sheet from it hides it; Cancel brings it back (it shows while
the game has ended, the level sheet is closed and the player has not dismissed it). iOS presents
the level sheet after the result sheet has closed, to avoid two presentations at once.

Sheet layout (tightened at the user's request, so the sheet is short and reads left to right):
drag handle; a header row with the 48dp status circle (check in `success` / "x" in `error`) and,
beside it, the title (Fraunces 600 30, in the accent colour) over a one-line summary; two equal
tiles on `note` (label 12 `textMuted`, value 17 semibold): **Level** and **Mistakes** ("1 of 3");
then the primary action full width and the remaining actions below it (Won: Home secondary, full
width; Lost: Home + New Game secondary, side by side). Padding 20 sides; bottom 24 plus the navigation
bar on Android, 8 plus the sheet's bottom safe area on iOS (no empty band under the buttons). The sheet height fits its
content (iOS: a `.height` detent measured from the content, plus `.large` for large text).

The `Lost` result is not in the canvas; it reuses the Solved layout with an "x" in `error`,
title "Out of mistakes".

### 6. Theme preference
System / Light / Dark is a UI preference, not a game rule, so it lives in platform storage:
Android `DataStore<Preferences>` key `theme`, iOS `@AppStorage("theme")`. Default System. The
Rust save file does not change for it. The Privacy Policy states that the theme is stored locally.

### 7. Colour tokens and type
Tokens exactly as in the canvas *Colour tokens* board (light / dark):
`background #F6F1E7/#14120E`, `surface #FFFCF5/#1E1B16`, `primary #2B4C7E/#A9C2EE`,
`onPrimary #FFFFFF/#0F2140`, `boardLineThin #857B6A/#7F7567`, `boardLineThick #2A251F/#D9D0C0`,
`textGiven #1F1B16/#F1EADC`, `textEntry #2B4C7E/#A9C2EE`, `textMuted #5F574B/#B3A996`,
`selection #D6E1F2/#2E405F`, `peer #ECE5D6/#2A261F`, `sameDigit #C3D3EC/#32466A`,
`error #A8261C/#F7B7B0`, `success #2D6A3E/#93CFA0`; plus the supporting colours used on the
boards (`rule`, `tonal`, `raised #24211B` dark, `scrim` 45% / 60%, `primaryPressed`, disabled).
Android: a custom `ColorScheme` for Material slots and a `SudokuColors` `CompositionLocal` for
board-only tokens. iOS: one asset-catalog colour set per token with Any / Dark appearances.
A unit test on each platform checks every pair the canvas lists against its contrast minimum
(4.5:1 text, 3:1 lines, icons and focus rings).

Fonts: Inter (UI, digits) and Fraunces (wordmark, screen titles, card titles), both bundled
under SIL OFL 1.1 with `OFL.txt`. Board and pad digits use tabular lining figures (Compose
`fontFeatureSettings = "tnum, lnum"`, SwiftUI `.monospacedDigit()`). Type ramp as in the
*Type, spacing, radii, elevation* board. Spacing: 4dp base (4, 8, 12, 16, 20, 24, 32, 48).
Radii: 4, 8 (board), 14 (keys, notes), 20 (buttons, rows), 28 (sheet top), full (pills).

### 8. Board and pad geometry
Board side = screen width − 16dp (38dp cells at 360dp, 41pt at 393pt), capped so that header,
board, pad and buttons fit the height; border 2.5dp `boardLineThick`, radius 8, box lines 2.5dp,
cell lines 1dp. Digits 0.6 × cell. Selected: `selection` fill + 2.5dp inset `primary` outline.
Same digit: a round pill (0.78 × cell) in `sameDigit` behind givens and correct digits that match
the selected cell's digit (wrong digits do not get the pill). Wrong: `error` digit (weight 500),
a 2.5dp underline bar and a 135° hatch at ~19% `error`. Keyboard focus: a double ring (ink +
paper), distinct from selection. Every state has a non-colour cue; the *Colour-vision
simulation* board is the acceptance reference.

Pad: 5 columns × 2 rows (1–5 / 6–9 + Erase), keys 60dp tall, radius 14, gap 8. Digit Inter 500
24 with "n left" under it (Inter 500 12, `textMuted`). Completed (`remaining == 0`): dashed 1.5dp
outline, no fill, a check mark in place of the count; still focusable, does nothing.
Erase always shows its word and sends `erase()`.

### 9. Splash and icon
Android: `core-splashscreen`, `windowSplashScreenBackground` = `background`, icon background
`#2B4C7E`, `setKeepOnScreenCondition` until the first snapshot is read, then the exit animation
(icon scale 1 → 0.85 + fade 220ms; Home fades in and rises 8dp over 360ms). iOS: `UILaunchScreen`
in `Info.plist` with a colour set and a 120pt image; the first SwiftUI view draws the same mark
and runs the same exit. Icon: Android adaptive icon (108dp, background `#2B4C7E`, foreground
vector, monochrome layer for themed icons); iOS 1024 master plus dark and tinted variants.
All drawn from the canvas *App icon* board.

### 10. Motion and accessibility
Motion (Reduce Motion fallback in brackets): sheet slide 300ms [fade 150ms]; selection fade
120ms [instant]; wrong entry 2× shake 240ms [no shake, mark + haptic]; solved box-by-box ink wash
540ms [card appears]; theme crossfade 200ms [instant]; splash exit 480ms [crossfade 150ms].
Nothing over 600ms, nothing flashes. Android reads `ANIMATOR_DURATION_SCALE`; iOS
`accessibilityReduceMotion`.

Labels, focus order and announcements as in the *Screen reader, focus, motion, RTL* board. The
board is one focus stop; arrows / D-pad move the selection; Switch Access scans row then cell.
The mistakes pill is a polite live region; "Puzzle solved. Medium, 1 mistake." is assertive and
focus moves to New Game. Font scale up to 200%: buttons use min-height and wrap; the theme
control stacks vertically from 150%; sheets go to their large detent and scroll; board digits
do not scale (iOS: Large Content Viewer on cells and keys). RTL mirrors header order, chevrons,
text alignment and the theme control; the board, pad order and digits stay left-to-right.

### 11. Test identifiers and layouts kept
Kept as they are (Compose `testTag`, SwiftUI `accessibilityIdentifier`): `cell_N`, `digit_N`,
`restart`, `mistakes`, `difficulty` (header title), `level_sheet`, `level_easy`, `level_medium`,
`level_hard`, `level_cancel`. Removed with the popups: `dialog_new_game`. New: `erase`,
`new_game` (game screen), `solved_sheet`, `lost_sheet`, `card_restart`, `card_new_game`, `card_home` (in the sheets), `won_new_game`, `won_home`, `lost_restart`, `lost_new_game`, `lost_home` (after dismissal),
`back`, `home_resume`, `home_new_game`, `settings`, `settings_sheet`,
`theme_system`, `theme_light`, `theme_dark`, `privacy`. The UI tests in
`android/app/src/androidTest` and `ios/SudokuUITests` are updated in the same task as the screen
they cover.

Landscape keeps today's arrangement (board on one side, controls on the other) built from the
new components; iPhone SE (320 pt) is checked in the iOS CI snapshot run, and 360 dp on the
emulator. Player digits stay distinguishable from givens through `textEntry` vs `textGiven`
plus weight (400 vs 700), so the monochrome-wallpaper workaround (`playerEntryColor`) is removed
together with dynamic colour.

## Risks / Trade-offs
- *Persistent wrong digits change the feel of the game.* Same mistake limit and haptics; the
  difference is only that the digit stays until erased or replaced.
- *Unreadable saves are now deleted rather than replaced by a fresh game.* The player loses
  nothing more than before (the old game was already lost); Home simply shows New Game.
- *Two platforms, many screens.* Each flow gets a ViewModel / GameModel test first and one UI test.

## Migration Plan
1. Ship core v3 with migration fixtures (v1, v2 → v3) before any UI depends on `wrong`.
2. An installed app with a v2 `Playing` save opens on Home with Resume; the game continues with
   no wrong digits. A v2 `Lost` / `Won` save opens on Home with only New Game.

## Open Questions
- None for the Privacy Policy: it is hosted at https://mariamikv.github.io/sudoku-privacy-policy/
  (repo `mariamikv/sudoku-privacy-policy`, effective 2026.12.01), the same URL as the store listings.
  It replaced the in-app screen (task 9.2) so the app and the stores show one text.
