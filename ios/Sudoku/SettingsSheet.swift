import SwiftUI

/// app-shell "Privacy Policy Link": the hosted policy, the same URL as the store
/// listing. Safari fetches it, not the app.
enum PrivacyPolicy {
    static let url = URL(string: "https://mariamikv.github.io/sudoku-privacy-policy/")!
}

/// The theme choice in Settings (app-shell spec, "Theme Preference"). A UI
/// preference, not a game rule: stored with `@AppStorage`, apart from the save.
enum ThemePreference: String, CaseIterable {
    case system, light, dark

    static let storageKey = "theme"

    /// `nil` follows the device setting.
    var colorScheme: ColorScheme? {
        switch self {
        case .system: return nil
        case .light: return .light
        case .dark: return .dark
        }
    }

    var label: String {
        switch self {
        case .system: return "System"
        case .light: return "Light"
        case .dark: return "Dark"
        }
    }
}

/// app-shell "Settings Sheet": the theme (System / Light / Dark, a radio group
/// with a check mark on the choice), the play counts switch and a Privacy Policy
/// row. `sharingPlayCounts` is `nil` in builds without a counter address, which
/// have no switch. The theme applies at once. Close or a swipe down close the sheet.
struct SettingsSheet: View {
    @Binding var theme: ThemePreference
    let sharingPlayCounts: Bool?
    let onSharePlayCounts: (Bool) -> Void
    let onPrivacy: () -> Void
    let onClose: () -> Void

    @Environment(\.dynamicTypeSize) private var typeSize

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Space.s4) {
                HStack {
                    Text("Settings")
                        .font(SudokuType.sheetTitle)
                        .accessibilityAddTraits(.isHeader)
                    Spacer()
                    Button(action: onClose) {
                        Image(systemName: "xmark")
                            .font(.system(size: 13, weight: .bold))
                            .foregroundColor(Palette.textMuted.color)
                            .frame(width: 30, height: 30)
                            .background(Circle().fill(Palette.track.color))
                            .frame(width: 48, height: 48)
                    }
                    .accessibilityLabel("Close")
                    .accessibilityIdentifier("settings_close")
                }
                .padding(.leading, Space.s1)

                VStack(alignment: .leading, spacing: Space.s2) {
                    sectionLabel("Theme")
                    themeControl
                }

                if let sharingPlayCounts {
                    VStack(alignment: .leading, spacing: Space.s2) {
                        sectionLabel("Privacy")
                        playCountsSwitch(sharingPlayCounts)
                    }
                }

                VStack(alignment: .leading, spacing: Space.s2) {
                    sectionLabel("About")
                    privacyRow
                }
            }
            .padding(.horizontal, Space.s4)
            .padding(.top, Space.s6)
            .padding(.bottom, Space.s6)
        }
        .foregroundColor(Palette.textGiven.color)
        .background(Palette.surface.color.ignoresSafeArea())
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("settings_sheet")
    }

    private func sectionLabel(_ text: String) -> some View {
        Text(text)
            .font(SudokuType.label)
            .foregroundColor(Palette.textMuted.color)
            .padding(.horizontal, Space.s1)
    }

    /// Segmented radio group; the choice has a raised fill, a 1.5pt primary
    /// outline, a check mark and a semibold label (not colour alone). Stacks
    /// vertically at the accessibility text sizes.
    @ViewBuilder private var themeControl: some View {
        let options = ForEach(ThemePreference.allCases, id: \.self) { option in
            themeOption(option)
        }
        Group {
            if typeSize.isAccessibilitySize {
                VStack(spacing: Space.s1) { options }
            } else {
                HStack(spacing: Space.s1) { options }
            }
        }
        .padding(Space.s1)
        .background(RoundedRectangle(cornerRadius: 16).fill(Palette.track.color))
    }

    private func themeOption(_ option: ThemePreference) -> some View {
        let on = option == theme
        let shape = RoundedRectangle(cornerRadius: 12)
        return Button {
            theme = option
        } label: {
            HStack(spacing: 6) {
                if on {
                    Image(systemName: "checkmark").font(.system(size: 13, weight: .bold))
                }
                Text(option.label).font(SudokuType.inter(15, on ? .semibold : .medium, relativeTo: .subheadline))
            }
            .foregroundColor(on ? Palette.textGiven.color : Palette.textMuted.color)
            .frame(maxWidth: .infinity, minHeight: 44)
            .background(shape.fill(on ? Palette.surface.color : Color.clear))
            .overlay(shape.strokeBorder(on ? Palette.primary.color : Color.clear, lineWidth: 1.5))
            .contentShape(shape)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(option.label)
        .accessibilityAddTraits(on ? [.isSelected] : [])
        .accessibilityIdentifier("theme_\(option.rawValue)")
    }

    /// The play counts choice: the whole card is one switch, read out with its
    /// explanation. The system switch only shows the state; the card takes the taps.
    private func playCountsSwitch(_ on: Bool) -> some View {
        let shape = RoundedRectangle(cornerRadius: 16)
        return Button {
            onSharePlayCounts(!on)
        } label: {
            HStack(spacing: Space.s3) {
                VStack(alignment: .leading, spacing: Space.s1) {
                    Text("Share anonymous play counts")
                        .font(SudokuType.inter(17, .medium, relativeTo: .body))
                    Text("Sends the level, your mistakes, how each game goes and the app version. "
                        + "No name, no device ID, no moves.")
                        .font(SudokuType.inter(15, .regular, relativeTo: .subheadline))
                        .foregroundColor(Palette.textMuted.color)
                }
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                Toggle("", isOn: .constant(on))
                    .labelsHidden()
                    .tint(Palette.primary.color)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
            }
            .padding(.leading, Space.s4)
            .padding(.trailing, Space.s3)
            .padding(.vertical, Space.s3)
            .frame(maxWidth: .infinity, minHeight: 56)
            .background(shape.fill(Palette.raised.color))
            .overlay(shape.strokeBorder(Palette.rule.color, lineWidth: 1))
            .contentShape(shape)
        }
        .buttonStyle(.plain)
        .accessibilityValue(on ? "On" : "Off")
        .accessibilityInputLabels(["Share anonymous play counts"]) // Voice Control: without the explanation
        .modifier(SwitchTrait())
        .accessibilityIdentifier("play_counts")
    }

    private var privacyRow: some View {
        let shape = RoundedRectangle(cornerRadius: 16)
        return Button(action: onPrivacy) {
            HStack(spacing: Space.s3) {
                Image(systemName: "shield")
                    .font(.system(size: 18))
                    .foregroundColor(Palette.textMuted.color)
                Text("Privacy Policy")
                    .font(SudokuType.inter(17, .medium, relativeTo: .body))
                    .frame(maxWidth: .infinity, alignment: .leading)
                Image(systemName: "chevron.forward")
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundColor(Palette.textMuted.color)
            }
            .padding(.leading, Space.s4)
            .padding(.trailing, Space.s3)
            .padding(.vertical, Space.s3)
            .frame(maxWidth: .infinity, minHeight: 56)
            .background(shape.fill(Palette.raised.color))
            .overlay(shape.strokeBorder(Palette.rule.color, lineWidth: 1))
            .contentShape(shape)
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("privacy")
    }
}

/// VoiceOver says "switch button" where iOS has a trait for it (17 and later);
/// before that it says "button", with On or Off.
private struct SwitchTrait: ViewModifier {
    func body(content: Content) -> some View {
        if #available(iOS 17.0, *) {
            content.accessibilityAddTraits(.isToggle)
        } else {
            content
        }
    }
}
