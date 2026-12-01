## ADDED Requirements

### Requirement: Home Screen
The app SHALL open on a Home screen with a Settings button (gear, top end), the app mark and the
"Sudoku" wordmark, and the game buttons at the bottom.

#### Scenario: Home layout
- **WHEN** Home is shown
- **THEN** the gear button reads "Settings", the mark and wordmark are centred, and the game buttons sit at the bottom

### Requirement: Home Actions
When the core status is `Playing`, Home SHALL show **Resume** as the primary button, with the
level and progress under it (filled = 81 − the sum of `remaining`), and **New Game** as an
secondary button. In every other status Home SHALL show only **New Game**, as the primary
button. Home SHALL decide this from the snapshot status alone.

#### Scenario: Saved game in progress
- **WHEN** Home opens and the status is `Playing` at Medium with 38 cells filled
- **THEN** Home shows Resume with "Medium · 38 of 81 filled" and a secondary New Game, and Resume reads "Resume Medium game, 38 of 81 cells filled"

#### Scenario: No game yet
- **WHEN** Home opens and the status is `NoGame`
- **THEN** Home shows only a primary New Game button

#### Scenario: Finished game
- **WHEN** Home opens and the saved game is `Won` or `Lost`
- **THEN** Home shows only a primary New Game button

#### Scenario: Resume
- **WHEN** the player taps Resume
- **THEN** the game screen opens with the saved board, mistakes and level

### Requirement: Navigation
The app SHALL have two screens, Home and Game, and two modal sheets, the level sheet and
Settings. Every launch SHALL start on Home after the splash screen. Back from Game SHALL return
to Home with the game saved. Closing a sheet SHALL return focus to the control that opened
it. A process kill and relaunch SHALL open Home, never a sheet or the game screen.

#### Scenario: Start
- **WHEN** the app is launched cold
- **THEN** the splash screen shows, then Home

#### Scenario: System back on Game
- **WHEN** the player presses system Back (or swipes back on iOS) on the game screen
- **THEN** Home is shown and Resume continues the same game

#### Scenario: New game from Home
- **WHEN** the player taps New Game on Home and picks Easy in the level sheet
- **THEN** the game screen opens with a new Easy game

### Requirement: Settings Sheet
The Settings button on Home SHALL open a modal bottom sheet titled "Settings" with a close
button, a **Theme** control (System, Light, Dark; a single-choice radio group with a check mark
on the chosen option) and an **About** section with a **Privacy Policy** row. Choosing a theme
SHALL apply it at once, without restarting. The sheet SHALL close with its close button, the
scrim, a swipe down, Back or Escape.

#### Scenario: Pick dark
- **WHEN** the player opens Settings and picks Dark
- **THEN** the whole app switches to the dark palette at once, and Dark is marked as chosen

#### Scenario: Open Privacy Policy
- **WHEN** the player taps Privacy Policy in Settings
- **THEN** the hosted Privacy Policy opens in the browser, and returning to the app shows the
  Settings sheet as it was

### Requirement: Theme Preference
The theme choice SHALL default to System, which follows the device's light or dark setting. The
choice SHALL be stored on the device by the platform (Android DataStore, iOS `AppStorage`), not
in the game save, and SHALL survive relaunches. It SHALL NOT change any game rule.

#### Scenario: Remembered theme
- **WHEN** the player picks Light, closes the app and reopens it while the device is in dark mode
- **THEN** the app opens in the light palette

#### Scenario: Default
- **WHEN** the app is installed fresh
- **THEN** the theme is System and follows the device setting

### Requirement: Privacy Policy Link
The Privacy Policy row SHALL open the hosted policy at
`https://mariamikv.github.io/sudoku-privacy-policy/` in the browser (the URL in the store
listings too), without an internet permission, and SHALL NOT crash when no browser is available.

#### Scenario: Read the policy
- **WHEN** the player taps Privacy Policy in Settings
- **THEN** the browser opens the policy URL, which says the app collects no personal data, makes
  no network requests and keeps only the game save and the theme choice on the device, with its
  effective date and contact address

#### Scenario: No browser
- **WHEN** the player taps Privacy Policy and no app can open web links
- **THEN** the Settings sheet stays open and the app keeps running

### Requirement: Splash Screen and App Icon
Both apps SHALL show a splash screen with the app mark on the `background` colour, kept on screen
until the first snapshot has been read, then leave with a short exit animation (a crossfade with
Reduce Motion). Both apps SHALL use the new app icon from the design: on Android an adaptive icon
with a monochrome layer for themed icons; on iOS the 1024 pt master with dark and tinted
variants.

#### Scenario: Cold start
- **WHEN** the app starts and loading the save takes 300 ms
- **THEN** the splash screen stays until the save is read, then Home appears

#### Scenario: Themed icon
- **WHEN** an Android 13+ launcher uses themed icons
- **THEN** the app icon shows its monochrome layer
