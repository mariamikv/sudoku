## 1. Repository & toolchain
- [x] 1.1 Create `core/` Cargo workspace with `sudoku-core` (lib), `sudoku-ffi` (cdylib + staticlib) and a pinned `uniffi-bindgen` CLI
- [~] 1.2 Add Rust targets: `aarch64-linux-android armv7-linux-androideabi x86_64-linux-android aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios` — Android targets ✓ (iOS targets: added by build-ios.sh on macOS)
- [x] 1.3 Install `cargo-ndk` (4.1.2). `uniffi` pinned to `=0.33.0`
- [x] 1.4 Release profile: `lto`, `opt-level="s"`, `strip`, `panic="abort"`
- [x] 1.5 CI: `cargo fmt --check`, `clippy -D warnings`, `cargo test`, benches (`.github/workflows/rust.yml`: bench build + release timing gate)

## 2. sudoku-engine (Rust)
- [x] 2.1 `Board` type: `[u8; 81]` + row/col/box `u16` masks; `place`/`unplace`/`candidates`
- [x] 2.2 Solver: DFS + MRV + naked singles; `solve()` and `count_solutions(limit)`
- [x] 2.3 Solver tests: known puzzles, multi-solution grid, contradictory grid
- [x] 2.4 Generator: diagonal-box seeding → randomized fill → symmetric uniqueness-preserving dig
- [x] 2.5 Medium target 30–34 givens with retry (max 5); seedable `SmallRng`
- [x] 2.6 Property tests (proptest): unique solution, givens ⊂ solution, clue count range
- [x] 2.7 `criterion` benches for generate + solve; timing gate as ignored release test (`cargo test --release -- --ignored`)

## 3. game-session (Rust)
- [x] 3.1 `Session` struct: puzzle, solution, entries, mistakes, status, selected, last_error
- [x] 3.2 Intents: `select`, `enter`, `restart`, `new_game`; status transitions Playing→Lost/Won
- [x] 3.3 Action table: Playing→[Restart], Lost→[Restart, NewGame], Won→[NewGame]; ignore unavailable intents
- [x] 3.4 `GameSnapshot` builder (no solution leak, `remaining` digit counts, `actions`, `last_error`, `error_seq`)
- [x] 3.5 Unit tests for every scenario in `specs/game-session/spec.md`

## 4. game-persistence (Rust)
- [x] 4.1 serde save model v1 (81-char strings) + validation on load
- [x] 4.2 `Store`: atomic write (tmp + fsync + rename), load-or-create, corrupt-file recovery
- [x] 4.3 Hook write-through save after each state-changing intent
- [x] 4.4 Tests: round-trip, corrupt JSON, wrong length, givens/solution mismatch, tmp leftover

## 5. FFI layer
- [x] 5.1 `GameController` UniFFI object (Mutex<Session> + Store), records and enums
- [x] 5.2 `scripts/gen-bindings.sh` → Kotlin + Swift sources
- [x] 5.3 Android native build: Gradle tasks `cargoNdk<Variant>` + `uniffiBindgen<Variant>` (generated sources); `scripts/build-android.sh` wraps Gradle
- [x] 5.4 (written; first run needs macOS) `scripts/build-ios.sh` → `ios/SudokuCore.xcframework`

## 6. Android (Jetpack Compose)
- [x] 6.1 Gradle project, Compose BOM, Material 3, JNA dependency for UniFFI
- [x] 6.2 `SudokuApplication` creates `GameController(filesDir)`; `GameViewModel` with `StateFlow<GameUiState>`
- [x] 6.3 Composables: `Header`, `Board`, `NumberPad`, `RestartButton` (Playing only)
- [x] 6.4 `GameOverDialog` (Restart + New Game) and `WinDialog` (New Game); non-dismissable `AlertDialog`
- [x] 6.5 Wrong-entry feedback: red digit fade (~800 ms), red mistakes counter, `REJECT` haptic + `Vibrator` fallback, stronger haptic on 3rd mistake
- [x] 6.6 All intents (incl. `newGame`) on a serial `Dispatchers.IO` worker; progress overlay while generating
- [x] 6.7 Accessibility labels, dark theme, 360 dp layout check; landscape side-by-side layout (lint: no issues)
- [x] 6.8 Tests: 6 ViewModel unit tests; Compose UI test on emulator (Lost popup, popup after recreation, Restart, New Game). Won popup, kill-and-relaunch restore and 360 dp checked manually on the Pixel_10 emulator

## 7. iOS (SwiftUI)
- [x] 7.1 Xcode project, link XCFramework + generated Swift bindings. The project is generated from `ios/project.yml` (XcodeGen); `.github/workflows/ios.yml` builds the XCFramework and runs the tests on an iOS simulator (macOS runner)
- [x] 7.2 `GameModel` wrapping `GameController(applicationSupportDir)`. Uses `ObservableObject`, not `@Observable`, to keep the iOS 16 minimum from `project.md`; intents run on one serial queue; XCTests with a fake engine (CI)
- [x] 7.3 Views: `HeaderView`, `BoardView`, `NumberPadView`, `RestartButton` (Playing only). Launch UI test checks them on the simulator and saves a screenshot (CI artifact)
- [x] 7.4 Game-over `.alert` (Restart + New Game) and win `.alert` (New Game), bound to `status`. Game-over popup, Restart and New Game covered by XCUITests (CI); the win popup is exercised in 7.8. App honours `-uiTestingResetSave` so UI tests start from a fresh save
- [x] 7.5 Wrong-entry feedback: red digit fade, red mistakes counter, `UINotificationFeedbackGenerator(.error)`, `.heavy` impact on 3rd mistake. When to fire (once per `errorSeq`, stronger on the 3rd) is unit-tested in `ErrorFeedback`; the UI test checks the counter and the empty cell. Haptics and the 800 ms flash still need a check on a real iPhone
- [x] 7.6 `newGame` off the main thread with progress overlay. Uses `GameModel`'s serial background queue (same effect as `Task.detached`); a unit test checks no engine call runs on the main thread
- [x] 7.7 VoiceOver labels, dark mode, iPhone SE layout check. UI tests check the spoken labels; CI creates an iPhone SE (3rd gen) simulator in dark appearance and checks that the whole game fits in portrait and landscape (screenshots in the CI artifact; landscape screenshots come out distorted on the simulator, so landscape is checked by hit-testing only)
- [x] 7.8 Tests: XCTest for `GameModel`; XCUITest for Restart mid-game, Lost/Won popups, relaunch restore. All pass on the iOS simulator in CI (the win test solves the board through the UI)

## 8. Verification & release
- [~] 8.1 Manual QA on a real device per platform: kill app mid-game → progress restored. **Android done** on a Pixel 10 (Android 17, 2026-11-29): after 3 correct entries + 1 mistake, the board (all 81 cells), header and `game.json` were identical after (1) `kill -9` in the foreground, (2) `am force-stop`, (3) SIGKILL while in the background (cold relaunch, as the low-memory killer does); (4) a move followed instantly by `kill -9` was kept. **iPhone still to do.** Side finding (fixed): in dark mode with a monochrome wallpaper, dynamic colour made player entries near-white like the givens; entries now fall back to the app accent when `primary` has too little colour (`playerEntryColor`, unit-tested; checked on the Pixel 10)
- [x] 8.2 Measure generation time on a mid-range device (< 50 ms p95). Pixel 10 (flagship, 2026-11-29, via `scripts/device-timing.sh`): Medium p95 12.7 ms (now graded; budget raised to 100 ms by add-difficulty-levels). Accepted by the user on the Pixel 10 result (a flagship, not mid-range), as for add-difficulty-levels 7.2
- [x] 8.3 Resolve the open questions in `design.md` (resolved 2026-11-27)
- [~] 8.4 `openspec validate add-mvp-sudoku-game --strict`; archive after release. Passes `--strict` (2026-11-29, OpenSpec 2.2.0) after splitting two long requirements (Third Mistake Feedback; Puzzle Generation details moved to scenarios) and adding a Purpose to each spec. Archiving it was simulated successfully. **Remaining:** archive after release
