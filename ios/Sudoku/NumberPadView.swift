import SwiftUI

/// Digits 1–9. Each key shows how many of that digit are still missing and is
/// disabled at 0.
struct NumberPadView: View {
    let remaining: Data
    let enabled: Bool
    let onDigit: (Int) -> Void

    var body: some View {
        HStack(spacing: 6) {
            ForEach(1...9, id: \.self) { d in
                let left = Int(remaining[d - 1])
                let keyEnabled = enabled && left > 0
                Button {
                    onDigit(d)
                } label: {
                    VStack(spacing: 2) {
                        Text("\(d)").font(.system(size: 26))
                        Text("\(left)").font(.caption2).opacity(0.7)
                    }
                    .frame(maxWidth: .infinity, minHeight: 60)
                    .background(
                        RoundedRectangle(cornerRadius: 12).fill(Color.accentColor.opacity(0.15))
                    )
                }
                .buttonStyle(.plain)
                .disabled(!keyEnabled)
                .opacity(keyEnabled ? 1 : 0.38)
                .accessibilityIdentifier("digit_\(d)")
                .accessibilityLabel("Enter \(d), \(left) left")
            }
        }
    }
}
