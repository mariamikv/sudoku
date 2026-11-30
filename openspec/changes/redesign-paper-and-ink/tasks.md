Prerequisite: `add-mvp-sudoku-game` and `add-difficulty-levels` are archived (MVP first) before
this change is archived. Implementation can start before that; the deltas below are written
against their specs.

## 1. Core: wrong digits, Erase, New Game, NoGame (Rust, `sudoku-core`)
- [x] 1.1 `Session.wrong`: wrong digits stay in the cell; the entry table in design §1 (correct over wrong, wrong over wrong, same wrong digit ignored); `remaining` counts givens + correct only; win ignores wrong digits. Tests for every scenario in `specs/game-session` "Digit Entry and Mistakes", "Winning", "Snapshot API". Until 1.5 wrong digits are not saved (`Session::restore` starts with none), so the Rust and iOS reopen tests skip the wrong cell; until 2.1 / 4.x / 5.x the apps draw a wrong digit like a player entry. Tests that lost with the same wrong digit three times now use three different digits
- [x] 1.2 `erase()` intent (selected wrong digit only; ignored otherwise and outside `Playing`; mistakes / `last_error` / `error_seq` unchanged). Tests for "Erase". `Session::erase` + `Game::erase` (saved when it changes something); FFI in 2.1
- [x] 1.3 `GameStatus::actions()`: `Playing → [Restart, NewGame]`; `new_game` accepted while `Playing`; restart clears wrong digits. Tests for "Available Actions per Status", "Restart", "New Game", "Losing". Neither app shows New Game during play until 4.x / 5.x; their test fakes and the iOS core link test now expect `[Restart, NewGame]` while playing
- [x] 1.4 `GameStatus::NoGame`: empty snapshot, only `NewGame`, other intents ignored, nothing saved. Tests for "Game State Machine". `Session::no_game(level)`; `Store::save` writes nothing for it. The FFI `GameStatus::NoGame` variant came here too (Gradle regenerates the bindings, and the status mapping is exhaustive); the apps treat it as "no popup" until 1.6 / 2.1
- [x] 1.5 Save format v3 (`wrong` field, validation per design §4); v1/v2 load with no wrong digits; fixture files `tests/fixtures/save_v1.json`, `save_v2.json`. Tests for `specs/game-persistence` "Versioned Format", "Save Format Migration", "Write-Through Save". Scenario map in `tests/redesign_scenarios.rs`; the 1.1 reopen workarounds (Rust and iOS) are removed
- [x] 1.6 `Game::open`: no file → `NoGame`; unreadable file → delete it, `NoGame`, `last_difficulty` from its hint else Medium. Tests for "First Launch and Corrupt Data", "Restore on Launch". Integration tests open through `tests/common::open_game` (starts Medium when there is no game). Until Home (4.1 / 5.1) both apps start a game at the last level when they receive `NoGame` at launch (view-model glue, tested)

## 2. FFI and bindings
- [x] 2.1 UniFFI: `GameStatus::NoGame`, `GameController.erase()`, `GameSnapshot.wrong`. Regenerate bindings (`scripts/gen-bindings.sh`), build Android native libs; bindings stay uncommitted. Android and iOS compile with the new status handled (temporary: `NoGame` shows the level sheet on today's screen until 4.x). `NoGame` landed in 1.4 and the temporary handling in 1.6 (a game starts at the last level). Here: `erase()` and `wrong`, `GameViewModel.erase()` / `GameModel.erase()` (forwarding, tested), fakes updated. Gradle regenerated the Kotlin bindings and built the native libs (`assembleDebug`); the Swift bindings are built in iOS CI

## 3. Visual foundation (both platforms)
- [x] 3.1 Android: `SudokuColors` tokens (light/dark) + custom `ColorScheme`; dynamic colour and `playerEntryColor` removed; JVM unit test for every contrast pair in design §7. `ui/theme/Colors.kt` (tokens, `LocalSudokuColors`, `contrastRatio`), `ColorContrastTest` (24 pairs per theme, incl. wrong digits on selection and peer); `EntryColorTest` removed with the workaround
- [x] 3.2 Android: bundle Inter + Fraunces (`res/font`, `OFL.txt`), `Typography` ramp, `tnum lnum` digits, spacing / radius constants. Variable TTFs from github.com/google/fonts (`res/font/inter.ttf`, `fraunces.ttf`; licences in `assets/licenses`); `Type.kt` (`SudokuTypography`, `SudokuType`), `Dimens.kt` (`Space`, `Radius`, `SudokuShapes`); `TypeAndShapeTest`
- [ ] 3.3 iOS: one colour set per token (Any/Dark) in the asset catalog; XCTest for the contrast pairs; Inter + Fraunces in the bundle (`UIAppFonts`, `OFL.txt`); type ramp and spacing / radius constants

## 4. Android screens (Compose)
- [x] 4.1 `navigation-compose` with `Home`, `Game`, `Privacy` routes; always start on Home. ViewModel tests first: Home shows Resume only for `Playing`, filled count = 81 − Σ remaining. `SudokuApp` (NavHost, shared level sheet), `HomeScreen`, `HomeOffer`, button components, `AppMark`; the 1.6 auto-start is gone. The Privacy route and the Settings gear land with 4.6. Device test `backToHomeThenResume`; all device tests start from Home
- [x] 4.2 Game header (back, level title `difficulty`, mistakes pill with dots, polite live region) and board cell states (selection outline, peer tint, same-digit pill, wrong underline + hatch, focus ring, labels). D-pad / arrow keys move the selection. `BoardModel.kt` (`cellLook`, `moveSelection`, JVM-tested), new `Board.kt` (also 1–9 and Backspace/Delete from a keyboard), `GameHeader` + `MistakesPill`; the red flash is gone (wrong digits stay). Device test `wrongDigitStaysAndArrowKeysMoveTheSelection`; checked on the Pixel_10 emulator
- [x] 4.3 Number pad 5×2 with "n left", completed state and Erase (`erase` tag); Restart + New Game row; wrong-entry shake (Reduce Motion aware), haptics unchanged. Completed keys stay focusable and ignore taps (UI-side, so a full digit never reaches the core as a mistake); "<d> entered. Incorrect." announcement; `Motion.kt` reads the animator duration scale. Device test `padCountsEraseAndPlayActions`; checked on the emulator
- [ ] 4.4 End-of-game cards (Solved / Out of mistakes) replacing the popups; solved announcement and focus; level sheet with descriptions, replace warning, no preselection, focus return
- [ ] 4.5 Landscape layout with the new components; 200% font scale; RTL. Update `GameFlowTest` and add UI tests: resume from Home, New Game during play with warning, erase a wrong digit, lose → card Restart, win → card New Game → Hard. Pass on the Pixel_10 emulator
- [ ] 4.6 Settings sheet (theme radio group, Privacy Policy row), theme in DataStore applied at once; Privacy Policy screen. UI test: pick Dark → relaunch → still dark
- [ ] 4.7 `core-splashscreen` (kept until the first snapshot, exit animation) and adaptive icon with monochrome layer

## 5. iOS screens (SwiftUI, verified in `.github/workflows/ios.yml`)
- [ ] 5.1 `NavigationStack` with a `Route` enum (Home, Game, Privacy); always start on Home. `GameModel` XCTests first for Home state and filled count
- [ ] 5.2 Game header, board cell states, number pad with Erase, Restart + New Game row, shake with `accessibilityReduceMotion`, Large Content Viewer on cells and keys
- [ ] 5.3 End-of-game cards, solved announcement and focus; level sheet (`.presentationDetents`) with descriptions, warning, no preselection
- [ ] 5.4 Landscape, iPhone SE, Dynamic Type to AX5 / 200%, RTL. Update `SudokuUITests` with the same flows as 4.5; green in iOS CI
- [ ] 5.5 Settings sheet, theme in `@AppStorage("theme")` (`preferredColorScheme`), Privacy Policy screen; XCUITest pick Dark → relaunch → still dark
- [ ] 5.6 `UILaunchScreen` colour + mark with the same exit in the first view; app icon (1024 master, dark and tinted variants)

## 6. Verification and release
- [ ] 6.1 `cargo fmt --check`, `clippy -D warnings`, `cargo test`, `cargo test --release -- --ignored`; `./gradlew testDebugUnitTest` and `connectedDebugAndroidTest` on the emulator; iOS CI green on `develop`
- [ ] 6.2 Manual pass against the design canvas on the Pixel 10 (light, dark, 200%, TalkBack, landscape) and iOS simulator screenshots from CI (light, dark, SE); replace `docs/screenshots/`
- [ ] 6.3 Fill in the Privacy Policy date and contact address before release; archive after ship (after `add-mvp-sudoku-game` and `add-difficulty-levels`)
