import SwiftUI

@main
struct SudokuApp: App {
    @StateObject private var model: GameModel
    @StateObject private var playCounts: PlayCounts

    @MainActor
    init() {
        SudokuFonts.register()
        if LaunchArguments.resetSave {
            // UI tests start from the default theme too.
            UserDefaults.standard.removeObject(forKey: ThemePreference.storageKey)
        }
        let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "0.0"
        let playCounts = PlayCounts(
            makeEngine: { Engine.shared },
            connection: Self.counterConnection(version: version),
            appVersion: version,
            debug: Self.isDebugBuild
        )
        let model = GameModel(
            makeEngine: { Engine.shared },
            onGameStartedOrEnded: { playCounts.onGameStartedOrEnded() }
        )
        _playCounts = StateObject(wrappedValue: playCounts)
        _model = StateObject(wrappedValue: model)
    }

    var body: some Scene {
        WindowGroup {
            RootView(model: model, playCounts: playCounts)
        }
    }

    #if DEBUG
    private static let isDebugBuild = true
    #else
    private static let isDebugBuild = false
    #endif

    /// `nil` in a build without a counter address (`PlayCounts.xcconfig`).
    private static func counterConnection(version: String) -> CounterConnection? {
        #if DEBUG
        if LaunchArguments.fakeCounter { return AcceptingCounter() }
        #endif
        let host = Bundle.main.infoDictionary?["PlayCountsHost"] as? String
        return HTTPCounterConnection.url(host: host).map { HTTPCounterConnection(url: $0, appVersion: version) }
    }
}

/// The game, shared by the screens and the play counts. Opened on first use,
/// which is always off the main thread.
private enum Engine {
    static let shared: GameController = {
        let dir = GameStorage.directory()
        if LaunchArguments.resetSave {
            // UI tests start every launch from a fresh save file, with sharing off.
            for file in ["game.json", "play_counts.json"] {
                try? FileManager.default.removeItem(at: dir.appendingPathComponent(file))
            }
        }
        return GameController(storageDir: dir.path)
    }()
}

/// Set by the UI tests.
private enum LaunchArguments {
    static let resetSave = ProcessInfo.processInfo.arguments.contains("-uiTestingResetSave")
    static let fakeCounter = ProcessInfo.processInfo.arguments.contains("-uiTestingPlayCounts")
}

#if DEBUG
/// For UI tests: accepts everything and connects to nothing.
private struct AcceptingCounter: CounterConnection {
    func post(_ body: String) async throws -> Int { 204 }
}
#endif

/// Where the Rust core keeps its files: Application Support, created on first use.
enum GameStorage {
    static func directory() -> URL {
        let fm = FileManager.default
        let dir = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }
}
