# Change: Rate, share and feedback rows in Settings, and a fuller Google Play description

## Why
A closed-test report (Testers Community, December 2026) found no crashes or bugs. It asked for
three things: a longer store description with the words players search for, a way to rate the
app, and a way to share it. It also suggested a direct feedback channel. Today the About section
in Settings has only the Privacy Policy row, and the full description uses about 1,340 of the
4,000 characters Google Play allows.

## What Changes
- **app-shell (Android):** the About section gets three rows above Privacy Policy:
  **Rate the app** (opens the Google Play listing), **Share the app** (system share sheet with a
  short text and the listing link) and **Send feedback** (opens the player's email app with the
  address and subject filled in).
- **Store listing:** `store/google-play/listing.md` gets a fuller description that covers how to
  play, the levels, the comfort and accessibility features and the privacy promise in plain
  words, using common search terms where they fit.

### Report items not taken
- *"Human-checked puzzles" as a selling point:* not true. A human-**style** solver in the core
  grades every puzzle. The listing says exactly that.
- *Rating prompt after a solved puzzle, and sharing a result:* offered to the owner and left out
  (2026-12-28). The app stays free of prompts, and the Solved sheet keeps its two buttons.
- *Quick links to social networks:* the system share sheet already lists the player's own apps.
- *Performance monitoring:* Play Console's Android vitals covers it without analytics in the app.
- *Community forum:* needs someone to run and moderate it. Nothing to build in the app.
- *Regular new puzzles:* puzzles are generated on the device and never run out. The listing now
  says so.

### Out of scope
iOS: there is no App Store listing yet, so Rate and Share have nothing to open. The iOS rows are
task 5.1, to do once the App Store ID exists.

## Impact
- Affected specs: `app-shell` (one modified requirement, three added).
- Affected code: Android `ui/SettingsSheet.kt`, `ui/SudokuApp.kt`, new `ui/AboutLinks.kt`, three
  icons, strings, `SettingsFlowTest`. No core, FFI or iOS changes.
- No new dependencies and no new permissions. The store, share sheet and email app do the
  network work, as the browser does for the Privacy Policy.
- Sequencing: modifies the `app-shell` spec added by `redesign-paper-and-ink`, so archive that
  change first.
- Until the app is public on Google Play, the listing link opens only for accounts in the test.
