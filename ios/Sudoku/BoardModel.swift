import Foundation

/// What a cell holds, as the core reports it.
enum CellKind: Equatable {
    case empty, given, entry, wrong
}

/// Everything the board needs to draw one cell (game-screen spec, "Board Rendering").
struct CellLook: Equatable {
    let kind: CellKind
    /// 1–9, or 0 when empty.
    let digit: Int
    let selected: Bool
    /// In the selected cell's row, column or box.
    let peer: Bool
    /// A given or correct digit equal to the selected cell's (not wrong) digit: drawn with a pill.
    let sameDigit: Bool
}

extension GameSnapshot {
    /// Presentation only: which cells to tint. Every rule (what is wrong, what counts) is the core's.
    func cellLook(_ i: Int) -> CellLook {
        let digit = Int(cells[i])
        let kind: CellKind
        if digit == 0 {
            kind = .empty
        } else if givens[i] {
            kind = .given
        } else if wrong[i] {
            kind = .wrong
        } else {
            kind = .entry
        }
        let sel = selected.map(Int.init)
        var highlight = 0
        if let sel, !wrong[sel] { highlight = Int(cells[sel]) }
        return CellLook(
            kind: kind,
            digit: digit,
            selected: i == sel,
            peer: sel.map { i != $0 && isPeer(i, $0) } ?? false,
            sameDigit: highlight != 0 && i != sel && digit == highlight && (kind == .given || kind == .entry)
        )
    }
}

/// The cell an arrow key moves to: one step, stopping at the edges. Nothing selected starts top-left.
func moveSelection(_ current: Int?, dRow: Int, dCol: Int) -> Int {
    guard let current else { return 0 }
    let row = min(max(current / 9 + dRow, 0), 8)
    let col = min(max(current % 9 + dCol, 0), 8)
    return row * 9 + col
}

func isPeer(_ a: Int, _ b: Int) -> Bool {
    let (ra, ca, rb, cb) = (a / 9, a % 9, b / 9, b % 9)
    return ra == rb || ca == cb || (ra / 3 == rb / 3 && ca / 3 == cb / 3)
}
