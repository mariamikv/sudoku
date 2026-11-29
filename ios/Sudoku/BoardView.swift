import SwiftUI

/// The 9x9 board. Highlights the selected cell, its row, column and box, and
/// every cell holding the same digit. A wrong entry (`flash`) shows in red.
struct BoardView: View {
    let snapshot: GameSnapshot
    let flash: WrongEntry?
    let enabled: Bool
    let onSelect: (Int) -> Void

    var body: some View {
        GeometryReader { geo in
            let side = min(geo.size.width, geo.size.height)
            let cell = side / 9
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
                GridLines(side: side)
            }
            .frame(width: side, height: side)
            .overlay(Rectangle().stroke(Color.primary, lineWidth: 2))
        }
        .aspectRatio(1, contentMode: .fit)
    }

    private func cellView(_ i: Int, row: Int, col: Int, size: CGFloat) -> some View {
        let value = Int(snapshot.cells[i])
        let given = snapshot.givens[i]
        let selected = snapshot.selected.map(Int.init)
        let selectedValue = selected.map { Int(snapshot.cells[$0]) } ?? 0
        let isFlash = flash.map { Int($0.index) == i } ?? false

        let background: Color
        if isFlash {
            background = Color.red.opacity(0.18)
        } else if i == selected {
            background = Color.accentColor.opacity(0.35)
        } else if value != 0 && value == selectedValue {
            background = Color.accentColor.opacity(0.18)
        } else if let s = selected, isPeer(i, s) {
            background = Color.secondary.opacity(0.12)
        } else {
            background = .clear
        }

        return Button {
            onSelect(i)
        } label: {
            ZStack {
                background
                if isFlash, let flash {
                    Text("\(flash.digit)")
                        .font(.system(size: size * 0.55, weight: .medium))
                        .foregroundColor(.red)
                } else if value != 0 {
                    Text("\(value)")
                        .font(.system(size: size * 0.55, weight: given ? .bold : .regular))
                        .foregroundColor(given ? .primary : .accentColor)
                }
            }
            .frame(width: size, height: size)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(!enabled)
        .accessibilityIdentifier("cell_\(i)")
        .accessibilityLabel(cellLabel(row: row, col: col, value: value, given: given))
        .accessibilityAddTraits(i == selected ? .isSelected : [])
    }

    private func cellLabel(row: Int, col: Int, value: Int, given: Bool) -> String {
        let place = "Row \(row + 1), column \(col + 1)"
        if value == 0 { return "\(place), empty" }
        return given ? "\(place), \(value), given" : "\(place), \(value)"
    }
}

private struct GridLines: View {
    let side: CGFloat

    var body: some View {
        Canvas { context, size in
            let step = size.width / 9
            for k in 1..<9 {
                let boxEdge = k % 3 == 0
                let p = step * CGFloat(k)
                var path = Path()
                path.move(to: CGPoint(x: p, y: 0))
                path.addLine(to: CGPoint(x: p, y: size.height))
                path.move(to: CGPoint(x: 0, y: p))
                path.addLine(to: CGPoint(x: size.width, y: p))
                context.stroke(
                    path,
                    with: .color(boxEdge ? .primary : .secondary.opacity(0.4)),
                    lineWidth: boxEdge ? 2 : 1
                )
            }
        }
        .frame(width: side, height: side)
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}

private func isPeer(_ a: Int, _ b: Int) -> Bool {
    let (ra, ca, rb, cb) = (a / 9, a % 9, b / 9, b % 9)
    return ra == rb || ca == cb || (ra / 3 == rb / 3 && ca / 3 == cb / 3)
}
