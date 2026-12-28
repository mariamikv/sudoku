# Design: store and feedback links

## Context
Settings → About has one row (Privacy Policy), which hands a URL to the browser and does nothing
when no app can open it. The app has no internet permission and must not gain one.

## Approaches
1. **Hand off with intents (chosen).** Each row starts another app: Google Play, the share sheet,
   the email app. No dependency, no permission, the same pattern as the Privacy Policy row.
2. **Google Play In-App Review library.** Shows a rating dialog inside the app, but Google decides
   whether it appears, so it must not sit behind a button. It suits a timed prompt, which the owner
   left out. It would also be the app's first Google library.
3. **Feedback form in the app.** Needs a server and an internet permission. Conflicts with "fully
   offline".

## Decisions
### Rate
`ACTION_VIEW` on `https://play.google.com/store/apps/details?id=io.github.mariamikv.sudoku`, first
limited to the Play Store app (`com.android.vending`), then without a package so a browser can
open it. If neither exists nothing happens, as with the Privacy Policy.

### Share
`ACTION_SEND`, `text/plain`, in a chooser. The text is one sentence plus the listing URL.

### Send feedback
`ACTION_SENDTO` with a `mailto:` URI, so only email apps answer. The address is the public contact
address from the Privacy Policy and the store listing. The subject carries the app version, which
helps with bug reports; nothing else about the device is added, and the player sees the whole
email before sending it. Without an email app a toast shows the address, because a row that
silently does nothing would lose the feedback.

### Layout
Four rows of the same style, 8dp apart: Rate the app, Share the app, Send feedback, Privacy
Policy. The sheet already scrolls when the content is taller than the screen. New test tags:
`rate`, `share`, `feedback`.

## Risks
- *The listing is not public yet.* The link shows "not found" to anyone outside the closed test
  until the app is released. No code change is needed at release.
