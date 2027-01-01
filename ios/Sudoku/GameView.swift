import SwiftUI

/// The game screen (game-screen spec, "Game Screen Layout"): header, board,
/// then the number pad and actions. Portrait stacks them; landscape puts the
/// board on one side.
struct GameView: View {
    @ObservedObject var model: GameModel
    let onBack: () -> Void

    var body: some View {
        Group {
            if let snapshot = model.snapshot {
                GameScreen(snapshot: snapshot, model: model, onBack: onBack)
            } else {
                ProgressView()
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Palette.background.color.ignoresSafeArea())
        .foregroundColor(Palette.textGiven.color)
        .navigationBarBackButtonHidden(true)
        .toolbar(.hidden, for: .navigationBar)
        // Hiding the bar turns the system's swipe back off; this lets it start again.
        .background(SwipeBack())
        .accessibilityAction(.escape, onBack)
    }
}

private struct GameScreen: View {
    let snapshot: GameSnapshot
    @ObservedObject var model: GameModel
    let onBack: () -> Void

    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    /// Last `errorSeq` given feedback; starts at the opened game's value so a
    /// restored game does not replay old feedback.
    @State private var handledSeq: UInt32
    @State private var shakeCell: Int?
    @State private var shakeOffset: CGFloat = 0

    init(snapshot: GameSnapshot, model: GameModel, onBack: @escaping () -> Void) {
        self.snapshot = snapshot
        _model = ObservedObject(wrappedValue: model)
        self.onBack = onBack
        _handledSeq = State(initialValue: snapshot.errorSeq)
    }

    private var playing: Bool { snapshot.status == .playing }
    private var inputEnabled: Bool { playing && !model.generating }

    /// game-screen "Wrong Entry Feedback": once per wrong entry a haptic, the
    /// announcement "<digit> entered. Incorrect." and a 2x shake of the cell
    /// (240 ms), skipped with Reduce Motion. The digit itself stays drawn.
    private func wrongEntryFeedback(_ snapshot: GameSnapshot) {
        let feedback = ErrorFeedback.react(to: snapshot, handledSeq: handledSeq)
        handledSeq = snapshot.errorSeq
        guard let entry = feedback.entry else { return }
        feedback.play()
        UIAccessibility.post(notification: .announcement, argument: "\(entry.digit) entered. Incorrect.")
        guard !reduceMotion else { return }
        shakeCell = Int(entry.index)
        let steps: [CGFloat] = [-6, 6, -3.6, 3.6, 0]
        for (k, x) in steps.enumerated() {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.048 * Double(k)) {
                withAnimation(.linear(duration: 0.048)) { shakeOffset = x }
            }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.26) { shakeCell = nil }
    }

    private var ended: Bool { (snapshot.status == .won || snapshot.status == .lost) && !model.generating }

    /// The player closed the result sheet (swipe or scrim) for this result.
    @State private var resultDismissed = false
    /// Keeps the result sheet down while the level sheet is on its way in or
    /// out: SwiftUI cannot present one while the other is still animating.
    @State private var suppressResult = false
    /// The result sheet's content height, used as its detent so it fits the content.
    @State private var resultHeight: CGFloat = 420

    private var resultSheetShown: Binding<Bool> {
        Binding(
            get: { ended && !resultDismissed && !suppressResult && !model.levelSheetVisible },
            set: { shown in
                // Only the player's own dismissal counts: not closing it for the
                // level sheet, and not the game moving on (Restart).
                if !shown && ended && !suppressResult && !model.levelSheetVisible { resultDismissed = true }
            }
        )
    }

    /// New Game from the result sheet: close it first, then open the level sheet.
    private func newGameFromResultSheet() {
        suppressResult = true
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.45) { model.openLevelSheet() }
    }

    var body: some View {
        layout
            .overlay {
                if model.generating { GeneratingOverlay() }
            }
            .sheet(isPresented: resultSheetShown) {
                ResultSheet(
                    snapshot: snapshot,
                    onRestart: model.restart,
                    onNewGame: newGameFromResultSheet,
                    onHome: onBack,
                    onHeight: { resultHeight = $0 }
                )
                // Fits the content (its top padding clears the drag indicator;
                // iOS adds the bottom safe area below it); large for big text.
                .presentationDetents([.height(resultHeight), .large])
                .presentationDragIndicator(.visible)
            }
            .onChange(of: model.levelSheetVisible) { visible in
                if visible {
                    suppressResult = true
                } else {
                    // Let the level sheet finish closing before the result sheet comes back.
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.45) { suppressResult = false }
                }
            }
            .onChange(of: snapshot.status) { _ in
                resultDismissed = false
                suppressResult = false
            }
            // The closure belongs to the screen before the change, so its own
            // `snapshot` is the old one: `next` is what to react to.
            .onChange(of: snapshot) { [snapshot] next in
                wrongEntryFeedback(next) // does nothing unless `errorSeq` moved
                if let text = noteAnnouncement(from: snapshot, to: next) {
                    UIAccessibility.post(notification: .announcement, argument: text)
                }
            }
    }

    private var layout: some View {
        GeometryReader { geo in
            if geo.size.width > geo.size.height {
                // Landscape: the board on one side, header and controls on the other.
                HStack(spacing: Space.s6) {
                    board.frame(maxHeight: .infinity)
                    ScrollView {
                        VStack(spacing: Space.s3) {
                            GameHeader(snapshot: snapshot, onBack: onBack)
                            controls
                        }
                    }
                    .frame(maxWidth: 420)
                }
                .padding(Space.s2)
            } else {
                ScrollView {
                    VStack(spacing: 0) {
                        GameHeader(snapshot: snapshot, onBack: onBack)
                        board
                            .frame(maxWidth: min(geo.size.width - Space.s4, max(geo.size.height - 300, 240), 560))
                            .padding(.top, Space.s3)
                        controls
                            .frame(maxWidth: min(geo.size.width - Space.s4, 560))
                            .padding(.horizontal, Space.s2)
                            .padding(.top, Space.s6)
                            .padding(.bottom, Space.s4)
                    }
                    .frame(maxWidth: .infinity)
                }
            }
        }
    }

    private var board: some View {
        BoardView(
            snapshot: snapshot,
            enabled: inputEnabled,
            onSelect: model.select,
            shakeCell: shakeCell,
            shakeOffset: shakeOffset
        )
    }

    @ViewBuilder private var controls: some View {
        if ended {
            // Under the result sheet, and what stays once it is dismissed.
            EndActions(snapshot: snapshot, onRestart: model.restart, onNewGame: model.openLevelSheet, onHome: onBack)
        } else {
            padAndActions
        }
    }

    private var padAndActions: some View {
        VStack(spacing: Space.s4) {
            NumberPadView(
                remaining: snapshot.remaining,
                notesMode: snapshot.notesMode,
                enabled: inputEnabled,
                onDigit: model.enter,
                onErase: model.erase
            )
            if playing {
                HStack(spacing: Space.s3) {
                    NotesButton(on: snapshot.notesMode, onToggle: model.toggleNotesMode)
                        .disabled(model.generating)
                    if snapshot.actions.contains(.newGame) {
                        Button("New Game", action: model.openLevelSheet)
                            .buttonStyle(TonalButtonStyle())
                            .disabled(model.generating)
                            .accessibilityIdentifier("new_game")
                    }
                }
            }
        }
    }
}

/// Back to Home, the level as the title, and the mistakes pill (spec: "Mistakes Indicator").
struct GameHeader: View {
    let snapshot: GameSnapshot
    let onBack: () -> Void

    var body: some View {
        ZStack {
            Text(snapshot.difficulty.label)
                .font(SudokuType.barTitle)
                .accessibilityAddTraits(.isHeader)
                .accessibilityIdentifier("difficulty")
            HStack {
                Button(action: onBack) {
                    Image(systemName: "chevron.backward")
                        .font(.system(size: 20, weight: .semibold))
                        .frame(width: 48, height: 48)
                }
                .foregroundColor(Palette.textGiven.color)
                .accessibilityLabel("Home")
                .accessibilityIdentifier("back")
                Spacer()
                MistakesPill(used: Int(snapshot.mistakes), limit: Int(snapshot.maxMistakes))
            }
        }
        .padding(.horizontal, Space.s2)
        .frame(minHeight: 52)
    }
}

struct MistakesPill: View {
    let used: Int
    let limit: Int

    var body: some View {
        HStack(spacing: Space.s2) {
            HStack(spacing: Space.s1) {
                ForEach(0..<limit, id: \.self) { k in
                    if k < used {
                        Circle().fill(Palette.error.color).frame(width: 8, height: 8)
                    } else {
                        Circle().strokeBorder(Palette.boardLineThin.color, lineWidth: 1.5).frame(width: 8, height: 8)
                    }
                }
            }
            Text(verbatim: "\(used)/\(limit)")
                .font(SudokuType.label)
                .monospacedDigit()
        }
        .padding(.horizontal, Space.s3)
        .frame(minHeight: 32)
        .background(Capsule().fill(Palette.surface.color))
        .overlay(Capsule().strokeBorder(Palette.rule.color, lineWidth: 1))
        .padding(.trailing, Space.s2)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("Mistakes: \(used) of \(limit)")
        .accessibilityAddTraits(.isStaticText)
        .accessibilityIdentifier("mistakes")
    }
}

/// Shown over the board while a new puzzle is generated.
private struct GeneratingOverlay: View {
    var body: some View {
        ZStack {
            Palette.scrim.color.ignoresSafeArea()
            VStack(spacing: Space.s3) {
                ProgressView().tint(Palette.primary.color)
                Text("Creating a new puzzle…").font(SudokuType.secondary)
            }
            .padding(Space.s6)
            .background(RoundedRectangle(cornerRadius: 20).fill(Palette.surface.color))
        }
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("generating")
    }
}
