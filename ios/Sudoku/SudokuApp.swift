import SwiftUI

/// App entry point. The game screen arrives in tasks 7.2–7.6.
@main
struct SudokuApp: App {
    var body: some Scene {
        WindowGroup {
            Text("Sudoku")
        }
    }
}

/// Where the Rust core keeps `game.json`: Application Support, created on first use.
enum GameStorage {
    static func directory() -> URL {
        let fm = FileManager.default
        let dir = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }
}
