import SwiftUI

/// The single game screen: header, board, number pad and Restart.
struct ContentView: View {
    @ObservedObject var model: GameModel

    var body: some View {
        Group {
            if let snapshot = model.snapshot {
                GameScreen(snapshot: snapshot, model: model)
            } else {
                ProgressView()
            }
        }
    }
}

private struct GameScreen: View {
    let snapshot: GameSnapshot
    @ObservedObject var model: GameModel

    /// Set when a popup button is tapped, so the popup stays closed until the
    /// core's next snapshot arrives (SwiftUI closes alerts before that).
    @State private var answered = false

    private var playing: Bool { snapshot.status == .playing }
    private var inputEnabled: Bool { playing && !model.generating }

    private func popup(_ status: GameStatus) -> Binding<Bool> {
        Binding(
            get: { snapshot.status == status && !model.generating && !answered },
            set: { _ in }
        )
    }

    private func answer(_ action: @escaping () -> Void) -> () -> Void {
        { answered = true; action() }
    }

    var body: some View {
        layout
            .alert("Game over", isPresented: popup(.lost)) {
                Button("Restart", action: answer(model.restart))
                    .accessibilityIdentifier("dialog_restart")
                Button("New Game", action: answer(model.newGame))
                    .accessibilityIdentifier("dialog_new_game")
            } message: {
                let n = Int(snapshot.maxMistakes)
                Text(n == 1 ? "You made 1 mistake." : "You made \(n) mistakes.")
            }
            .alert("Puzzle solved!", isPresented: popup(.won)) {
                Button("New Game", action: answer(model.newGame))
                    .accessibilityIdentifier("dialog_new_game")
            } message: {
                Text("Nice work. Ready for another one?")
            }
            .onReceive(model.$snapshot) { _ in answered = false }
    }

    private var layout: some View {
        GeometryReader { geo in
            if geo.size.width > geo.size.height {
                // Landscape: the board on the left, the controls on the right.
                HStack(spacing: 24) {
                    board.frame(maxHeight: .infinity)
                    VStack(spacing: 16) {
                        HeaderView(snapshot: snapshot)
                        pad
                        restart
                    }
                    .frame(maxWidth: 420)
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 12)
            } else {
                ScrollView {
                    VStack(spacing: 16) {
                        HeaderView(snapshot: snapshot)
                        board
                        pad
                        restart
                    }
                    .frame(maxWidth: 520)
                    .padding(.horizontal, 16)
                    .padding(.vertical, 12)
                    .frame(maxWidth: .infinity)
                }
            }
        }
    }

    private var board: some View {
        BoardView(snapshot: snapshot, flash: nil, enabled: inputEnabled, onSelect: model.select)
    }

    private var pad: some View {
        NumberPadView(remaining: snapshot.remaining, enabled: inputEnabled, onDigit: model.enter)
    }

    @ViewBuilder private var restart: some View {
        if playing && snapshot.actions.contains(.restart) {
            Button("Restart", action: model.restart)
                .buttonStyle(.bordered)
                .disabled(model.generating)
                .accessibilityIdentifier("restart")
        }
    }
}

struct HeaderView: View {
    let snapshot: GameSnapshot

    var body: some View {
        HStack(alignment: .lastTextBaseline) {
            VStack(alignment: .leading, spacing: 2) {
                Text("Sudoku").font(.largeTitle)
                Text("Medium")
                    .font(.subheadline)
                    .foregroundColor(.secondary)
                    .accessibilityIdentifier("difficulty")
            }
            Spacer()
            Text("Mistakes: \(snapshot.mistakes)/\(snapshot.maxMistakes)")
                .font(.headline)
                .foregroundColor(.secondary)
                .accessibilityIdentifier("mistakes")
        }
    }
}
