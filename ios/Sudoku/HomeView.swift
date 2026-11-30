import SwiftUI

/// Home (app-shell spec): the mark and wordmark, then Resume + New Game while
/// a game is in progress, otherwise only New Game. `offer` is `nil` while the
/// save is being opened.
struct HomeView: View {
    let offer: HomeOffer?
    let onResume: () -> Void
    let onNewGame: () -> Void
    let onSettings: (() -> Void)?

    var body: some View {
        GeometryReader { geo in
            ScrollView {
                VStack(spacing: 0) {
                    HStack {
                        Spacer()
                        if let onSettings {
                            Button(action: onSettings) {
                                Image(systemName: "gearshape")
                                    .font(.system(size: 22, weight: .regular))
                                    .frame(width: 48, height: 48)
                            }
                            .foregroundColor(Palette.textGiven.color)
                            .accessibilityLabel("Settings")
                            .accessibilityIdentifier("settings")
                        }
                    }
                    .frame(minHeight: 48)

                    Spacer(minLength: Space.s7)
                    VStack(spacing: 18) {
                        AppMark().frame(width: 88, height: 88)
                        Text("Sudoku")
                            .font(SudokuType.wordmark)
                            .tracking(-0.88)
                            .accessibilityAddTraits(.isHeader)
                    }
                    Spacer(minLength: Space.s7)

                    buttons.frame(maxWidth: 480)
                }
                .padding(.horizontal, Space.s5)
                .padding(.vertical, Space.s4)
                .frame(maxWidth: .infinity, minHeight: geo.size.height)
            }
        }
        .foregroundColor(Palette.textGiven.color)
        .background(Palette.background.color.ignoresSafeArea())
    }

    @ViewBuilder private var buttons: some View {
        VStack(spacing: Space.s3) {
            switch offer {
            case let .resume(level, filled):
                Button(action: onResume) {
                    VStack(spacing: 2) {
                        Text("Resume")
                        Text("\(level.label) · \(filled) of 81 filled").font(SudokuType.secondary)
                    }
                }
                .buttonStyle(PrimaryButtonStyle(minHeight: 64))
                .accessibilityLabel("Resume \(level.label) game, \(filled) of 81 cells filled")
                .accessibilityIdentifier("home_resume")
                Button("New Game", action: onNewGame)
                    .buttonStyle(SecondaryButtonStyle())
                    .accessibilityIdentifier("home_new_game")
            case .newGameOnly:
                Button("New Game", action: onNewGame)
                    .buttonStyle(PrimaryButtonStyle())
                    .accessibilityIdentifier("home_new_game")
            case nil:
                Color.clear.frame(height: 56)
            }
        }
    }
}
