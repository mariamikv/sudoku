import SwiftUI

/// game-screen "End-of-Game Cards": the Out of mistakes result in place of the
/// number pad: Restart (primary), New Game (secondary) and Home, following the
/// core's available actions.
struct EndCard: View {
    let snapshot: GameSnapshot
    let onRestart: () -> Void
    let onNewGame: () -> Void
    let onHome: () -> Void

    var body: some View {
        ResultContent(snapshot: snapshot, onRestart: onRestart, onNewGame: onNewGame, onHome: onHome)
            .padding(.top, Space.s6)
            .frame(maxWidth: .infinity)
            .background(
                RoundedRectangle(cornerRadius: 24)
                    .fill(Palette.surface.color)
                    .shadow(color: Color.black.opacity(0.08), radius: 12, y: 8)
            )
            .overlay(RoundedRectangle(cornerRadius: 24).strokeBorder(Palette.rule.color, lineWidth: 1))
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier("card_lost")
    }
}

/// game-screen "Solved Sheet": the Solved result shown in a bottom sheet over
/// the frozen board: New Game (primary) and Home. Opening it announces the
/// result and moves VoiceOver focus to New Game.
struct SolvedSheet: View {
    let snapshot: GameSnapshot
    let onNewGame: () -> Void
    let onHome: () -> Void

    @AccessibilityFocusState private var newGameFocused: Bool

    var body: some View {
        ScrollView {
            ResultContent(
                snapshot: snapshot,
                onRestart: {},
                onNewGame: onNewGame,
                onHome: onHome,
                newGameFocus: $newGameFocused
            )
            .padding(.top, Space.s7)
        }
        .foregroundColor(Palette.textGiven.color)
        .background(Palette.surface.color.ignoresSafeArea())
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("solved_sheet")
        .onAppear {
            let level = snapshot.difficulty.label
            let mistakes = Int(snapshot.mistakes)
            let noun = mistakes == 1 ? "mistake" : "mistakes"
            UIAccessibility.post(notification: .announcement, argument: "Puzzle solved. \(level), \(mistakes) \(noun).")
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.6) { newGameFocused = true }
        }
    }
}

/// After the Solved sheet is dismissed: New Game and Home in place of the number pad.
struct WonActions: View {
    let onNewGame: () -> Void
    let onHome: () -> Void

    var body: some View {
        HStack(spacing: Space.s3) {
            Button("Home", action: onHome)
                .buttonStyle(TextActionStyle())
                .accessibilityIdentifier("won_home")
            Button("New Game", action: onNewGame)
                .buttonStyle(TonalButtonStyle())
                .accessibilityIdentifier("won_new_game")
        }
    }
}

/// Status mark, title, level and mistakes, then the buttons for the core's actions plus Home.
private struct ResultContent: View {
    let snapshot: GameSnapshot
    let onRestart: () -> Void
    let onNewGame: () -> Void
    let onHome: () -> Void
    var newGameFocus: AccessibilityFocusState<Bool>.Binding?

    private var won: Bool { snapshot.status == .won }
    private var accent: Color { won ? Palette.success.color : Palette.error.color }
    private var summary: String {
        let mistakes = Int(snapshot.mistakes)
        return "\(snapshot.difficulty.label) · \(mistakes) \(mistakes == 1 ? "mistake" : "mistakes")"
    }

    var body: some View {
        VStack(spacing: 6) {
            Circle()
                .strokeBorder(accent, lineWidth: 2)
                .frame(width: 48, height: 48)
                .overlay(
                    Image(systemName: won ? "checkmark" : "xmark")
                        .font(.system(size: 22, weight: .bold))
                        .foregroundColor(accent)
                )
                .accessibilityHidden(true)
            Text(won ? "Solved" : "Out of mistakes")
                .font(SudokuType.cardTitle)
                .foregroundColor(accent)
                .multilineTextAlignment(.center)
                .padding(.top, Space.s2)
                .accessibilityAddTraits(.isHeader)
            Text(verbatim: summary)
                .font(SudokuType.secondary)
                .foregroundColor(Palette.textMuted.color)
                .padding(.bottom, 14)

            if won {
                if snapshot.actions.contains(.newGame) {
                    newGameButton
                }
            } else {
                if snapshot.actions.contains(.restart) {
                    Button("Restart", action: onRestart)
                        .buttonStyle(PrimaryButtonStyle())
                        .accessibilityIdentifier("card_restart")
                }
                if snapshot.actions.contains(.newGame) {
                    Button("New Game", action: onNewGame)
                        .buttonStyle(SecondaryButtonStyle())
                        .padding(.top, Space.s2)
                        .accessibilityIdentifier("card_new_game")
                }
            }
            Button("Home", action: onHome)
                .buttonStyle(TextActionStyle())
                .accessibilityIdentifier("card_home")
        }
        .padding(.horizontal, Space.s5)
        .padding(.bottom, Space.s5)
    }

    @ViewBuilder private var newGameButton: some View {
        let button = Button("New Game", action: onNewGame)
            .buttonStyle(PrimaryButtonStyle())
            .accessibilityIdentifier("card_new_game")
        if let newGameFocus {
            button.accessibilityFocused(newGameFocus)
        } else {
            button
        }
    }
}
