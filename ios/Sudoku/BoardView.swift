import SwiftUI

/// The 9x9 board (game-screen spec, "Board Rendering"). Every state has a cue
/// besides colour: selection = fill + inset outline; peers = tint; same digit
/// = a round pill; wrong = error colour + underline bar + hatching. Notes sit
/// in a fixed 3x3 grid in an empty cell ("Notes on the Board"). Never mirrored
/// in right-to-left layouts. Digits and notes keep their size at any text
/// size; a long press shows them in the Large Content Viewer.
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
                NotesLayer(snapshot: snapshot, edge: Self.thick, cell: cell)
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
        .accessibilityLabel(look.spokenLabel(row: row, col: col))
        .accessibilityAddTraits(look.selected ? .isSelected : [])
        .accessibilityShowsLargeContentViewer {
            Text(verbatim: look.largeContent)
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
}

/// Every cell's notes, drawn over the cells in one canvas: 1, 2, 3 in the top
/// row of a cell to 7, 8, 9 in the bottom row.
private struct NotesLayer: View {
    let snapshot: GameSnapshot
    let edge: CGFloat
    let cell: CGFloat

    /// Keeps notes clear of the selection outline and the grid lines.
    private static let inset: CGFloat = 3

    var body: some View {
        Canvas { context, _ in
            let plain = (1...9).map { context.resolve(digit($0, .regular)) }
            let matching = (1...9).map { context.resolve(digit($0, .semibold)) }
            let place = (cell - Self.inset * 2) / 3
            for i in 0..<81 {
                let look = snapshot.cellLook(i)
                let x = edge + cell * CGFloat(i % 9) + Self.inset
                let y = edge + cell * CGFloat(i / 9) + Self.inset
                for d in look.notes {
                    let spot = CGRect(
                        x: x + place * CGFloat((d - 1) % 3),
                        y: y + place * CGFloat((d - 1) / 3),
                        width: place,
                        height: place
                    )
                    let highlighted = d == look.highlightedNote
                    if highlighted {
                        context.fill(Path(ellipseIn: spot), with: .color(Palette.sameDigit.color))
                    }
                    context.draw((highlighted ? matching : plain)[d - 1], at: CGPoint(x: spot.midX, y: spot.midY))
                }
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private func digit(_ d: Int, _ weight: SudokuFonts.Weight) -> Text {
        Text(verbatim: "\(d)")
            .font(SudokuType.digit(size: cell * 0.3, weight: weight))
            .foregroundColor(Palette.textEntry.color)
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
