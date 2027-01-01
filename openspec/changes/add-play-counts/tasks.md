Prerequisite: `redesign-paper-and-ink` and `add-store-and-feedback-links` are archived before this
change is archived (the `app-shell` delta modifies their spec).

Tests come first in every task. Nothing here reaches players until section 6.

## 1. Record the change
- [x] 1.1 Proposal, design, spec deltas and tasks; `openspec validate add-play-counts --strict` passes (2027-01-01; only the expected "target spec does not exist" note). The owner approved the design and the own counter (2027-01-01)
- [ ] 1.2 **Owner:** look up the target age group in Play Console. If it includes children, go back to the design before section 6 (the owner started the build before this was checked)

## 2. Core
- [x] 2.1 `play_counts.rs`: the switch, the waiting events and `play_counts.json` (only while on, at most 100, unreadable file → off), and whether the current game is uncounted, a first try or a retry. Share the atomic write with `store.rs`
- [x] 2.2 `Game` counts `started`, `solved`, `lost`, `restarted` and `abandoned`, after saving the game. Tests for every scenario under "Counted Events" and "First Tries and Retries", and that a failed write leaves the game unharmed
- [x] 2.3 The next message (up to 25 events, exact JSON) and removal by running number, with the late-answer test
- [x] 2.4 `sudoku-ffi`: the four methods, with tests; Kotlin and Swift bindings build; test fakes on both platforms updated

## 3. Counter (`server/`)
- [x] 3.1 Worker and D1 table: checks each message, adds to the totals, answers 204 or 400. Logs off in `wrangler.jsonc`. Tests run locally without a Cloudflare account
- [x] 3.2 The report (`npm run report`) with a test on sample totals, including a level with no ended games; `server/README.md` with the deploy and report commands; a CI job for `server/`
- [ ] 3.3 **Owner:** create the Cloudflare account and sign in. Then deploy, and check with one debug message that a total appears and that no logs are kept

## 4. Android
- [x] 4.1 Counter address from `SUDOKU_PLAY_COUNTS_URL` or `android/play-counts.properties` (git-ignored, with an example file); `INTERNET` permission. `INTERNET` is the only permission added to the merged manifest
- [x] 4.2 Sender: when it sends, each kind of answer, cancel on off, own `User-Agent`, never on the engine's worker. Unit tests with a fake connection
- [~] 4.3 Settings: Privacy section and switch. Without an address: hidden, and sharing turned off at launch. ViewModel and device tests; checked at 200 % text, in dark, right to left and with TalkBack **Remaining:** a listen with TalkBack on a phone (the device test checks label, text, role and state as one control)

## 5. iOS
- [~] 5.1 Counter address from a git-ignored `.xcconfig`; privacy manifest **Remaining:** the first build and test run in iOS CI; written and reviewed on Windows, never compiled
- [~] 5.2 Sender, as 4.2, with unit tests **Remaining:** the first build and test run in iOS CI; written and reviewed on Windows, never compiled
- [~] 5.3 Settings: Privacy section and switch, as 4.3, with a UI test that puts in a fake connection through a launch argument; iOS CI green **Remaining:** the first build and test run in iOS CI; written and reviewed on Windows, never compiled

## 6. Promises, then release 0.3.0
- [x] 6.1 README, `SECURITY.md`, `openspec/project.md`, `store/google-play/listing.md` and the code comments about having no internet permission
- [ ] 6.2 Privacy Policy page (repo `mariamikv/sudoku-privacy-policy`): new section and corrected sections, new effective date. **Owner approves the text; live before 6.4**
- [ ] 6.3 Android `versionCode` 3, `versionName` 0.3.0, signed release build with the counter address. On a real phone: sharing off makes no connection; one game shows up in the report; a game in flight mode arrives later
- [ ] 6.4 **Owner, in Play Console:** Data safety form (App activity → Other actions, collected, optional, analytics, encrypted in transit), new description, then upload
