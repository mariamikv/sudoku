import SwiftUI

@main
struct SudokuApp: App {
    @StateObject private var model = GameModel(makeEngine: {
        GameController(storageDir: GameStorage.directory().path)
    })

    var body: some Scene {
        WindowGroup {
            ContentView(model: model)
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
