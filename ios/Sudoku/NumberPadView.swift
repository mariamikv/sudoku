import SwiftUI

/// The number pad (game-screen spec, "Number Pad"): 1–5 on the first row, 6–9
/// and Erase on the second. Each key shows how many more of its digit are
/// needed. A digit with none left shows the completed state and does nothing
/// (it stays focusable). In notes mode the digits are drawn small, like the
/// notes they write. Never mirrored; labels keep their size at any text size,
/// with the Large Content Viewer on a long press.
struct NumberPadView: View {
    let remaining: Data
    let notesMode: Bool
    let enabled: Bool
    let onDigit: (Int) -> Void
    let onErase: () -> Void

    var body: some View {
        VStack(spacing: Space.s2) {
            ForEach(0..<2, id: \.self) { row in
                HStack(spacing: Space.s2) {
                    ForEach(0..<5, id: \.self) { col in
                        let d = row * 5 + col + 1
                        if d <= 9 {
                            digitKey(d, left: Int(remaining[d - 1]))
                        } else {
                            eraseKey
                        }
                    }
                }
            }
        }
        .environment(\.layoutDirection, .leftToRight)
    }

    private func digitKey(_ d: Int, left: Int) -> some View {
        let done = left == 0
        let note = notesMode && !done
        let digitColor = done ? Palette.textMuted : note ? Palette.textEntry : Palette.textGiven
        let shape = RoundedRectangle(cornerRadius: Radius.key)
        return Button {
            if !done { onDigit(d) }
        } label: {
            VStack(spacing: 5) {
                ZStack {
                    // Keeps the big digit's room, so "4 left" stays where it is.
                    Text(verbatim: "\(d)")
                        .font(SudokuType.digit(size: 24, weight: .medium))
                        .opacity(note ? 0 : 1)
                    if note {
                        Text(verbatim: "\(d)")
                            .font(SudokuType.digit(size: 16, weight: .medium))
                    }
                }
                .foregroundColor(digitColor.color)
                if done {
                    Image(systemName: "checkmark")
                        .font(.system(size: 12, weight: .bold))
                        .foregroundColor(Palette.textMuted.color)
                } else {
                    Text(verbatim: "\(left) left")
                        .font(SudokuType.fixed(12, .medium))
                        .foregroundColor(Palette.textMuted.color)
                }
            }
            .frame(maxWidth: .infinity, minHeight: 60)
            .background(shape.fill(done ? Color.clear : Palette.surface.color))
            .overlay(
                done
                    ? AnyView(shape.strokeBorder(Palette.boardLineThin.color, style: StrokeStyle(lineWidth: 1.5, dash: [5, 4])))
                    : AnyView(shape.strokeBorder(Palette.rule.color, lineWidth: 1))
            )
            .contentShape(shape)
        }
        .buttonStyle(.plain)
        .disabled(!enabled)
        .accessibilityIdentifier("digit_\(d)")
        .accessibilityLabel(done ? "\(d), all placed" : note ? "Note \(d)" : "Enter \(d), \(left) left")
        .accessibilityShowsLargeContentViewer {
            Text(verbatim: "\(d)")
        }
    }

    private var eraseKey: some View {
        let shape = RoundedRectangle(cornerRadius: Radius.key)
        return Button(action: onErase) {
            Text("Erase")
                .font(SudokuType.fixed(15, .semibold))
                .lineLimit(1)
                .minimumScaleFactor(0.7)
                .foregroundColor(Palette.primary.color)
                .frame(maxWidth: .infinity, minHeight: 60)
                .background(shape.fill(Palette.surface.color))
                .overlay(shape.strokeBorder(Palette.rule.color, lineWidth: 1))
                .contentShape(shape)
        }
        .buttonStyle(.plain)
        .disabled(!enabled)
        .accessibilityIdentifier("erase")
        .accessibilityShowsLargeContentViewer {
            Text("Erase")
        }
    }
}
