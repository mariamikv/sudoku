import SwiftUI

extension Difficulty {
    /// The level name shown in the header and the sheet.
    var label: String {
        switch self {
        case .easy: return "Easy"
        case .medium: return "Medium"
        case .hard: return "Hard"
        }
    }

    var hint: String {
        switch self {
        case .easy: return "Every step has one obvious answer"
        case .medium: return "Needs a few pencil-mark tricks"
        case .hard: return "Needs advanced tricks like X-Wing"
        }
    }

    static let all: [Difficulty] = [.easy, .medium, .hard]
}

/// Easy / Medium / Hard, opened from New Game. Tapping a level starts it.
/// `lastPicked` (from the core's snapshot) is highlighted and marked selected.
/// Cancel or swiping the sheet away returns to the popup it came from.
struct LevelSheet: View {
    let lastPicked: Difficulty
    let onPick: (Difficulty) -> Void
    let onCancel: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Choose a level").font(.title2.bold())
            ForEach(Difficulty.all, id: \.self) { level in
                levelButton(level)
            }
            HStack {
                Spacer()
                Button("Cancel", action: onCancel)
                    .accessibilityIdentifier("level_cancel")
            }
        }
        .padding(24)
        // Contain, so the buttons keep their own identifiers.
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("level_sheet")
    }

    private func levelButton(_ level: Difficulty) -> some View {
        let isLast = level == lastPicked
        return Button {
            onPick(level)
        } label: {
            VStack(alignment: .leading, spacing: 2) {
                Text(level.label).font(.headline)
                Text(isLast ? "\(level.hint) · Last played" : level.hint)
                    .font(.footnote)
                    .foregroundColor(.secondary)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.vertical, 12)
            .padding(.horizontal, 16)
            .background(
                RoundedRectangle(cornerRadius: 24)
                    .fill(isLast ? Color.accentColor.opacity(0.18) : Color.clear)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 24)
                    .stroke(isLast ? Color.clear : Color.secondary.opacity(0.4), lineWidth: 1)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(isLast ? [.isButton, .isSelected] : .isButton)
        .accessibilityIdentifier("level_\(level.label.lowercased())")
    }
}
