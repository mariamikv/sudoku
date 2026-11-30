import SwiftUI

/// The 9x9 board (game-screen spec, "Board Rendering"). Every state has a cue
/// besides colour: selection = fill + inset outline; peers = tint; same digit
/// = a round pill; wrong = error colour + underline bar + hatching. Never
/// mirrored in right-to-left layouts. Digits keep their size at any text size;
/// a long press shows them in the Large Content Viewer.
struct BoardView: View {
    let snapshot: GameSnapshot
    let enabled: Bool
    let onSelect: (Int) -> Void
    /// The cell to shake after a wrong entry, and its offset in points.
    var shakeCell: Int?
    var shakeOffset: CGFloat = 0

    private static let thick: CGFloat = 2.5
    private static let thin: CGFloat = 1

    var body: some View {
        GeometryReader { geo in
            let side = min(geo.size.width, geo.size.height)
            let inner = side - Self.thick * 2
            let cell = inner / 9
            ZStack(alignment: .topLeading) {
                VStack(spacing: 0) {
                    ForEach(0..<9, id: \.self) { r in
                        HStack(spacing: 0) {
                            ForEach(0..<9, id: \.self) { c in
                                cellView(r * 9 + c, row: r, col: c, size: cell)
                            }
                        }
                    }
                }
                .padding(Self.thick)
                GridLines(side: side, edge: Self.thick)
            }
            .frame(width: side, height: side)
            .background(Palette.surface.color)
            .clipShape(RoundedRectangle(cornerRadius: Radius.board))
            .overlay(
                RoundedRectangle(cornerRadius: Radius.board)
                    .strokeBorder(Palette.boardLineThick.color, lineWidth: Self.thick)
            )
        }
        .aspectRatio(1, contentMode: .fit)
        .environment(\.layoutDirection, .leftToRight)
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Sudoku board, 9 by 9")
        .accessibilityIdentifier("board")
    }

    private func cellView(_ i: Int, row: Int, col: Int, size: CGFloat) -> some View {
        let look = snapshot.cellLook(i)
        let fill: Color = look.selected ? Palette.selection.color
            : look.peer ? Palette.peer.color : Color.clear
        return Button {
            if enabled { onSelect(i) }
        } label: {
            ZStack {
                fill
                if look.kind == .wrong { Hatch() }
                if look.digit != 0 {
                    Text(verbatim: "\(look.digit)")
                        .font(SudokuType.digit(size: size * 0.6, weight: weight(look.kind)))
                        .foregroundColor(color(look.kind))
                        .frame(width: size * 0.78, height: size * 0.78)
                        .background(Circle().fill(look.sameDigit ? Palette.sameDigit.color : Color.clear))
                        .offset(x: i == shakeCell ? shakeOffset : 0)
                }
                if look.kind == .wrong {
                    VStack {
                        Spacer()
                        RoundedRectangle(cornerRadius: 2)
                            .fill(Palette.error.color)
                            .frame(width: size * 0.44, height: 2.5)
                            .padding(.bottom, size * 0.14)
                    }
                }
                if look.selected {
                    Rectangle().strokeBorder(Palette.primary.color, lineWidth: 2.5)
                }
            }
            .frame(width: size, height: size)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        // Not .disabled: that would dim the finished board; the board just ignores taps.
        .allowsHitTesting(enabled)
        .accessibilityIdentifier("cell_\(i)")
        .accessibilityLabel(label(look, row: row, col: col))
        .accessibilityAddTraits(look.selected ? .isSelected : [])
        .accessibilityShowsLargeContentViewer {
            Text(verbatim: look.digit == 0 ? "" : "\(look.digit)")
        }
    }

    private func weight(_ kind: CellKind) -> SudokuFonts.Weight {
        switch kind {
        case .given: return .bold
        case .wrong: return .medium
        case .entry, .empty: return .regular
        }
    }

    private func color(_ kind: CellKind) -> Color {
        switch kind {
        case .given: return Palette.textGiven.color
        case .wrong: return Palette.error.color
        case .entry, .empty: return Palette.textEntry.color
        }
    }

    private func label(_ look: CellLook, row: Int, col: Int) -> String {
        let place = "Row \(row + 1), column \(col + 1)"
        let base: String
        switch look.kind {
        case .empty: base = "\(place), empty"
        case .given: base = "\(place), \(look.digit), given"
        case .entry: base = "\(place), \(look.digit)"
        case .wrong: base = "\(place), \(look.digit), incorrect"
        }
        return look.selected ? "\(base), selected" : base
    }
}

/// Diagonal hatching (135°) at about 19 % of the error colour.
private struct Hatch: View {
    var body: some View {
        Canvas { context, size in
            var path = Path()
            var x = -size.height
            while x < size.width {
                path.move(to: CGPoint(x: x, y: size.height))
                path.addLine(to: CGPoint(x: x + size.height, y: 0))
                x += 5
            }
            context.stroke(path, with: .color(Palette.error.color.opacity(0.19)), lineWidth: 1.5)
        }
        .clipped()
        .accessibilityHidden(true)
    }
}

private struct GridLines: View {
    let side: CGFloat
    let edge: CGFloat

    var body: some View {
        Canvas { context, size in
            let step = (size.width - edge * 2) / 9
            for k in 1..<9 {
                let box = k % 3 == 0
                let p = edge + step * CGFloat(k)
                var path = Path()
                path.move(to: CGPoint(x: p, y: 0))
                path.addLine(to: CGPoint(x: p, y: size.height))
                path.move(to: CGPoint(x: 0, y: p))
                path.addLine(to: CGPoint(x: size.width, y: p))
                context.stroke(
                    path,
                    with: .color(box ? Palette.boardLineThick.color : Palette.boardLineThin.color),
                    lineWidth: box ? 2.5 : 1
                )
            }
        }
        .frame(width: side, height: side)
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}
