import SwiftUI

/// game-screen "End-of-Game Sheet": the result shown in a bottom sheet over
/// the frozen board. Solved: New Game (primary) and Home. Out of mistakes:
/// Restart (primary), New Game and Home. Buttons follow the core's available
/// actions. Opening it announces the result and moves VoiceOver focus to the
/// primary action. `onHeight` reports the content height for the sheet detent.
struct ResultSheet: View {
    let snapshot: GameSnapshot
    let onRestart: () -> Void
    let onNewGame: () -> Void
    let onHome: () -> Void
    let onHeight: (CGFloat) -> Void

    @AccessibilityFocusState private var primaryFocused: Bool

    private var won: Bool { snapshot.status == .won }
    private var accent: Color { won ? Palette.success.color : Palette.error.color }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Space.s5) {
                header
                tiles
                buttons
            }
            .padding(.horizontal, Space.s5)
            .padding(.top, Space.s7)
            // Small: the sheet's bottom safe area adds the rest.
            .padding(.bottom, Space.s2)
            .background(GeometryReader { geo in
                Color.clear
                    .onAppear { onHeight(geo.size.height) }
                    .onChange(of: geo.size.height) { onHeight($0) }
            })
        }
        .foregroundColor(Palette.textGiven.color)
        .background(Palette.surface.color.ignoresSafeArea())
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier(won ? "solved_sheet" : "lost_sheet")
        .onAppear {
            let level = snapshot.difficulty.label
            let mistakes = Int(snapshot.mistakes)
            let noun = mistakes == 1 ? "mistake" : "mistakes"
            let text = won ? "Puzzle solved. \(level), \(mistakes) \(noun)." : "Out of mistakes. \(level)."
            UIAccessibility.post(notification: .announcement, argument: text)
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.6) { primaryFocused = true }
        }
    }

    /// Status mark beside the title and a one-line summary.
    private var header: some View {
        HStack(spacing: Space.s4) {
            Circle()
                .strokeBorder(accent, lineWidth: 2)
                .frame(width: 48, height: 48)
                .overlay(
                    Image(systemName: won ? "checkmark" : "xmark")
                        .font(.system(size: 22, weight: .bold))
                        .foregroundColor(accent)
                )
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(won ? "Solved" : "Out of mistakes")
                    .font(SudokuType.cardTitle)
                    .foregroundColor(accent)
                    .accessibilityAddTraits(.isHeader)
                Text(won ? "Every row, column and box is complete." : "That was the third wrong digit.")
                    .font(SudokuType.secondary)
                    .foregroundColor(Palette.textMuted.color)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    /// Two equal tiles: Level and Mistakes.
    private var tiles: some View {
        HStack(spacing: Space.s3) {
            tile("Level", snapshot.difficulty.label)
            tile("Mistakes", "\(snapshot.mistakes) of \(snapshot.maxMistakes)")
        }
    }

    private func tile(_ label: String, _ value: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(label)
                .font(SudokuType.inter(12, .medium, relativeTo: .caption1))
                .foregroundColor(Palette.textMuted.color)
            Text(verbatim: value)
                .font(SudokuType.inter(17, .semibold, relativeTo: .body))
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, Space.s4)
        .padding(.vertical, Space.s3)
        .background(RoundedRectangle(cornerRadius: Radius.key).fill(Palette.note.color))
        .accessibilityElement(children: .combine)
    }

    /// The primary action full width, the others side by side below it.
    @ViewBuilder private var buttons: some View {
        VStack(spacing: Space.s3) {
            if won {
                if snapshot.actions.contains(.newGame) {
                    Button("New Game", action: onNewGame)
                        .buttonStyle(PrimaryButtonStyle())
                        .accessibilityFocused($primaryFocused)
                        .accessibilityIdentifier("card_new_game")
                }
                Button("Home", action: onHome)
                    .buttonStyle(SecondaryButtonStyle())
                    .accessibilityIdentifier("card_home")
            } else {
                if snapshot.actions.contains(.restart) {
                    Button("Restart", action: onRestart)
                        .buttonStyle(PrimaryButtonStyle())
                        .accessibilityFocused($primaryFocused)
                        .accessibilityIdentifier("card_restart")
                }
                HStack(spacing: Space.s3) {
                    Button("Home", action: onHome)
                        .buttonStyle(SecondaryButtonStyle())
                        .accessibilityIdentifier("card_home")
                    if snapshot.actions.contains(.newGame) {
                        Button("New Game", action: onNewGame)
                            .buttonStyle(SecondaryButtonStyle())
                            .accessibilityIdentifier("card_new_game")
                    }
                }
            }
        }
    }
}

/// After the end-of-game sheet is dismissed: the same actions in place of the
/// number pad. Won: Home and New Game. Lost: Restart and New Game, Home below.
struct EndActions: View {
    let snapshot: GameSnapshot
    let onRestart: () -> Void
    let onNewGame: () -> Void
    let onHome: () -> Void

    private var won: Bool { snapshot.status == .won }

    var body: some View {
        VStack(spacing: Space.s2) {
            HStack(spacing: Space.s3) {
                if won {
                    Button("Home", action: onHome)
                        .buttonStyle(TextActionStyle())
                        .accessibilityIdentifier("won_home")
                } else if snapshot.actions.contains(.restart) {
                    Button("Restart", action: onRestart)
                        .buttonStyle(TextActionStyle())
                        .accessibilityIdentifier("lost_restart")
                }
                if snapshot.actions.contains(.newGame) {
                    Button("New Game", action: onNewGame)
                        .buttonStyle(TonalButtonStyle())
                        .accessibilityIdentifier(won ? "won_new_game" : "lost_new_game")
                }
            }
            if !won {
                Button("Home", action: onHome)
                    .buttonStyle(TextActionStyle())
                    .accessibilityIdentifier("lost_home")
            }
        }
    }
}
