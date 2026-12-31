Prerequisite: `redesign-paper-and-ink` is archived before this change is archived (this change
modifies its `visual-design` spec and adds to its `app-shell` spec).

## 1. Record the change
- [x] 1.1 Proposal, design, spec deltas and tasks; `openspec validate slide-between-screens --strict` passes (2026-12-31; only the expected "target spec does not exist" note until the earlier changes are archived)

## 2. Android
- [x] 2.1 Slide between Home and Game: 300 ms, both screens solid, reverse on the way back, mirrored in right-to-left. Device tests first. `ui/ScreenSlide.kt`, wired into `NavHost` in `ui/SudokuApp.kt`; `ScreenSlideTest` (10 tests, red first) stops the clock partway and puts a magenta window behind the screens to catch anything see-through
- [x] 2.2 Back swipe moves the game screen with the finger, from either edge; letting go early puts it back. Device tests first. After review: `enableOnBackInvokedCallback` in the manifest, so it also works on Android 14 and 15, and a test for a finished swipe
- [x] 2.3 Reduced motion: screens switch at once, also during the back swipe. Device test first

## 3. Check
- [x] 3.1 Unit and device tests pass; mid-slide screenshots in light, and in Dark on a light phone, show no overlap and no flash. 30 unit tests and all 27 device tests pass on the Pixel_10 emulator (Android 17). Release build checked by screenshot: back in light, Resume in Dark on a light phone, and a real back swipe held and taken back. Both screens share one background colour, so the edge between them has no line or shadow
- [ ] 3.2 Owner checks how it feels on a real phone (release build)
- [ ] 3.3 Back swipe tried on Android 14 or 15, on the game screen, the sheets and Home
