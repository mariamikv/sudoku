import SwiftUI

/// Screens pushed over Home (app-shell spec, "Navigation"). Every launch starts on Home.
enum Route: Hashable {
    case game
    case privacy
}

/// The app: Home, Game and Privacy Policy, plus the level sheet (shared by
/// Home and Game) and the Settings sheet (from Home). The model holds the
/// game; navigation, open sheets and the theme choice are UI state only.
struct RootView: View {
    @ObservedObject var model: GameModel
    @State private var path: [Route] = []
    @State private var settingsOpen = false
    @AppStorage(ThemePreference.storageKey) private var storedTheme = ThemePreference.system.rawValue

    private var theme: Binding<ThemePreference> {
        Binding(
            get: { ThemePreference(rawValue: storedTheme) ?? .system },
            set: { storedTheme = $0.rawValue }
        )
    }

    var body: some View {
        NavigationStack(path: $path) {
            HomeView(
                offer: model.homeOffer,
                onResume: { path = [.game] },
                onNewGame: model.openLevelSheet,
                onSettings: { settingsOpen = true }
            )
            .navigationDestination(for: Route.self) { route in
                switch route {
                case .game:
                    GameView(model: model, onBack: { path.removeAll() })
                case .privacy:
                    PrivacyView(onBack: { path.removeAll() })
                }
            }
        }
        .sheet(isPresented: Binding(
            get: { model.levelSheetVisible },
            set: { if !$0 { model.dismissLevelSheet() } }
        )) {
            LevelSheet(
                replacing: model.snapshot.flatMap { $0.status == .playing ? $0.difficulty : nil },
                onPick: { level in
                    model.newGame(level: level)
                    if path.isEmpty { path = [.game] }
                },
                onCancel: model.dismissLevelSheet
            )
            .presentationDetents([.medium, .large])
            .presentationDragIndicator(.visible)
            .preferredColorScheme(theme.wrappedValue.colorScheme)
        }
        .sheet(isPresented: $settingsOpen) {
            SettingsSheet(
                theme: theme,
                onPrivacy: {
                    settingsOpen = false
                    path = [.privacy]
                },
                onClose: { settingsOpen = false }
            )
            .presentationDetents([.medium, .large])
            .presentationDragIndicator(.visible)
            .preferredColorScheme(theme.wrappedValue.colorScheme)
        }
        .overlay { LaunchOverlay(ready: model.snapshot != nil) }
        .preferredColorScheme(theme.wrappedValue.colorScheme)
    }
}
