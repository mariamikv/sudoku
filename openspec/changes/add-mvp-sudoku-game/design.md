# Design: MVP Sudoku game

## Context

### What the reference article does
Alfany et al. (JAIS 9(1), 2024) build an Android/Java Sudoku ("Sudo-KU") on top of
DFS-based backtracking:

| Aspect | Article | Takeaway for us |
|---|---|---|
| Solver | `solve(board)`: `find_empty` (first empty cell) → try 1..9 → `valid(board, n, pos)` scans the row, column and box → recurse; on failure reset to 0 and backtrack (Fig. 3) | The DFS/backtracking core is correct and simple, but it is *uninformed*: first-empty-cell order and O(27) scans per check |
| Generator | Fill the empty grid with DFS, then remove cells until a per-level "quota" of blanks is reached | Good two-phase idea, but **no uniqueness check**, so a puzzle can have several solutions and "correct digit" becomes ambiguous |
| Difficulty | Easy / Normal / Hard / Extreme, set only by blank count (≈43–46 blanks in tests) | The article admits blank count alone is a weak proxy. We pin Medium to 30–34 givens + uniqueness |
| Validation | A "Submit" button checks the whole board at the end | We validate every entry immediately against the unique solution, which the 3-mistake rule needs |
| Extras | Hint button, answer-key button, timer, leaderboard | Not in the MVP |
| Future work | "Port to iOS and other platforms" | Covered by the shared Rust core plus native UIs |

### Our goals
- One logic implementation, tested once, used on both platforms.
- Generation fast enough to feel instant (< 50 ms on a phone).
- Losing progress is impossible in practice.

### Non-goals
Human-style difficulty grading (technique-based), multiple levels, hints.

## Decisions

### D1. Shared Rust core with UniFFI
- `sudoku-core` is a pure library (no FFI types), so it is easy to unit-test and benchmark.
- `sudoku-ffi` wraps it with `#[uniffi::export]` (proc-macro mode, no UDL file) and is built as
  `cdylib` (Android) and `staticlib` (iOS).
- FFI surface (kept small on purpose):
  ```rust
  #[derive(uniffi::Object)]
  pub struct GameController { inner: Mutex<Session>, store: Store }

  #[uniffi::export]
  impl GameController {
      #[uniffi::constructor]
      fn new(storage_dir: String) -> Arc<Self>;     // load-or-create
      fn snapshot(&self) -> GameSnapshot;
      fn select(&self, index: u8) -> GameSnapshot;
      fn enter(&self, digit: u8) -> GameSnapshot;   // into selected cell
      fn restart(&self) -> GameSnapshot;
      fn new_game(&self) -> GameSnapshot;           // call off the main thread
  }

  #[derive(uniffi::Record)]
  pub struct GameSnapshot {
      cells: Vec<u8>, givens: Vec<bool>, selected: Option<u8>,
      mistakes: u8, max_mistakes: u8, status: GameStatus,
      actions: Vec<GameAction>, last_error: Option<WrongEntry>, error_seq: u32,
      remaining: Vec<u8>, // count left for digits 1..9
  }
  #[derive(uniffi::Enum)] pub enum GameStatus { Playing, Lost, Won }
  #[derive(uniffi::Enum)] pub enum GameAction { Restart, NewGame }
  ```
- **Alternatives considered:** a separate Kotlin + Swift implementation (two copies of the
  rules to keep in sync, rejected); Kotlin Multiplatform (the user asked for Rust); a hand-written
  JNI + C header (more boilerplate and unsafe code than UniFFI).

### D2. Efficient solver: bitmask DFS + MRV + singles
The same backtracking scheme as the article, with three standard upgrades:

```
state: rows[9], cols[9], boxes[9]: u16   // bit d set = digit d used
cand(i) = !(rows[r] | cols[c] | boxes[b]) & 0x3FE

solve(state, limit, count):
    loop:                                 // constraint propagation
        pick empty cell i with min popcount(cand(i))   // MRV
        if none: count += 1; return              // solved
        if popcount == 0: return                 // dead end → backtrack
        if popcount == 1: place it, continue     // naked single, no branching
        break
    for d in bits(cand(i)) (shuffled when generating):
        place(i, d); solve(...); unplace(i, d)
        if count >= limit: return                // early exit
```
- Validity check: O(1) bit test, instead of the article's 27-cell scan.
- MRV makes the search tree tiny for Medium puzzles (usually < 100 nodes vs thousands).
- Board stored as `[u8; 81]` plus the three mask arrays: copy-cheap, no heap allocation
  inside the search.
- Iterative over a fixed-size stack, or recursion with depth ≤ 81. Both are safe; we start with recursion.

### D3. Generator: randomized fill + uniqueness-preserving dig
1. Fill boxes 0, 4 and 8 with random permutations (they share no row, column or box).
2. Finish the grid with the solver (`limit = 1`, shuffled candidate order).
3. Shuffle the 81 positions. For each position (and its 180° mirror, for nicer symmetry),
   remove the clue(s) and keep the removal only if `count_solutions(limit = 2) == 1`.
4. Stop when givens ≤ target (random 30..=34). If stuck above 34, retry (max 5 attempts).
- Expected cost: ~50–80 uniqueness checks × microseconds each, which is well under the 50 ms target.

### D4. Mistake rule = compare with the stored solution
Because the puzzle has exactly one solution, "wrong" simply means `digit != solution[i]`.
Wrong digits are **not** placed (the digit shows in red for ~800 ms with an error vibration,
then the cell is empty again), and correct ones lock.
Side effects: no erase button is needed, a full board is always a won board, and the UI
needs no conflict highlighting.

### D4b. Action availability lives in the core
| Status | Actions | UI |
|---|---|---|
| `Playing` | `Restart` | Restart button under the number pad |
| `Lost` | `Restart`, `NewGame` | Modal "Game over" popup with both buttons |
| `Won` | `NewGame` | Modal "Puzzle solved!" popup |

The core ignores intents that are not in `actions`, so a stray tap can't start a new game
mid-play. Because the popup is derived from `status` (not from a one-off UI event), it
reappears after a relaunch.

Trade-off: Restart during play resets the mistakes to 0, so a player can avoid losing by
restarting. This is accepted, because it was explicitly requested.

### D4c. Error feedback (vibration + red digit)
- The core only reports `last_error: Option<WrongEntry { index, digit }>`, plus a
  monotonically increasing `error_seq: u32`. The counter lets the UI trigger feedback even
  when the same wrong digit is entered twice in a row.
- Android: `LaunchedEffect(snapshot.errorSeq)` → `view.performHapticFeedback(REJECT)`
  (API 30+), falling back to `Vibrator.vibrate(VibrationEffect.createOneShot(50, DEFAULT))`.
  Needs the `VIBRATE` permission only for the fallback. The red digit is animated with `animateColorAsState`/alpha.
- iOS: `.onChange(of: snapshot.errorSeq)` → `UINotificationFeedbackGenerator().notificationOccurred(.error)`
  (or `.sensoryFeedback(.error, trigger:)` on iOS 17+). Red digit is shown via `withAnimation`.
- The third mistake uses a stronger haptic, then the game-over popup.

### D5. Persistence: core-owned, write-through, atomic
- The platform passes only a directory path. The Rust `Store` writes `game.json` via tmp +
  `fsync` + `rename`. One implementation for both OSes, with no Room / Core Data.
- Format:
  ```json
  {"version":1,"puzzle":"530070000...","solution":"534678912...",
   "entries":"000000000...","mistakes":1,"status":"playing"}
  ```
  The selection is not saved (it is UI-only).
- A save takes ~1 KB and well under a millisecond, so doing it on every move is fine. The
  native shells also don't have to depend on lifecycle callbacks (`onStop`, `scenePhase`).
- **Alternatives considered:** Android DataStore + iOS UserDefaults (two code paths, same data);
  SQLite (overkill for one record).

### D6. Platform shells
- **Android:** `GameViewModel(controller)` holds `StateFlow<GameSnapshot>`. Intents call the
  controller (on `Dispatchers.Default` for `newGame`). `GameScreen` composable =
  `Header` + `Board` (Canvas or `LazyVerticalGrid`) + `NumberPad` + `RestartButton`, plus `GameOverDialog` / `WinDialog` driven by `status`.
  The controller is created once in `Application` using `filesDir.absolutePath`.
- **iOS:** `@Observable final class GameModel` wraps the controller, and `ContentView` has the
  same four sub-views. The storage dir is `FileManager...applicationSupportDirectory`.
- Both shells derive all visibility from `snapshot.actions` and `snapshot.status`. They
  contain no rule logic.

## Risks / Trade-offs
- **Native build complexity** → mitigated by scripted builds (`scripts/build-android.sh` with
  `cargo-ndk`, `scripts/build-ios.sh` producing the XCFramework) and pinned UniFFI versions.
- **Clue count ≠ felt difficulty.** Two 32-clue puzzles can differ a lot in how hard they
  feel. Accepted for the MVP. Later: grade by solver techniques needed (singles only → Easy/Medium).
- **Mutex in GameController** → `new_game` holds the lock ~tens of ms, and the UI disables
  input while it runs, so there is no contention in practice.
- **Binary size** → release profile with `lto = true`, `opt-level = "s"`, `strip = true`,
  `panic = "abort"`. Expected < 1 MB per ABI.

## Migration Plan
Greenfield, so no migration is needed. The save `version` field enables future migrations.

## Resolved Questions
1. **New Game during play?** No. It is offered only when the game has ended: in the win popup,
   and in the game-over popup (see 2).
2. **Restart during play?** Yes, as a button under the number pad. After the 3rd mistake, a
   popup with **Restart** and **New Game** appears.
3. **Feedback on a wrong entry?** Yes: an error vibration, and the digit shown in red (D4c).

## Open Questions
None.
