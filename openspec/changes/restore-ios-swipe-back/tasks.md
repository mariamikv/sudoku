Prerequisite: `redesign-paper-and-ink` is archived before this change is archived (this change adds to
its `app-shell` spec).

## 1. Record the change
- [x] 1.1 Proposal, design, spec delta and tasks; `openspec validate restore-ios-swipe-back --strict` passes; the owner approved the design (2026-12-31)

## 2. iOS
- [~] 2.1 Tests first, red in iOS CI: `SwipeBackTests` (when a swipe may start, delegate given back) and three `FlowTests` (swipe back and Resume, let go early, right-to-left). Written, with an empty `SwipeBackController` so they compile; not run yet
- [ ] 2.2 `SwipeBack.swift`, used by `GameView`; the tests from 2.1 pass
- [ ] 2.3 VoiceOver escape on the game screen calls `onBack`

## 3. Check
- [ ] 3.1 iOS CI green on the change branch
- [ ] 3.2 Owner checks on an iPhone: how the swipe feels, and the VoiceOver escape gesture
