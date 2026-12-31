# Change: Home and Game slide instead of fading into each other (Android)

## Why
The owner finds the change between screens odd-looking and a little laggy. On Android it was never
designed: the app sets no animation, so the navigation library uses its own. That is a 700 ms
cross-fade with both screens see-through, longer than the 600 ms our own Motion requirement allows.
Seen on the Pixel_10 emulator (2026-12-31):
- the logo, wordmark and Resume button show through the board;
- with the app in Dark on a phone in Light, the light window behind both screens shows as a pale flash;
- the back swipe shrinks the game screen to 70% while Home fades in.

## What Changes
- **app-shell (Android):** the game screen slides in over Home from the end side in 300 ms, and
  slides back out on every way back to Home. Both screens stay solid. The back swipe moves the
  game screen with the finger.
- **visual-design:** the motion list gets the screen slide. With reduced motion screens switch at once.

### Out of scope
- iOS: it already uses the system's push. It has no swipe-back, because the game screen hides the
  navigation bar (`redesign-paper-and-ink` task 5.2); that is a separate piece of work.
- The Settings, level and end-of-game sheets, and the game itself.

## Impact
- Affected specs: `app-shell` (two requirements added), `visual-design` (Motion modified).
- Affected code: Android `ui/SudokuApp.kt`, new `ui/ScreenSlide.kt`, the manifest (back gesture
  opt-in), new `ScreenSlideTest`. No core, FFI or iOS changes, no new dependencies.
- Sequencing: builds on the specs added by `redesign-paper-and-ink`, so archive that change first.
