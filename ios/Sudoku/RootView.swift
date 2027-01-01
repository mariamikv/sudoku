import SwiftUI

/// Screens pushed over Home (app-shell spec, "Navigation"). Every launch starts on Home.
enum Route: Hashable {
    case game
}

/// The app: Home and Game, plus the level sheet (shared by Home and Game) and
/// the Settings sheet (from Home). Privacy Policy opens the hosted page in the
/// browser (app-shell "Privacy Policy Link"). The model holds the game;
/// navigation, open sheets and the theme choice are UI state only.
struct RootView: View {
    @ObservedObject var model: GameModel
    @State private var path: [Route] = []
    @State private var settingsOpen = false
    /// The level sheet's content height, used as its detent so every level shows.
    /// One with Restart and the warning (`true`) and one without, so that it
    /// opens at the right height instead of growing under the player's finger.
    @State private var levelSheetHeights: [Bool: CGFloat] = [true: 520, false: 370]
    @Environment(\.openURL) private var openURL
    @AppStorage(ThemePreference.storageKey) private var storedTheme = ThemePreference.system.rawValue

    private var theme: Binding<ThemePreference> {
        Binding(
            get: { ThemePreference(rawValue: storedTheme) ?? .system },
            set: { storedTheme = $0.rawValue }
        )
    }

    /// The level of a game in progress, which a new game would replace.
    private var replacing: Difficulty? {
        model.snapshot.flatMap { $0.status == .playing ? $0.difficulty : nil }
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
                }
            }
        }
        .sheet(isPresented: Binding(
            get: { model.levelSheetVisible },
            set: { if !$0 { model.dismissLevelSheet() } }
        )) {
            LevelSheet(
                replacing: replacing,
                onRestart: {
                    model.restart()
                    if path.isEmpty { path = [.game] }
                },
                onPick: { level in
                    model.newGame(level: level)
                    if path.isEmpty { path = [.game] }
                },
                onCancel: model.dismissLevelSheet,
                onHeight: { levelSheetHeights[replacing != nil] = $0 }
            )
            .presentationDetents([.height(levelSheetHeights[replacing != nil] ?? 520), .large])
            .presentationDragIndicator(.visible)
            .preferredColorScheme(theme.wrappedValue.colorScheme)
        }
        .sheet(isPresented: $settingsOpen) {
            SettingsSheet(
                theme: theme,
                onPrivacy: { openURL(PrivacyPolicy.url) },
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
