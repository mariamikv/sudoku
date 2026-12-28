Prerequisite: `redesign-paper-and-ink` is archived before this change is archived (the `app-shell`
delta modifies its spec).

## 1. Record the change
- [x] 1.1 Proposal, design, spec delta and tasks from the closed-test report; `openspec validate add-store-and-feedback-links --strict` passes (2026-12-28; only the expected "target spec does not exist" note until the earlier changes are archived)

## 2. Android: About rows
- [x] 2.1 Rate the app, Share the app and Send feedback rows in Settings → About. Device tests first: the intent of each row, the browser fallback without the Play Store, and no crash when nothing can open the link or the email. Unit and device tests pass; no new permission in the merged manifest. `ui/AboutLinks.kt` (`openPlayListing`, `shareApp`, `sendFeedback`), one `AboutRow` for all four rows, icons `ic_star`, `ic_share`, `ic_mail`. `AboutLinksTest` (7 tests, red first) intercepts the launches and makes them fail to cover a missing Play Store, browser and email app. 30 unit tests and all 16 device tests pass on the Pixel_10 emulator (run with `am instrument` on one emulator, as another was in use); merged manifest still asks only for `VIBRATE`. Checked by screenshot: light at 100 %, dark at 200 % text. Real hand-offs: see 4.2

## 3. Store listing
- [x] 3.1 Fuller Google Play description in `store/google-play/listing.md`, within Play's limits, with only claims the app keeps. Full description 2,410 characters (was about 1,340), short description 78. New: how to play, new puzzles offline, accessibility, contact. Corrected: the old text promised "large text up to 200%", but the board and number pad keep their size. Editing rules added to `listing.md`. Still to paste into Play Console by hand, together with the release that has the Send feedback row

## 4. Release 0.2.0 (user request, 2026-12-28)
- [x] 4.1 Privacy Policy page says what we receive when a player emails feedback, with a new effective date (repo `mariamikv/sudoku-privacy-policy`). Section "If you email us", effective 2026.12.28, commit `2a597d1` there; checked on the live page
- [x] 4.2 Android `versionCode` 2, `versionName` 0.2.0; `bundleRelease` signed with the same upload key as version code 1. Signature verified, same certificate as version code 1, only the `VIBRATE` permission. Release APK from the same code tried on the Pixel_10 emulator: Rate opens the Play Store, Share the share sheet, Send feedback Gmail (no account signed in there, so the draft itself was not seen); an Easy game starts and is offered as Resume after a restart. **Remaining:** upload to Play Console (by hand)

## 5. Later
- [ ] 5.1 iOS: the same three rows once the app has an App Store ID (Rate and Share need the listing URL)
