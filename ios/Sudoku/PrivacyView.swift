import SwiftUI

/// app-shell "Privacy Policy Screen": the app collects nothing, makes no
/// network requests, and keeps only the game save and the theme choice on the
/// device. Effective date and contact address are final (task 6.3).
struct PrivacyView: View {
    let onBack: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Button(action: onBack) {
                HStack(spacing: Space.s1) {
                    Image(systemName: "chevron.backward").font(.system(size: 18, weight: .semibold))
                    Text("Home").font(SudokuType.body)
                }
                .frame(minHeight: 48)
            }
            .foregroundColor(Palette.textGiven.color)
            .padding(.horizontal, Space.s4)
            .accessibilityIdentifier("back")

            ScrollView {
                VStack(alignment: .leading, spacing: Space.s3) {
                    Text("Privacy Policy")
                        .font(SudokuType.screenTitle)
                        .accessibilityAddTraits(.isHeader)
                    Text("Effective 2026.12.01")
                        .font(SudokuType.secondary)
                        .foregroundColor(Palette.textMuted.color)
                    Text("Sudoku collects no data. It works fully offline and keeps your progress only on this device.")
                        .font(SudokuType.body)
                    section(
                        "What we collect",
                        "Nothing. There are no accounts, ads, analytics, crash reporters or third-party services. The app never asks for network access."
                    )
                    section(
                        "What stays on your device",
                        "Your current game and your theme choice are saved in the app’s private storage so you can pick up where you left off. Deleting the app removes them."
                    )
                    section("Contact", "Questions: mariamikvant@gmail.com")
                }
                .frame(maxWidth: 680, alignment: .leading)
                .padding(.horizontal, Space.s5)
                .padding(.vertical, Space.s2)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .foregroundColor(Palette.textGiven.color)
        .background(Palette.background.color.ignoresSafeArea())
        .navigationBarBackButtonHidden(true)
        .toolbar(.hidden, for: .navigationBar)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("privacy_screen")
    }

    private func section(_ title: String, _ text: String) -> some View {
        VStack(alignment: .leading, spacing: Space.s2) {
            Text(title)
                .font(SudokuType.inter(18, .semibold, relativeTo: .headline))
                .padding(.top, Space.s3)
                .accessibilityAddTraits(.isHeader)
            Text(text).font(SudokuType.body)
        }
    }
}
