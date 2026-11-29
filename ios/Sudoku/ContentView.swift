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
    /// Last `errorSeq` given feedback; starts at the opened game's value so a
    /// restored game does not replay old feedback.
    @State private var handledSeq: UInt32
    /// The wrong digit shown in red for ~800 ms.
    @State private var flash: WrongEntry?

    init(snapshot: GameSnapshot, model: GameModel) {
        self.snapshot = snapshot
        _model = ObservedObject(wrappedValue: model)
        _handledSeq = State(initialValue: snapshot.errorSeq)
    }

    private func showErrorFeedback() {
        let feedback = ErrorFeedback.react(to: snapshot, handledSeq: handledSeq)
        handledSeq = snapshot.errorSeq
        guard let entry = feedback.entry else { return }
        feedback.play()
        withAnimation(.easeIn(duration: 0.1)) { flash = entry }
        let seq = snapshot.errorSeq
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.8) {
            guard handledSeq == seq else { return }
            withAnimation(.easeOut(duration: 0.25)) { flash = nil }
        }
    }

    private var playing: Bool { snapshot.status == .playing }
    private var inputEnabled: Bool { playing && !model.generating }

    private func popup(_ status: GameStatus) -> Binding<Bool> {
        Binding(
            get: { snapshot.status == status && !model.generating && !model.levelSheetVisible && !answered },
            set: { _ in }
        )
    }

    private func answer(_ action: @escaping () -> Void) -> () -> Void {
        { answered = true; action() }
    }

    var body: some View {
        layout
            .overlay {
                if model.generating { GeneratingOverlay() }
            }
            .alert("Game over", isPresented: popup(.lost)) {
                Button("Restart", action: answer(model.restart))
                    .accessibilityIdentifier("dialog_restart")
                Button("New Game", action: answer(model.openLevelSheet))
                    .accessibilityIdentifier("dialog_new_game")
            } message: {
                let n = Int(snapshot.maxMistakes)
                Text(n == 1 ? "You made 1 mistake." : "You made \(n) mistakes.")
            }
            .alert("Puzzle solved!", isPresented: popup(.won)) {
                Button("New Game", action: answer(model.openLevelSheet))
                    .accessibilityIdentifier("dialog_new_game")
            } message: {
                Text("Nice work. Ready for another one?")
            }
            .onReceive(model.$snapshot) { _ in answered = false }
            // Cancel in the level sheet brings back the popup it came from.
            .onChange(of: model.levelSheetVisible) { visible in if !visible { answered = false } }
            .sheet(isPresented: Binding(
                get: { model.levelSheetVisible },
                set: { if !$0 { model.dismissLevelSheet() } }
            )) {
                LevelSheet(
                    lastPicked: snapshot.lastDifficulty,
                    onPick: { model.newGame(level: $0) },
                    onCancel: model.dismissLevelSheet
                )
                .presentationDetents([.medium])
            }
            .onChange(of: snapshot.errorSeq) { _ in showErrorFeedback() }
    }

    private var layout: some View {
        GeometryReader { geo in
            if geo.size.width > geo.size.height {
                // Landscape: the board on the left, the controls on the right.
                HStack(spacing: 24) {
                    board.frame(maxHeight: .infinity)
                    VStack(spacing: 16) {
                        HeaderView(snapshot: snapshot, mistakeFlash: flash != nil)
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
                        HeaderView(snapshot: snapshot, mistakeFlash: flash != nil)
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
        BoardView(snapshot: snapshot, flash: flash, enabled: inputEnabled, onSelect: model.select)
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
    var mistakeFlash = false

    var body: some View {
        HStack(alignment: .lastTextBaseline) {
            VStack(alignment: .leading, spacing: 2) {
                Text("Sudoku").font(.largeTitle)
                Text(snapshot.difficulty.label)
                    .font(.subheadline)
                    .foregroundColor(.secondary)
                    .accessibilityIdentifier("difficulty")
            }
            Spacer()
            Text("Mistakes: \(snapshot.mistakes)/\(snapshot.maxMistakes)")
                .font(.headline)
                .fontWeight(mistakeFlash ? .bold : .regular)
                .foregroundColor(mistakeFlash ? .red : .secondary)
                .accessibilityIdentifier("mistakes")
        }
    }
}

/// Shown over the board while a new puzzle is generated.
private struct GeneratingOverlay: View {
    var body: some View {
        ZStack {
            Color.black.opacity(0.32).ignoresSafeArea()
            VStack(spacing: 12) {
                ProgressView()
                Text("Creating a new puzzle…")
            }
            .padding(24)
            .background(RoundedRectangle(cornerRadius: 16).fill(Color(.systemBackground)))
        }
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("generating")
    }
}
