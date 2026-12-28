## MODIFIED Requirements

### Requirement: Settings Sheet
The Settings button on Home SHALL open a modal bottom sheet titled "Settings" with a close
button, a **Theme** control (System, Light, Dark; a single-choice radio group with a check mark
on the chosen option) and an **About** section with a **Privacy Policy** row. On Android the
About section SHALL also have **Rate the app**, **Share the app** and **Send feedback** rows,
above Privacy Policy. Choosing a theme SHALL apply it at once, without restarting. The sheet
SHALL close with its close button, the scrim, a swipe down, Back or Escape.

#### Scenario: Pick dark
- **WHEN** the player opens Settings and picks Dark
- **THEN** the whole app switches to the dark palette at once, and Dark is marked as chosen

#### Scenario: Open Privacy Policy
- **WHEN** the player taps Privacy Policy in Settings
- **THEN** the hosted Privacy Policy opens in the browser, and returning to the app shows the
  Settings sheet as it was

#### Scenario: About rows on Android
- **WHEN** the player opens Settings on Android
- **THEN** About lists Rate the app, Share the app, Send feedback and Privacy Policy, in that order

## ADDED Requirements

### Requirement: Rate the App
On Android the Rate the app row SHALL open the app's Google Play listing in the Play Store app, or
in the browser when the Play Store app is missing. The app SHALL NOT ask for a rating on its own.

#### Scenario: Play Store installed
- **WHEN** the player taps Rate the app
- **THEN** the Play Store opens the Sudoku listing, and the Settings sheet is still open on return

#### Scenario: No Play Store
- **WHEN** the player taps Rate the app and the Play Store app is missing
- **THEN** the listing opens in the browser

#### Scenario: Nothing can open the listing
- **WHEN** the player taps Rate the app and no app can open web links
- **THEN** the Settings sheet stays open and the app keeps running

### Requirement: Share the App
On Android the Share the app row SHALL open the system share sheet with a short text that ends
with the Google Play listing link.

#### Scenario: Share
- **WHEN** the player taps Share the app
- **THEN** the system share sheet offers the player's apps, with a text that contains the link

### Requirement: Send Feedback
On Android the Send feedback row SHALL open the player's email app with a new email to the
contact address in the Privacy Policy, and a subject that names the app and its version. The app
SHALL NOT send anything itself or add any other device or player data.

#### Scenario: Email app installed
- **WHEN** the player taps Send feedback
- **THEN** the email app opens a draft with the address and subject filled in and an empty body

#### Scenario: No email app
- **WHEN** the player taps Send feedback and no email app is installed
- **THEN** a short message shows the contact address and the Settings sheet stays open
