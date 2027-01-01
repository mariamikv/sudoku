# Change: Daily puzzle with a calendar

## Why
The owner wants loyal daily players (2027-01-01). Notes came first. Today nothing in the app changes from
one day to the next, so there is no reason to open it on a particular day.

A daily puzzle gives a small one. Each solved day leaves an ink mark on a calendar page, and filling the
month is a goal that never punishes anyone for missing a day.

## What Changes
- **daily-puzzle (new):** every day has an Easy, a Medium and a Hard puzzle, made on the phone from the
  date, so every phone gets the same ones without internet. Solving any one of them marks the day. Past
  days stay open. Daily games are saved beside the ordinary game and never replace it.
- **app-shell:** Home gets a **Today card** with this week's marks and a **Today's puzzle** button, above
  Resume and New Game. A new **Calendar** screen shows a month at a time.
- **game-screen:** a daily game shows its date, and offers **Change level** where an ordinary game offers
  New Game.
- **Store listing and README:** describe the daily, in the release that has it.

### Decided by the owner (2027-01-01)
- A calendar page, not a streak. Missed days can be played later.
- The player picks the level. Solving any one earns the mark.
- Home layout A, the Today card.
- Erasers as a reward for the daily. They are their own change, `add-erasers`, built right after this one.

### Out of scope
- Reminders and notifications. The app stays free of prompts (owner, 2026-12-28).
- Streaks, trophies, timers, sharing a result, and comparing with other players.
- Playing a future day early.
- Counting daily games in the optional play counts.

## Impact
- Affected specs: `daily-puzzle` (new), `app-shell`, `game-screen`.
- Affected code: `sudoku-core` (new `daily.rs`; `generator.rs`, `solver.rs`, `store.rs`), `sudoku-ffi`,
  and on each platform Home, navigation, the game screen, the end-of-game sheet, a new calendar screen, a
  new day sheet and a view model for the daily.
- **FFI:** a new `DailyController`, from one new method on `GameController`. `GameSnapshot` does not change.
- `rand_chacha` becomes a direct dependency of `sudoku-core`. It is already in the app, through `rand`.
- No new permissions.
- Sequencing: needs `add-notes`, so merge that into `develop` first. It modifies specs from four open changes,
  so archive those first (see `tasks.md`). `add-play-counts` edits some of the same files and is being
  redesigned at the same time. Neither needs the other; whichever merges second rebases (design §11).
