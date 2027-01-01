# Design: optional play counts

## Context
The question to answer: **are the three levels pitched right?** For each level, how many games are
started, and how many are solved, lost or abandoned.

Today the app has no internet permission and keeps one file, `game.json`, with the current game only.
`Game` in `sudoku-core` sees every event this needs: New Game, Restart, and the move that solves or
loses a game.

**Goals:** counts per level the owner can read as one table; the player decides; the privacy text stays
short and true.

**Non-goals:** following a player over time, counting players, live charts.

**This has failed if** something leaves the phone while sharing is off, if a network problem is ever
noticeable in the game, or if the privacy text says less than what is sent.

## Approaches
### Where the counts go
1. **Our own counter that keeps only totals (recommended, for the owner to confirm).** A Cloudflare
   Worker with a small database. It adds each event to a daily total, so there are no rows per player
   or per game to leak or explain. The free plan allows 100,000 requests and 100,000 written rows a
   day. Cost: about 100 lines of server code to keep, one deploy, and a table instead of charts.
2. **Aptabase (EU).** A hosted service with a dashboard, free to 20,000 events a month, nothing to
   run. But it stores one row per event for up to 5 years, with a country and region worked out from the
   IP address and a code that links one day's events from the same connection. Google requires a location
   inferred from an IP address to be declared, so the listing would show Location.
3. **TelemetryDeck.** Every event must carry an identifier that stays the same for a player. That
   breaks "no device ID".
4. **Firebase Analytics.** The best known, but it adds Google libraries and an ID per install.

If the owner prefers 2, the core and the switch stay the same, `server/` goes away, and the message,
the "Only Totals Are Kept" and "Level Report" requirements and the privacy text are rewritten. The
owner would also accept Location on the listing. Two facts to know then: Aptabase rejects events more
than a day old while still answering "200 OK", so events must carry the time they are sent; and no
page read confirmed that its dashboard can split by level, so the level belongs in the event name.

### Where events are decided
1. **In the Rust core (chosen).** One set of rules and tests for both apps. The platforms only carry
   a finished message.
2. **In each app, by comparing snapshots.** No core change, but the rules would exist twice, and
   "abandoned" would be guessed from the screen.

## Decisions
### What is counted
| Event | When | `mistakes` |
|---|---|---|
| `started` | New Game gives a new puzzle | 0 |
| `solved` | a move solves the puzzle | at the end, 0–2 |
| `lost` | the third mistake | 3 |
| `restarted` | Restart, in play or after losing | before the restart (3 = after losing) |
| `abandoned` | New Game replaces a game still in play | before it was replaced |

- The level is always that of the game the event is about: replacing a Hard game with an Easy one
  counts `abandoned` for Hard, then `started` for Easy.
- **First tries and retries are kept apart.** Restart gives the same puzzle again, so losing,
  restarting and then solving is one puzzle and two tries, and the second is easier. Every event
  says whether the try it is about came after a Restart (`retry`). The level question is answered
  from first tries.
- Counting begins with the first New Game after sharing is turned on. The game already on the board is
  left out, restarts included, because the core can't tell how it began.
- A game that is simply left unfinished is not counted until New Game replaces it.

### On the phone
- `play_counts.rs` in the core holds the switch, the waiting events and whether the current game is
  uncounted, a first try or a retry, in `play_counts.json` next to `game.json`. **The file exists
  only while sharing is on.** Turning sharing off deletes it, so the choice and the waiting events
  go together.
- At most 100 events wait; the oldest go first. An unreadable file is deleted and sharing is off.
- The game is saved before the event is stored. If storing fails, the game carries on and the
  event may be lost: it is kept in memory and stored with the next one.
- `game.json` does not change.
- The file is included in the phone's own backup, like the save. A restored phone keeps the choice
  and could send a few waiting events twice. Accepted.

### Binding
Four methods on `GameController`, so an event is stored under the same lock as the move that caused it:

| Method | Does |
|---|---|
| `sharing_play_counts()` | whether sharing is on |
| `set_sharing_play_counts(on)` | switches it and returns the state now in effect |
| `next_play_counts(version, platform, debug)` | the next message, up to 25 events, or nothing |
| `play_counts_delivered(last_id)` | removes the events up to that number |

Every waiting event has a running number that stays on the phone. Removing by number means an answer
that arrives late can't remove events added since. The numbers keep rising across an off and on within
one run of the app, for the same reason.

### Message
```
POST <counter address>/v1/counts
{"app":"0.3.0","platform":"android","debug":false,
 "counts":[{"level":"hard","event":"solved","mistakes":1,"retry":false}]}
```
It has no date, no identifier and no running number; the counter uses its own date. The `User-Agent` is
set to `Sudoku/<version>`, because the default one names the phone model on Android. iOS also adds the
player's languages, so `Accept-Language` is set to `*` there. No cookies, no cache, no redirects.

### Sending
- When: after launch, when the app comes back to the front, after New Game, and when a game ends.
  Not only at launch, or a player who loses once on Hard and never returns would be missed, and that
  is a player worth hearing about.
- One message at a time, off the main thread and off the engine's worker, so a slow network can't
  hold up a move. 10-second timeout.
- A 2xx answer removes the events. So does a 4xx other than 429, because sending the same message again
  can't work. Anything else keeps them until the next of those moments. No retry timer and no
  background job.
- Turning sharing off cancels a message on its way. One that has already arrived can't be taken back.
- If an answer is lost, the same events are sent again and counted twice. Accepted.
- Android uses `HttpURLConnection`, iOS an ephemeral `URLSession`.

### Counter address
Set at build time and kept out of git, like the signing key: `SUDOKU_PLAY_COUNTS_URL` or
`android/play-counts.properties`, and a git-ignored `.xcconfig` on iOS, which holds only the host name because `//` starts a comment
there. **A build without it has no
switch, counts nothing and sends nothing**, so copies built from this public repository never add to
our numbers. Such a build turns sharing off at launch, in case an earlier build or a restored backup
left it on. Installed versions keep the address they were built with, so it must stay reachable.

### Settings
```
Theme
[ ✓ System  |  Light  |  Dark ]

Privacy
┌──────────────────────────────────────┐
│ Share anonymous play counts     ( ○)  │
│ Sends the level, your mistakes, how   │
│ each game goes and the app version.   │
│ No name, no device ID, no moves.      │
└──────────────────────────────────────┘

About
│ Rate the app …                        │
```
The whole card is one switch for touch, keyboard and screen readers, in the style of the About rows, with
the palette's colours. On or off also shows by the position of the thumb, not by colour alone. Test
tag `play_counts`.

### Counter
- `server/`: one Worker (TypeScript) and one D1 table with a total per day, build type (release or debug),
  platform, app version, level, event, mistakes and retry.
- It accepts only the message above: known values, at most 25 events, at most 4 KB. Otherwise it answers
  400 and stores nothing. A stored message gets 204. The app version is checked by its form (two or
  three numbers of up to two digits; iOS reports 1.0), so a release never needs a change on the
  counter. When the apps are to send anything new, the counter is deployed first.
- **Workers' own logs are on by default and can hold IP addresses**, so `wrangler.jsonc` turns
  them off.
- It runs on the free `workers.dev` address. Cloudflare recommends an own domain for anything
  business-critical; this isn't.

### Reading the result
`npm run report` in `server/` prints a database view (`migrations/0002_report.sql`). A view, because
wrangler prints rows only for a query given with `--command`; for a file it prints statistics:

| Level | Started | Solved | Lost | Gave up | Solved on the first try | Solved after a restart | Mistakes when solved |
|---|---|---|---|---|---|---|---|

Solved, lost and gave up are first tries. Gave up = abandoned, or restarted before the third mistake.
"Solved on the first try" is the share of those three. "Mistakes when solved" is the average on first
tries; close to 2 means the three-mistake limit is tight. Release builds only. Below about 30 ended
first tries a level's share says little.

### Texts that change
- **Privacy Policy** (repo `mariamikv/sudoku-privacy-policy`), live before the release. A new
  section, "Play counts (optional)", says: off until you turn it on, in versions that have the
  switch in Settings; everything that is sent, field by field; that we keep only daily totals; that
  our counter runs at Cloudflare, which sees your IP address to make the connection, and that we
  don't store it; that turning it off deletes what is waiting, and that counts already added can't
  be picked out again because nothing links them to you. "What we collect", "Permissions", "Third
  parties", "Children" and the footer are corrected to match.
- **Store listing**, "PRIVATE BY DESIGN": *No account, no ads, no tracking. The app sends nothing
  unless you turn on "Share anonymous play counts" in Settings. That sends the level, your mistakes, how
  each game goes and the app version, never your name, a device ID or your moves. Your game is saved
  on your phone, not on a server.*
- **README, `SECURITY.md`, `openspec/project.md`** and the code comments that say the app has no
  internet permission.
- **iOS:** a privacy manifest declares Product Interaction, not linked to the player, no tracking, for
  analytics, plus the existing use of `UserDefaults` and of file sizes (Rust's file functions).

## Testing
- **Core (most of it):** each event once and with the right level and mistakes; nothing while off and no
  file; off deletes the file; the 100 limit; unreadable file; late answers; the exact message.
- **Counter:** totals add up; every kind of bad message stores nothing; the table has no other columns.
- **Android and iOS:** the switch shows the core's state; no address, no switch; nothing is sent while
  off; each kind of answer; a hanging connection doesn't delay a move. Senders are tested with a fake
  connection, never the real counter. CI has no counter address, so the iOS UI test starts the app
  with a launch argument that puts in a fake connection and shows the switch.
- **By hand, before release:** one game on a real phone shows up in the report; the same in flight
  mode arrives later.

## Risks
- *Few players will find the switch*, so the numbers show a small, willing group. Chosen knowingly. If
  too few arrive, asking once is a new decision for the owner.
- *Anyone can send made-up counts.* The address can be read out of the app. Fakes could spoil the
  totals or use up a day's free allowance, but there is nothing to steal and no bill on the free plan.
- *Installed 0.2.0 apps* have no switch, so the old promise stays true for them. The policy says it
  applies to versions with the switch. iOS has its own version number (1.0) and reports that.
- *Play's target age group.* If it includes children, Google's Families rules apply and could change
  this design, so it is checked first (task 1.2).
- *This computer can't build iOS.* iOS is checked in CI only, and there is no App Store listing yet.
