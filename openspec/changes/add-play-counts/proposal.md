# Change: optional play counts, to see how the three levels play

## Why
The core grades every puzzle, but nothing shows whether Easy, Medium and Hard feel right to players.
Play Console shows installs, returning players and crashes. It can't show which levels people start,
or whether they solve them, lose or give up. The owner wants those counts per level (2027-01-01).

The app promises no analytics and no internet access, and privacy is one of its selling points. So
sharing is the player's choice, off until they turn it on, and only totals are kept.

## What Changes
- **play-counts (new):** with sharing on, the core counts five events: a game started, solved, lost,
  restarted or abandoned, each with its level, mistakes and whether it was a first try. They wait on
  the phone and are sent when there is a connection. With sharing off, nothing is counted, stored or sent.
- **app-shell:** Settings gets a **Privacy** section with a "Share anonymous play counts" switch, on
  Android and iOS.
- **Counter (new, `server/`):** a small Cloudflare Worker adds each event to a daily total and keeps
  nothing else. One command prints a table per level.
- **Promises:** the Privacy Policy, store listing, README, `SECURITY.md` and `openspec/project.md`
  change before the version that can send anything goes out.

### Out of scope
- A prompt asking players to turn it on. The app stays free of prompts (owner, 2026-12-28).
- Solving time, individual moves, and how full the board was.
- Crash reports: Play Console has them.
- A statistics screen for players.

## Impact
- Affected specs: `play-counts` (new), `app-shell` (two requirements modified).
- Affected code: `sudoku-core` (new `play_counts.rs`, `game.rs`, `store.rs`), `sudoku-ffi`, both
  Settings sheets, a sender on each platform, the Android manifest, an iOS privacy manifest, and new
  `server/`.
- **New permission:** Android `INTERNET`. Android grants it without asking the player.
- **No new library in the apps.** `server/` needs Node and Wrangler, only for whoever deploys it.
- **Google Play's Data safety form** changes from "no data collected" to App activity → Other actions,
  optional, for analytics.
- **Needed from the owner:** a free Cloudflare account, one deploy, and the Play Console changes.
- Sequencing: modifies `app-shell` as left by `add-store-and-feedback-links`, so archive that change
  (and the ones before it) first.
