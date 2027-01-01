## MODIFIED Requirements

### Requirement: Settings Sheet
The Settings button on Home SHALL open a modal bottom sheet titled "Settings" with a close button, a
**Theme** control (System, Light, Dark; a single-choice radio group with a check mark on the chosen
option), in builds with a counter address (see play-counts) a **Privacy** section with a **Share
anonymous play counts** switch and a line saying what is sent, and an **About** section with a
**Privacy Policy** row. On Android the About section SHALL also have **Rate the app**, **Share the
app** and **Send feedback** rows, above Privacy Policy. Choosing a theme SHALL apply it at once,
without restarting. The sheet SHALL close with its close button, the scrim, a swipe down, Back or
Escape.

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

#### Scenario: Play counts switch
- **WHEN** the player opens Settings for the first time
- **THEN** the switch is off, and a screen reader reads its label, the line under it and "off" as one control

#### Scenario: Turn sharing on
- **WHEN** the player taps anywhere on the switch's card
- **THEN** the switch shows on, and still does after the app is closed and reopened

### Requirement: Privacy Policy Link
The Privacy Policy row SHALL open the hosted policy at
`https://mariamikv.github.io/sudoku-privacy-policy/` in the browser (the URL in the store
listings too), and SHALL NOT crash when no browser is available. The policy SHALL describe the
optional play counts before a version that can send them is released.

#### Scenario: Read the policy
- **WHEN** the player taps Privacy Policy in Settings
- **THEN** the browser opens the policy URL, which says that the app keeps the game save and the
  theme choice on the device, that it sends nothing unless the player turns on play counts, what
  those contain and what is kept, with its effective date and contact address

#### Scenario: No browser
- **WHEN** the player taps Privacy Policy and no app can open web links
- **THEN** the Settings sheet stays open and the app keeps running
