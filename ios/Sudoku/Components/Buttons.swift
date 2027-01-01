import SwiftUI

// Buttons from the design's "Buttons & states" board. Labels always show and
// wrap at large text sizes; heights are minimums, so buttons grow.

/// One per screen: Resume, or New Game when there is nothing to resume.
struct PrimaryButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled
    var minHeight: CGFloat = 56

    func makeBody(configuration: Configuration) -> some View {
        let fill: Color = !isEnabled ? Palette.disabledBackground.color
            : configuration.isPressed ? Palette.primaryPressed.color : Palette.primary.color
        return configuration.label
            .font(SudokuType.button)
            .multilineTextAlignment(.center)
            .foregroundColor(isEnabled ? Palette.onPrimary.color : Palette.disabledText.color)
            .padding(.horizontal, Space.s5)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: minHeight)
            .background(RoundedRectangle(cornerRadius: Radius.button).fill(fill))
            .contentShape(RoundedRectangle(cornerRadius: Radius.button))
            .scaleEffect(configuration.isPressed ? 0.98 : 1)
    }
}

/// Filled with `tonal`, same shape as primary: New Game next to Resume, and
/// the result sheets' other actions.
struct SecondaryButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled

    func makeBody(configuration: Configuration) -> some View {
        let shape = RoundedRectangle(cornerRadius: Radius.button)
        return configuration.label
            .font(SudokuType.button)
            .multilineTextAlignment(.center)
            .foregroundColor(isEnabled ? Palette.primary.color : Palette.disabledText.color)
            .padding(.horizontal, Space.s5)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: 56)
            .background(shape.fill(isEnabled ? Palette.tonal.color : Palette.disabledBackground.color))
            .opacity(configuration.isPressed ? 0.85 : 1)
            .contentShape(shape)
            .scaleEffect(configuration.isPressed ? 0.98 : 1)
    }
}

/// Tonal: New Game on the game screen while playing.
struct TonalButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(SudokuType.button)
            .multilineTextAlignment(.center)
            .foregroundColor(isEnabled ? Palette.primary.color : Palette.disabledText.color)
            .padding(.horizontal, Space.s4)
            .padding(.vertical, Space.s3)
            .frame(maxWidth: .infinity, minHeight: 48)
            .background(Capsule().fill(isEnabled ? Palette.tonal.color : Palette.disabledBackground.color))
            .opacity(configuration.isPressed ? 0.85 : 1)
            .contentShape(Capsule())
    }
}

/// Notes, beside New Game while playing: outlined when off, filled and "Notes
/// on" when on. VoiceOver gets a switch named "Notes".
struct NotesButton: View {
    let on: Bool
    let onToggle: () -> Void

    var body: some View {
        Button(action: onToggle) {
            HStack(spacing: Space.s2) {
                Image(systemName: "pencil")
                    .font(.system(size: 18, weight: .semibold))
                Text(on ? "Notes on" : "Notes")
            }
        }
        .buttonStyle(NotesButtonStyle(on: on))
        .accessibilityRepresentation {
            Toggle("Notes", isOn: Binding(get: { on }, set: { _ in onToggle() }))
                .accessibilityIdentifier("notes")
        }
    }
}

private struct NotesButtonStyle: ButtonStyle {
    let on: Bool
    @Environment(\.isEnabled) private var isEnabled

    func makeBody(configuration: Configuration) -> some View {
        let text = !isEnabled ? Palette.disabledText : on ? Palette.onPrimary : Palette.primary
        let fill = isEnabled ? Palette.primary : Palette.disabledBackground
        let outline = isEnabled ? Palette.primary : Palette.disabledBorder
        return configuration.label
            .font(SudokuType.button)
            .multilineTextAlignment(.center)
            .foregroundColor(text.color)
            .padding(.horizontal, Space.s4)
            .padding(.vertical, Space.s3)
            .frame(maxWidth: .infinity, minHeight: 48)
            .background(Capsule().fill(on ? fill.color : Color.clear))
            .overlay(Capsule().strokeBorder(on ? Color.clear : outline.color, lineWidth: 1.5))
            .opacity(configuration.isPressed ? 0.85 : 1)
            .contentShape(Capsule())
    }
}

/// Text: Restart, Cancel, Home.
struct TextActionStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(SudokuType.button)
            .multilineTextAlignment(.center)
            .foregroundColor(isEnabled ? Palette.primary.color : Palette.disabledText.color)
            .padding(.horizontal, Space.s4)
            .padding(.vertical, Space.s3)
            .frame(maxWidth: .infinity, minHeight: 48)
            .background(Capsule().fill(configuration.isPressed ? Palette.tonal.color : Color.clear))
            .contentShape(Capsule())
    }
}
