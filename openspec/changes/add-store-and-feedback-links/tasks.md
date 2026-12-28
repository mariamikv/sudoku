Prerequisite: `redesign-paper-and-ink` is archived before this change is archived (the `app-shell`
delta modifies its spec).

## 1. Record the change
- [x] 1.1 Proposal, design, spec delta and tasks from the closed-test report; `openspec validate add-store-and-feedback-links --strict` passes (2026-12-28; only the expected "target spec does not exist" note until the earlier changes are archived)

## 2. Android: About rows
- [ ] 2.1 Rate the app, Share the app and Send feedback rows in Settings → About. Device tests first: the intent of each row, the browser fallback without the Play Store, and no crash when nothing can open the link or the email. Unit and device tests pass; no new permission in the merged manifest

## 3. Store listing
- [ ] 3.1 Fuller Google Play description in `store/google-play/listing.md`, within Play's limits, with only claims the app keeps

## 4. Later
- [ ] 4.1 iOS: the same three rows once the app has an App Store ID (Rate and Share need the listing URL)
