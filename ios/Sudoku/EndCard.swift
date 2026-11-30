import SwiftUI

/// game-screen "End-of-Game Cards": in place of the number pad when the game
/// ends. Solved: New Game (primary) and Home. Out of mistakes: Restart
/// (primary), New Game (secondary) and Home. The buttons follow the core's
/// available actions; Home is always there.
struct EndCard: View {
    let snapshot: GameSnapshot
    let onRestart: () -> Void
    let onNewGame: () -> Void
    let onHome: () -> Void

    @AccessibilityFocusState private var newGameFocused: Bool

    private var won: Bool { snapshot.status == .won }
    private var accent: Color { won ? Palette.success.color : Palette.error.color }
    private var mistakes: Int { Int(snapshot.mistakes) }
    private var summary: String {
        "\(snapshot.difficulty.label) · \(mistakes) \(mistakes == 1 ? "mistake" : "mistakes")"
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
                    Button("New Game", action: onNewGame)
                        .buttonStyle(PrimaryButtonStyle())
                        .accessibilityFocused($newGameFocused)
                        .accessibilityIdentifier("card_new_game")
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
        .padding(.top, Space.s6)
        .padding(.bottom, Space.s5)
        .frame(maxWidth: .infinity)
        .background(
            RoundedRectangle(cornerRadius: 24)
                .fill(Palette.surface.color)
                .shadow(color: Color.black.opacity(0.08), radius: 12, y: 8)
        )
        .overlay(RoundedRectangle(cornerRadius: 24).strokeBorder(Palette.rule.color, lineWidth: 1))
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(won ? "card_solved" : "card_lost")
        .onAppear {
            guard won else { return }
            let level = snapshot.difficulty.label
            let noun = mistakes == 1 ? "mistake" : "mistakes"
            UIAccessibility.post(notification: .announcement, argument: "Puzzle solved. \(level), \(mistakes) \(noun).")
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.6) { newGameFocused = true }
        }
    }
}
