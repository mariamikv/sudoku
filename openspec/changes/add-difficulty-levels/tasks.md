## 1. Grader (Rust, `sudoku-core/src/grader.rs`)
- [x] 1.1 `Difficulty` enum (Easy/Medium/Hard, `Ord`, serde lowercase); `Grade { difficulty: Option<Difficulty>, steps: Vec<Step> }`; candidate-mask grid initialised from `Board`
- [x] 1.2 Easy techniques: naked single, hidden single. The "easiest step first" loop. Tests: singles-only reference puzzle → Easy
- [x] 1.3 Locked candidates (pointing + claiming). Unit test on a crafted candidate grid for each
- [x] 1.4 Naked pair, hidden pair. Unit tests; a reference puzzle → Medium
- [x] 1.5 Naked triple, hidden triple. Unit tests
- [x] 1.6 X-Wing, Swordfish (rows and columns). Unit tests; X-Wing reference puzzle → Hard
- [x] 1.7 XY-Wing. Unit test
- [x] 1.8 Unrated detection (a known puzzle needing chains → `None`, no panic). Test that the hidden single comes before an available X-Wing
- [x] 1.9 Property test: for any generated puzzle, the grader's final board equals `solve()` whenever the grade is `Some`

## 2. Generator (Rust)
- [x] 2.1 `generate(difficulty, rng)` / `generate_seeded`; `Puzzle.difficulty`; per-level clue ranges and retry limits as constants
- [x] 2.2 Grade while generating: dig to a minimal puzzle, then fill back (one lookahead pass for an exact landing, then keep clues that stay at the level up to the clue target); safety net never returns harder or Unrated; fallback to closest-below. Medium 20 (later 30, task 2.4) / Hard 40 attempts and Medium budget 100 ms phone / 25 ms CI (agreed with the user; see design §3–4)
- [x] 2.3 Replace `generate_medium*` call sites (game.rs, session/store tests, benches)
- [x] 2.4 Property tests per level (1,000 seeds, `#[ignore]` release): ≥99% exact grade, 100% ≤ target, unique, givens ⊂ solution, clue range. Use the distribution to tune the ranges in `design.md`
- [x] 2.5 Benches: `grade`, `generate_{easy,medium,hard}`. Extend the release timing gate to the new CI limits (Easy 12 / Medium 25 / Hard 75 ms, 0.25 ms grade)

## 3. Session, persistence, game (Rust)
- [x] 3.1 `Session` keeps `difficulty` + `last_difficulty`; `start_new` takes the puzzle's level; snapshot fields
- [x] 3.2 `Game::new_game(difficulty)`; first launch → Medium (the corrupt-file → readable `last_difficulty` rule needs v2 and is done in 3.3). FFI `new_game()` repeats the last level until 4.1
- [x] 3.3 Save format v2 (`SAVE_VERSION = 2`); v1 → Medium migration; unknown or missing difficulty → corrupt; corrupt file → fresh game at its readable `last_difficulty` (`Store::last_difficulty_hint`), else Medium
- [x] 3.4 Tests for every scenario in `specs/game-session` and `specs/game-persistence` of this change (incl. v1 fixture file round-trip)

## 4. FFI
- [x] 4.1 UniFFI `Difficulty` enum; `GameController.new_game(difficulty)`; `GameSnapshot.difficulty` / `last_difficulty`. Android `GameViewModel.newGame()` passes the last level until 5.1
- [x] 4.2 Regenerate bindings (`scripts/gen-bindings.sh`), build Android native libs; bindings stay uncommitted. Verified: Kotlin + Swift bindings have `newGame(difficulty)`; `scripts/build-android.sh debug` builds all 3 ABIs; `testDebugUnitTest` passes; outputs are git-ignored. `connectedDebugAndroidTest` not run (no device attached)

## 5. Android
- [x] 5.1 `GameViewModel.newGame(difficulty)`; UI state exposes `difficulty`, `lastDifficulty`, `levelSheetVisible`. ViewModel tests for open / cancel / pick written here (test-first) rather than in 5.3; `GameRoute` repeats the last level until 5.2 wires the sheet
- [x] 5.2 Header shows level; `LevelSheet` (`ModalBottomSheet`) opened from popup New Game, preselect, Cancel back to popup; string resources. Verified on the Pixel_10 emulator: header shows the saved level, sheet preselects it, Cancel returns to the popup, Hard starts a Hard game; `GameFlowTest` updated to pick a level
- [x] 5.3 Compose UI test `winThenPickHard`: solve the board through the UI → win → New Game → last level preselected → Cancel back to the popup → Hard → header "Hard", also after recreation (ViewModel tests are in 5.1). Passes on the Pixel_10 emulator

## 6. iOS (with `add-mvp-sudoku-game` 7.x)
- [x] 6.1 Header level, level sheet from popup New Game, preselect + Cancel; `newGame(difficulty)` off the main thread (`GameModel` queue). `GameModel` level tests written here, as on Android (5.1); verified on the iOS simulator in CI
- [x] 6.2 XCTest for `GameModel` level flow (in 6.1); XCUITest `testWinThenPickHard`: win → New Game → last level preselected → Cancel back to the popup → Hard → header "Hard", also after relaunch. Passes on the iOS simulator in CI

## 7. Verification & release
- [x] 7.1 `cargo fmt --check`, `clippy -D warnings`, `cargo test`, `cargo test --release -- --ignored`; `./gradlew testDebugUnitTest`. All pass (2026-11-29): Rust 93 lib + integration tests, release gates (Easy 1000/1000, Medium 1000/1000, Hard 998/1000 exact; p95 2.2 / 23.1 / 28.3 ms), Android 10 unit + 2 device tests on the Pixel_10 emulator; iOS CI green on `main`
- [x] 7.2 Measure Hard generation p95 on a mid-range device (< 300 ms). `scripts/device-timing.sh` runs the Rust timing gate natively on any connected device against the phone budgets (`SUDOKU_BUDGET_SCALE=4`). Pixel_10 emulator (x86_64, near desktop speed): p95 Easy 1.9 / Medium 17.9 / Hard 26.1 ms, grade 0.17 ms. Real Pixel 10 (arm64, flagship, 2026-11-29): p95 Easy 3.2 / Medium 12.7 / Hard 17.6 ms, grade 0.10 ms, all far inside the phone budgets (Hard has ~17x headroom). Accepted by the user on the Pixel 10 result (a flagship, not mid-range): with ~17x headroom on Hard, a mid-range phone is expected to stay well inside the budget
- [x] 7.3 Manual QA: update an install that has a v1 save mid-game → game kept as Medium. Done on the Pixel_10 emulator (2026-11-29): MVP app from `615e274` played to 3 correct entries + 1 mistake (v1 save), new app installed over it with `adb install -r` → header "Medium", "Mistakes: 1/3", same entries; the save stays v1 until the next move, then is written as v2 with `difficulty`/`last_difficulty` = `medium`. iOS never shipped a v1 build; the same Rust migration is covered by the v1 fixture tests (3.4)
- [~] 7.4 `openspec validate add-difficulty-levels --strict` (after `add-mvp-sudoku-game` is archived); archive after release. OpenSpec CLI 2.2.0 installed (2026-11-29): passes `--strict` (only the expected "target spec does not exist" notes, until the MVP is archived). Simulated in a scratch copy: archive MVP → this change validates strictly against the real specs → archive it → all 4 specs pass `openspec validate --specs --strict`. Fixed on the way: long requirements split (Technique Tiers, Never Harder Than Requested), and the MODIFIED Puzzle Generation keeps every base scenario. **Remaining:** archive after release (`openspec archive add-mvp-sudoku-game`, then `openspec archive add-difficulty-levels`)
