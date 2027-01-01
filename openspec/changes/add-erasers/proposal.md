# Change: Erasers, a second chance earned with the daily puzzle

## Why
The third mistake ends a game, and the only way on is to restart the puzzle from the beginning. Losing a
Hard puzzle that is nearly solved is probably the most painful moment in the app.

The owner suggested coins, earned with the daily puzzle and used to carry on (2027-01-01). This gives the
daily a practical reward as well as a mark.

## What Changes
- **erasers (new):** solving a day's puzzle for the first time earns an eraser. A player can hold three.
  After the third mistake an eraser removes the last wrong digit and takes one mistake back, once per game.
- **game-session, game-persistence (core):** a lost game can go back to play. Save format **v5** remembers
  the last wrong digit and whether an eraser was used.
- **game-screen:** the Out of mistakes sheet offers **Use an eraser** when there is one to use.
- **Home and the solved sheet** show how many erasers the player has. Home also gets **Back to game** for a
  lost ordinary game, so an eraser earned afterwards can rescue it.

### Decided by the owner (2027-01-01)
- Erasers, not coins. Coins make people expect a shop, and the store listing promises "nothing to buy".
- Each daily earns one, a player holds at most three, and uses one per game.

### Out of scope
- Selling erasers, or earning them by watching ads or any other way.
- Erasers that do anything else, such as giving a hint.
- Erasers for days solved before this version.

## Impact
- Affected specs: `erasers` (new), `game-session`, `game-persistence`, `game-screen`, `app-shell`.
- Affected code: `sudoku-core` (`session.rs`, `store.rs`, `game.rs`, `daily.rs`),
  `sudoku-ffi`, and on each platform Home and the end-of-game sheets.
- **BREAKING (FFI):** new `GameAction.UseEraser`, `GameSnapshot.erasers`, and `use_eraser` on both handles.
  Both apps ship with the core, so nothing outside this repository breaks.
- No new dependencies and no new permissions.
- Sequencing: built right after `add-daily-puzzle`, on top of it.
