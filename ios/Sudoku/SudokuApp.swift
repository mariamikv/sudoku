import SwiftUI

@main
struct SudokuApp: App {
    init() {
        SudokuFonts.register()
        if ProcessInfo.processInfo.arguments.contains("-uiTestingResetSave") {
            // UI tests start from the default theme too.
            UserDefaults.standard.removeObject(forKey: ThemePreference.storageKey)
        }
    }

    @StateObject private var model = GameModel(makeEngine: {
        let dir = GameStorage.directory()
        if ProcessInfo.processInfo.arguments.contains("-uiTestingResetSave") {
            // UI tests start every launch from a fresh save file.
            try? FileManager.default.removeItem(at: dir.appendingPathComponent("game.json"))
        }
        return GameController(storageDir: dir.path)
    })

    var body: some Scene {
        WindowGroup {
            RootView(model: model)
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
