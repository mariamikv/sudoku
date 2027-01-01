import SwiftUI

extension Difficulty {
    /// The level name shown in the header, the sheet and the cards.
    var label: String {
        switch self {
        case .easy: return "Easy"
        case .medium: return "Medium"
        case .hard: return "Hard"
        }
    }

    var hint: String {
        switch self {
        case .easy: return "Plenty of clues. A gentle warm-up."
        case .medium: return "Fewer clues. Some steps need planning."
        case .hard: return "Sparse clues. Slow, careful logic."
        }
    }

    static let all: [Difficulty] = [.easy, .medium, .hard]
}

/// game-screen "Level Sheet": "Choose difficulty", one row per level with a
/// description, nothing preselected, and Cancel. `replacing` is the level of a
/// game in progress, which a new game would replace: the sheet offers to
/// restart it ("Restart in the Level Sheet") and warns first. Cancel, a swipe
/// down or the scrim close it. `onHeight` reports the content height for the
/// sheet detent.
struct LevelSheet: View {
    let replacing: Difficulty?
    let onRestart: () -> Void
    let onPick: (Difficulty) -> Void
    let onCancel: () -> Void
    let onHeight: (CGFloat) -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Space.s3) {
                Text("Choose difficulty")
                    .font(SudokuType.sheetTitle)
                    .padding(.horizontal, Space.s1)
                    .accessibilityAddTraits(.isHeader)
                if let replacing {
                    row(
                        "Restart this puzzle",
                        hint: "Clears your numbers and notes.",
                        icon: "arrow.counterclockwise",
                        action: onRestart
                    )
                    .accessibilityLabel("Restart this puzzle. Clears your numbers and notes.")
                    .accessibilityIdentifier("restart")
                    HStack(alignment: .top, spacing: 10) {
                        Image(systemName: "info.circle")
                            .font(.system(size: 17))
                            .accessibilityHidden(true)
                        Text("Starting a new game replaces your saved \(replacing.label) game.")
                            .font(SudokuType.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    .padding(.horizontal, 14)
                    .padding(.vertical, Space.s3)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(RoundedRectangle(cornerRadius: Radius.key).fill(Palette.note.color))
                    .accessibilityElement(children: .combine)
                    .accessibilityIdentifier("level_warning")
                }
                VStack(spacing: Space.s2) {
                    ForEach(Difficulty.all, id: \.self) { level in
                        row(level.label, hint: level.hint, icon: "chevron.forward") { onPick(level) }
                            .accessibilityLabel("Start \(level.label) game. \(level.hint)")
                            .accessibilityIdentifier("level_\(level.label.lowercased())")
                    }
                }
                Button("Cancel", action: onCancel)
                    .buttonStyle(TextActionStyle())
                    .accessibilityIdentifier("level_cancel")
            }
            .padding(.horizontal, Space.s4)
            .padding(.top, Space.s6)
            .padding(.bottom, Space.s2) // iOS adds the bottom safe area below it
            .background(GeometryReader { geo in
                Color.clear
                    .onAppear { onHeight(geo.size.height) }
                    .onChange(of: geo.size.height) { onHeight($0) }
            })
        }
        .foregroundColor(Palette.textGiven.color)
        .background(Palette.surface.color.ignoresSafeArea())
        // Contain, so the buttons keep their own identifiers.
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("level_sheet")
    }

    /// One target and one VoiceOver stop: "Start Medium game. Fewer clues. …".
    private func row(_ name: String, hint: String, icon: String, action: @escaping () -> Void) -> some View {
        let shape = RoundedRectangle(cornerRadius: 16)
        return Button(action: action) {
            HStack(spacing: Space.s3) {
                VStack(alignment: .leading, spacing: 2) {
                    Text(name).font(SudokuType.inter(17, .semibold, relativeTo: .headline))
                    Text(hint)
                        .font(SudokuType.secondary)
                        .foregroundColor(Palette.textMuted.color)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                Image(systemName: icon)
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundColor(Palette.textMuted.color)
            }
            .padding(.leading, Space.s4)
            .padding(.trailing, Space.s3)
            .padding(.vertical, Space.s3)
            .frame(maxWidth: .infinity, minHeight: 72)
            .background(shape.fill(Palette.raised.color))
            .overlay(shape.strokeBorder(Palette.rule.color, lineWidth: 1))
            .contentShape(shape)
        }
        .buttonStyle(.plain)
    }
}
