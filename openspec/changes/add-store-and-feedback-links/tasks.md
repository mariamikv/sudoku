Prerequisite: `redesign-paper-and-ink` is archived before this change is archived (the `app-shell`
delta modifies its spec).

## 1. Record the change
- [x] 1.1 Proposal, design, spec delta and tasks from the closed-test report; `openspec validate add-store-and-feedback-links --strict` passes (2026-12-28; only the expected "target spec does not exist" note until the earlier changes are archived)

## 2. Android: About rows
- [x] 2.1 Rate the app, Share the app and Send feedback rows in Settings → About. Device tests first: the intent of each row, the browser fallback without the Play Store, and no crash when nothing can open the link or the email. Unit and device tests pass; no new permission in the merged manifest. `ui/AboutLinks.kt` (`openPlayListing`, `shareApp`, `sendFeedback`), one `AboutRow` for all four rows, icons `ic_star`, `ic_share`, `ic_mail`. `AboutLinksTest` (7 tests, red first) intercepts the launches and makes them fail to cover a missing Play Store, browser and email app. 30 unit tests and all 16 device tests pass on the Pixel_10 emulator (run with `am instrument` on one emulator, as another was in use); merged manifest still asks only for `VIBRATE`. Checked by screenshot: light at 100 %, dark at 200 % text. Real hand-offs to Google Play and an email app are not checked on a phone yet

## 3. Store listing
- [ ] 3.1 Fuller Google Play description in `store/google-play/listing.md`, within Play's limits, with only claims the app keeps

## 4. Later
- [ ] 4.1 iOS: the same three rows once the app has an App Store ID (Rate and Share need the listing URL)
