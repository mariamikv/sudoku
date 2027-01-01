# Design: Daily puzzle

## Context
The owner chose the calendar, the levels and the Home layout from sketches on 2027-01-01. Choices marked
**(call)** were made while writing this and can still be changed.

## Goals
- A small reason to open the app every day, for beginners and experts alike.
- Everyone gets the same puzzles on the same date, offline.
- Nothing a player has earned or started is ever lost by missing a day or playing another game.

## Non-goals
Everything under "Out of scope" in the proposal.

## What would make this a failure
- Two phones show different puzzles for the same day and level.
- A mark disappears.
- Playing the daily costs the player their ordinary game, or the other way round.
- The app nags.

## Approaches

### What a missed day does
1. **A calendar page (owner's choice).** Nothing is lost, and missed days can be played later. It pushes
   less to play today than a streak.
2. **A strict streak.** The strongest push, but losing a long one hurts the most loyal players.
3. **A streak that forgives a day a week.** Kinder, with one more rule to explain.

### How hard the daily is
1. **The player picks (owner's choice).** Everyone can fill a month. There is less of one shared puzzle.
2. **A weekly rhythm, Easy to Hard.** Like a newspaper, but beginners may leave every Sunday blank.
3. **Always Medium.** Simplest, but too hard for some and dull for others.

### Where the puzzles come from
1. **Made on the phone from the date (call).** Never runs out, needs no internet and adds no data. Costs
   a promise: for a given date the result must never change (§1).
2. **A list shipped with the app.** Every puzzle is fixed in advance, but the list ends one day, and a
   player who doesn't update runs out.
3. **Downloaded.** Breaks "everything works offline".

### How the daily sits beside the ordinary game
1. **Its own handle and its own files (call).** `GameController` and `game.json` stay as they are, so
   Resume, New Game and the play counts keep working unchanged. Five short methods exist on both handles.
2. **One controller that switches between two games.** Fewer methods, but Home and the sliding game
   screen could show the wrong board while it switches, and every existing rule needs "which game?".
3. **The daily as an ordinary New Game.** Almost no work, but it would wipe the game in progress.

## Decisions

### 1. The same puzzle on every phone
Today's generator can't promise this. `SmallRng` is a different algorithm on 32-bit phones, which the
app supports (`armeabi-v7a`), and `rand` says it may change between versions. So:
- `generate`, and the randomised solver it uses, take any random source, and choose through two small
  functions of our own (a number below `n`, and a shuffle) that use only 32-bit values. Ordinary games
  keep `SmallRng`.
- A daily puzzle uses `ChaCha8Rng`, whose output is fixed on every platform. Its 32-byte seed is the text
  `sudoku-daily-1`, then the year, month, day, level and attempt number.
- If a puzzle misses its exact level or clue range, the next attempt is made. A daily puzzle is always
  exactly at its level.

**Tried in a throwaway copy on 2027-01-01:** all 10,959 puzzles from 2027 to 2036 came out at their exact
level, with no two alike within a level. 19 needed a second attempt and none a third. The slowest took
105 ms on a desktop PC. This was 64-bit only, so the 32-bit check is task 2.2. In the finished version 23
need a second attempt and none a third.

**Later changes to the generator or the grader must not change any daily.** A test holds a fingerprint of
all ten years. If it fails, the old path stays for the old dates and a new recipe starts on a future date.

### 2. Days
- A day is a Gregorian date. The app passes in the phone's local date as `today`; the core never reads
  the clock.
- The first day is **1 January 2027 (call)**, so a new player has past days to explore.
- Days after `today` are closed. If the phone's date is before the first day, Home shows no Today card.
- Home and the Calendar read the date again when they appear, when the app comes to the front, and at
  midnight while they are open. A game that is open keeps its own day.
- Changing the phone's clock can open future days. Accepted: there is nobody to compete with.

### 3. Marks and unfinished games
- The first time any level of a day is solved, the day is marked, for good. A late solve, a solve after
  Restart and a second level all leave the same single mark.
- Each day and level keeps its own unfinished game **(call)**, so looking at yesterday's Hard never costs
  today's Medium. It is saved from the first change on, and removed once solved.
- A solved level can be played again. That game is kept like any other until it is solved, and nothing in it
  changes the mark or that the level counts as solved.

### 4. Files
```
game.json                       the ordinary game, unchanged
daily/daily.json                {"version":1,"level":"medium","solved":{"2027-01-13":["medium"]}}
daily/2027-01-14-hard.json      an unfinished daily game, same format as game.json
```
- `Store` takes a file name, so daily games reuse the save format with its checks and migrations.
- Both are written atomically, like `game.json`.
- On solving, the mark is stored before the game file is removed. A solved game file found later only
  completes that step.
- An unreadable game file is deleted and that puzzle starts again, as today. **An unreadable `daily.json`
  is renamed to `daily.json.bad`, not deleted (call)**, because marks can't be made again.
- An unfinished game keeps the puzzle it started with.
- All of these files are in the folder that the phone's own backup covers. Task 6.3 tests that on Android.

### 5. Binding
`GameController.daily()` returns a `DailyController` that shares its lock.

| Method | Returns |
|---|---|
| `level()` | the level Today's puzzle would play |
| `days(from, count, today)` | one state per day: `Closed`, `Open`, `Started` or `Solved` |
| `day(day, today)` | for each of its three levels, whether it was ever solved, and its kept game: none, `Playing` (with cells filled) or `Lost` |
| `open(day, level, today)` | starts or continues that puzzle; nothing if the day is closed |
| `snapshot`, `select`, `enter`, `erase`, `toggle_notes_mode`, `restart` | a `GameSnapshot`, as for the ordinary game |

- `level()` is the last daily level opened. Before the first one it is the last level of the ordinary game,
  or Medium.
- `Started` means the day has an unfinished game and no mark.
- The snapshot of a daily game never offers New Game.
- `open` can take as long as New Game, so it runs on the same background worker and shows the same progress
  indicator. Both view models use **one** worker, so moves and saves keep their order.

### 6. Home
```
                                 ⚙
              ▦  Sudoku
┌──────────────────────────────────┐
│ Wednesday 13 January           › │
│  Mo  Tu  We  Th  Fr  Sa  Su      │
│  ●   ●  (13) 14  15  16  17      │
│ [        Today's puzzle        ] │
│ [            Medium            ] │
│           Change level           │
└──────────────────────────────────┘
[     Resume     ] [   New Game    ]
  Hard · 38 of 81
```
| Today | Button | Action under it |
|---|---|---|
| Not solved, level not started | "Today's puzzle", with the level | Change level |
| Not solved, level in progress | "Continue today's puzzle", "Medium · 38 of 81 filled" | Change level |
| Not solved, level lost | "Today's puzzle", "Medium · out of mistakes" | Change level |
| Solved | None. A check mark and "Solved today" | Play another level |

- The button opens that puzzle at once. The action under it opens the day sheet for today.
- While the card has its button, that is the only filled button on Home, and Resume and New Game are
  outlined, side by side. Once today is solved they look as they do now.
- The date and the week strip are one button that opens the Calendar.
- On 360 × 640 dp and on an iPhone SE, at normal text size, everything fits without scrolling. The mark
  and wordmark shrink to make room. At large text sizes Resume and New Game stack, and Home scrolls.

### 7. Calendar
```
 ‹         Calendar
   ‹     January 2027      ›
  Mo  Tu  We  Th  Fr  Sa  Su
                   ●   ●   3
   ●   5   ●   ●   ●   ●  10
   ●   ●  (13) 14  15  16  17
  18  19  20  21  22  23  24
  25  26  27  28  29  30  31
         9 of 31 solved
```
- A marked day is a filled `primary` disc with its number in `onPrimary`. Today has a `primary` ring. A
  started day has a small dot under its number **(call)**. Closed days are muted and can't be tapped.
- The week starts on the phone's own first day of the week.
- Arrows turn the page, from January 2027 to the current month. No swiping between months, which would
  clash with swiping back **(call)**.
- Tapping an open day opens its day sheet.
- The grid runs almost to the screen's edges, with 4-point margins on phones under 375 wide, so a day is at
  least 48 dp wide from 360 dp up and 44 pt at 320 pt. Only an Android phone narrower than 344 dp falls short.

### 8. Day sheet
The level sheet's look, with the date as its title and Easy, Medium and Hard as rows. The line under each
name says where it stands: the level's usual description, "38 of 81 filled" or "Out of mistakes". A level
that was ever solved has a check mark, and says "Solved · play again", "Solved · 38 of 81 filled" or
"Solved · out of mistakes". Picking a level continues its kept game, or starts it. Cancel is at the bottom. No row replaces anything, so there is no
warning. Opened from a daily game in play, it also has "Restart this puzzle" on top, as the level sheet
does for an ordinary game.

### 9. Game screen
- Header: the level, with the date under it in small text.
- **Change level** takes New Game's place and opens the day sheet.
- Solved sheet: **Calendar** (primary) and **Home (call)**, so the player sees the new mark land. It adds
  "10 of 31 solved in January" under the title.
- Out of mistakes sheet: **Restart** (primary), **Home** and **Change level**.
- Back returns to where the game was opened from, Home or the Calendar. Calendar in the solved sheet leaves
  the game behind: it goes back to the Calendar the game came from, or opens one over Home.
- Solving moves screen reader focus to Calendar, as it moves to New Game in an ordinary game.

### 10. Screen readers
- The Today card's date and strip read as one button: "Wednesday 13 January. 2 days solved this week. Open
  calendar".
- A day reads "Tuesday 12 January, solved", "…, started", "…, not solved" or "…, not open yet", and today
  adds "today".
- Turning the month announces its name and count.

### 11. Play counts
`add-play-counts` is being redesigned at the same time (checked 2027-01-01), so this change doesn't wait for
it and doesn't edit its spec. The rule to keep: **daily games are not counted.** The counts answer whether
the three levels are pitched right, and the text players agree to covers the ordinary game. Whichever of the
two merges second adds that rule and a test to `play-counts`. Nothing is counted by accident, because the
counting sits in `Game`, which daily games don't use.

## Risks
- **A later change alters a daily puzzle:** the fingerprint test in §1.
- **Home gets crowded:** the size rule in §6, checked with screenshots in task 6.2.
- **Marks are lost with the phone:** there is no account, so only the phone's own backup can move them.

## Left to the builder
Exact icons, how the hero shrinks, the calendar's layout in landscape, and how midnight is noticed.
