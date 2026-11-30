import SwiftUI

/// Screens pushed over Home (app-shell spec, "Navigation"). Every launch starts on Home.
enum Route: Hashable {
    case game
}

/// The app: Home, then Game, plus the level sheet, which Home and Game share.
/// The model holds the game; navigation is UI state only.
struct RootView: View {
    @ObservedObject var model: GameModel
    @State private var path: [Route] = []

    var body: some View {
        NavigationStack(path: $path) {
            HomeView(
                offer: model.homeOffer,
                onResume: { path = [.game] },
                onNewGame: model.openLevelSheet,
                onSettings: nil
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
        }
    }
}
