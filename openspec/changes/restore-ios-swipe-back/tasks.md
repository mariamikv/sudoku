Prerequisite: `redesign-paper-and-ink` is archived before this change is archived (this change adds to
its `app-shell` spec).

## 1. Record the change
- [x] 1.1 Proposal, design, spec delta and tasks; `openspec validate restore-ios-swipe-back --strict` passes; the owner approved the design (2026-12-31)

## 2. iOS
- [x] 2.1 Tests first, red in iOS CI: `SwipeBackTests` (when a swipe may start, delegate given back) and three `FlowTests` (swipe back and Resume, let go early, right-to-left). Red in run 52968289405 with an empty `SwipeBackController`: 3 UI and 3 unit tests failed, the other 47 tests passed. "May start with a screen to go back to" passed there because the system's own delegate says yes too, so every unit test now checks first that the helper took over. Without the system swipe the short drag selected the cell under the finger
- [x] 2.2 `SwipeBack.swift`, used by `GameView`; the tests from 2.1 pass. All 54 tests of the main step passed in run 52972929332. After review the tests also cover a drag on the board and the delegate after a swipe let go early
- [~] 2.3 VoiceOver escape on the game screen calls `onBack`. Written; only the check by hand in 3.2 can show that it works

## 3. Check
- [x] 3.1 iOS CI green on the change branch. Run 52978155763 on `9b543d3` (iOS 26): 34 unit and 20 UI tests, and the 3 layout tests on the small simulator, in 30 minutes. The run before failed once in the landscape test, which asked about a cell in the middle of the rotation; it now waits for the landscape layout first
- [ ] 3.2 Owner checks on an iPhone: how the swipe feels, and the VoiceOver escape gesture (two-finger Z) with the focus on a board cell, on the header and on a number key; each goes Home. If one does not, make the game screen an accessibility container (`.accessibilityElement(children: .contain)`) before the action
