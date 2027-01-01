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
    /// The player's notes, in order. Empty for a cell that shows a digit.
    let notes: [Int]
    /// The note equal to the selected cell's (not wrong) digit: drawn with a pill.
    let highlightedNote: Int?

    /// What VoiceOver reads, for example "Row 3, column 5, empty, notes 2, 4, 7".
    func spokenLabel(row: Int, col: Int) -> String {
        let place = "Row \(row + 1), column \(col + 1)"
        let base: String
        switch kind {
        case .empty where !notes.isEmpty:
            let list = notes.map(String.init).joined(separator: ", ")
            base = "\(place), empty, \(notes.count == 1 ? "note" : "notes") \(list)"
        case .empty: base = "\(place), empty"
        case .given: base = "\(place), \(digit), given"
        case .entry: base = "\(place), \(digit)"
        case .wrong: base = "\(place), \(digit), incorrect"
        }
        return selected ? "\(base), selected" : base
    }

    /// What the Large Content Viewer shows: the digit, or the notes ("2 4 7").
    var largeContent: String {
        digit != 0 ? "\(digit)" : notes.map(String.init).joined(separator: " ")
    }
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
        // Bit d - 1 stands for digit d.
        let mask: UInt16 = notes[i]
        let noted = (1...9).filter { mask & (UInt16(1) << UInt16($0 - 1)) != 0 }
        return CellLook(
            kind: kind,
            digit: digit,
            selected: i == sel,
            peer: sel.map { i != $0 && isPeer(i, $0) } ?? false,
            sameDigit: highlight != 0 && i != sel && digit == highlight && (kind == .given || kind == .entry),
            notes: noted,
            highlightedNote: noted.first { $0 == highlight }
        )
    }
}

/// What VoiceOver says when the player writes a note in the selected cell,
/// takes one out, or erases several. `nil` when a digit hid or showed the notes, and when only
/// other cells changed (tidying).
func noteAnnouncement(from before: GameSnapshot, to after: GameSnapshot) -> String? {
    guard let selected = after.selected, selected == before.selected else { return nil }
    let i = Int(selected)
    guard before.cells[i] == 0, after.cells[i] == 0 else { return nil }
    let now: UInt16 = after.notes[i]
    let changed: UInt16 = before.notes[i] ^ now
    if changed.nonzeroBitCount > 1 { return now == 0 ? "Notes cleared" : nil }
    guard changed != 0 else { return nil }
    let digit = changed.trailingZeroBitCount + 1
    return now & changed != 0 ? "Note \(digit) added" : "Note \(digit) removed"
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
