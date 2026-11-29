# Sudoku — iOS (SwiftUI)

Levels: Easy / Medium / Hard (picked from New Game), 3 mistakes. All game rules live in
the Rust core (`../core`). This app renders `GameSnapshot`s and forwards taps.
Minimum iOS 16.

## Build & run (macOS)

One-time setup: Xcode, a stable Rust toolchain and [XcodeGen](https://github.com/yonaskolb/XcodeGen)
(`brew install xcodegen`).

```sh
scripts/build-ios.sh          # Rust → ios/SudokuCore.xcframework + ios/Generated/SudokuCore.swift
cd ios && xcodegen generate   # writes Sudoku.xcodeproj from project.yml
open Sudoku.xcodeproj         # run the "Sudoku" scheme on a simulator or device
```

The XCFramework, the generated Swift bindings and `Sudoku.xcodeproj` are build
outputs and are git-ignored. Rebuild them after changing the Rust FFI.

Tests (also run in CI on macOS, see `.github/workflows/ios.yml`):

```sh
xcodebuild test -project Sudoku.xcodeproj -scheme Sudoku \
  -destination 'platform=iOS Simulator,name=iPhone 16e'
```

## Structure

| File | What it does |
|---|---|
| `Sudoku/SudokuApp.swift` | App entry; opens the saved game in Application Support |
| `Sudoku/GameModel.swift` | `ObservableObject` that forwards intents to the core on a serial background queue |
| `Sudoku/ContentView.swift` | Game screen: header, popups, error feedback, progress overlay |
| `Sudoku/BoardView.swift`, `NumberPadView.swift` | The 9x9 board and the 1–9 keys |
| `Sudoku/LevelSheet.swift` | Easy / Medium / Hard sheet opened from New Game |
| `Sudoku/ErrorFeedback.swift` | When to give mistake feedback (once per wrong entry) and the haptics |
| `SudokuTests/` | XCTest: `GameModel` with a fake engine, feedback rules, Rust link test |
| `SudokuUITests/` | XCUITest: popups, flows, relaunch, level picker, accessibility, layout |

UI tests launch the app with `-uiTestingResetSave`, which deletes the save file first
so every test starts from a new game.
