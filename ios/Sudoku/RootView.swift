import SwiftUI
import UIKit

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
    @ObservedObject var playCounts: PlayCounts
    @State private var path: [Route] = []
    @State private var settingsOpen = false
    @Environment(\.openURL) private var openURL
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
                sharingPlayCounts: playCounts.sharing,
                onSharePlayCounts: playCounts.setSharing,
                onPrivacy: { openURL(PrivacyPolicy.url) },
                onClose: { settingsOpen = false }
            )
            .presentationDetents([.medium, .large])
            .presentationDragIndicator(.visible)
            .preferredColorScheme(theme.wrappedValue.colorScheme)
        }
        .overlay { LaunchOverlay(ready: model.snapshot != nil) }
        // After launch, and each time the app comes back to the front.
        .onAppear { playCounts.onAppInFront() }
        .onReceive(NotificationCenter.default.publisher(for: UIApplication.willEnterForegroundNotification)) { _ in
            playCounts.onAppInFront()
        }
        .preferredColorScheme(theme.wrappedValue.colorScheme)
    }
}
