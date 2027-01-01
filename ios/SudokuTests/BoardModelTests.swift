import XCTest
@testable import Sudoku

/// game-screen spec, "Board Rendering": what each cell shows, from the snapshot alone.
final class BoardModelTests: XCTestCase {

    /// Cell 0 given 7, cell 1 correct 7, cell 2 wrong 7, cell 10 given 3, cell 80 correct 7.
    private func board(selected: UInt8?, notes: [Int: [Int]] = [:]) -> GameSnapshot {
        var s = snap(selected: selected)
        var cells = Data(count: 81)
        cells[0] = 7; cells[1] = 7; cells[2] = 7; cells[10] = 3; cells[80] = 7
        s.cells = cells
        s.givens = (0..<81).map { $0 == 0 || $0 == 10 }
        s.wrong = (0..<81).map { $0 == 2 }
        s.notes = (0..<81).map { i in (notes[i] ?? []).reduce(UInt16(0)) { $0 | UInt16(1) << UInt16($1 - 1) } }
        return s
    }

    func testKinds() {
        let s = board(selected: nil)
        XCTAssertEqual(s.cellLook(0).kind, .given)
        XCTAssertEqual(s.cellLook(1).kind, .entry)
        XCTAssertEqual(s.cellLook(2).kind, .wrong)
        XCTAssertEqual(s.cellLook(3).kind, .empty)
        XCTAssertEqual(s.cellLook(2).digit, 7)
    }

    func testSelectionPeersAndSameDigit() {
        let s = board(selected: 0)
        XCTAssertTrue(s.cellLook(0).selected)
        XCTAssertFalse(s.cellLook(0).sameDigit)
        XCTAssertTrue(s.cellLook(1).peer)
        XCTAssertTrue(s.cellLook(10).peer)
        XCTAssertTrue(s.cellLook(72).peer)
        XCTAssertFalse(s.cellLook(40).peer)
        XCTAssertTrue(s.cellLook(1).sameDigit)
        XCTAssertTrue(s.cellLook(80).sameDigit)
        XCTAssertFalse(s.cellLook(2).sameDigit, "wrong digits get no pill")
    }

    func testAWrongSelectedDigitHighlightsNothing() {
        let s = board(selected: 2)
        XCTAssertFalse(s.cellLook(0).sameDigit)
        XCTAssertFalse(s.cellLook(80).sameDigit)
    }

    // MARK: add-notes: "Notes on the Board" and "Notes and Screen Readers"

    func testNotesAreListedInOrder() {
        let s = board(selected: nil, notes: [3: [7, 2, 4], 4: [1, 9]])
        XCTAssertEqual(s.cellLook(3).notes, [2, 4, 7])
        XCTAssertEqual(s.cellLook(4).notes, [1, 9])
        XCTAssertEqual(s.cellLook(5).notes, [])
    }

    func testMatchingNotesAreHighlighted() {
        for selected: UInt8 in [0, 1] { // a given 7, a correct 7
            let s = board(selected: selected, notes: [3: [2, 7], 40: [7], 41: [3]])
            XCTAssertEqual(s.cellLook(3).highlightedNote, 7)
            XCTAssertEqual(s.cellLook(40).highlightedNote, 7, "anywhere on the board")
            XCTAssertNil(s.cellLook(41).highlightedNote, "other notes stay plain")
        }
    }

    func testNoNoteIsHighlightedFromAnEmptyOrWrongCellOrWithoutASelection() {
        let selections: [UInt8?] = [nil, 3, 5, 2] // none, empty with notes, empty, a wrong 7
        for selected in selections {
            let s = board(selected: selected, notes: [3: [2, 7], 40: [7]])
            XCTAssertNil(s.cellLook(3).highlightedNote)
            XCTAssertNil(s.cellLook(40).highlightedNote)
        }
    }

    func testCellsReadTheirNotes() {
        let s = board(selected: 24, notes: [22: [2, 4, 7], 24: [9]])
        XCTAssertEqual(s.cellLook(22).spokenLabel(row: 2, col: 4), "Row 3, column 5, empty, notes 2, 4, 7")
        XCTAssertEqual(s.cellLook(23).spokenLabel(row: 2, col: 5), "Row 3, column 6, empty")
        XCTAssertEqual(s.cellLook(24).spokenLabel(row: 2, col: 6), "Row 3, column 7, empty, note 9, selected")
        XCTAssertEqual(s.cellLook(0).spokenLabel(row: 0, col: 0), "Row 1, column 1, 7, given")
        XCTAssertEqual(s.cellLook(2).spokenLabel(row: 0, col: 2), "Row 1, column 3, 7, incorrect")
    }

    func testTheLargeContentViewerShowsTheDigitOrTheNotes() {
        let s = board(selected: nil, notes: [22: [2, 4, 7]])
        XCTAssertEqual(s.cellLook(0).largeContent, "7")
        XCTAssertEqual(s.cellLook(22).largeContent, "2 4 7")
        XCTAssertEqual(s.cellLook(23).largeContent, "")
    }

    func testANoteAddedToOrRemovedFromTheSelectedCellIsAnnounced() {
        let without = board(selected: 3, notes: [3: [2]])
        let with = board(selected: 3, notes: [3: [2, 4]])
        XCTAssertEqual(noteAnnouncement(from: without, to: with), "Note 4 added")
        XCTAssertEqual(noteAnnouncement(from: with, to: without), "Note 4 removed")
    }

    func testErasingSeveralNotesIsAnnouncedOnce() {
        let with = board(selected: 3, notes: [3: [2, 4, 7]])
        XCTAssertEqual(noteAnnouncement(from: with, to: board(selected: 3)), "Notes cleared")
    }

    func testNothingIsAnnouncedWhenNoNoteWasWritten() {
        let before = board(selected: 3, notes: [3: [4], 4: [4]])
        XCTAssertNil(noteAnnouncement(from: before, to: before), "nothing changed")
        XCTAssertNil(noteAnnouncement(from: before, to: board(selected: 5, notes: [3: [4]])), "another cell selected")
        XCTAssertNil(noteAnnouncement(from: before, to: board(selected: 3, notes: [3: [4]])), "notes tidied elsewhere")

        // A wrong digit hides the one note, and Erase shows it again.
        var hidden = board(selected: 3)
        hidden.cells[3] = 5
        XCTAssertNil(noteAnnouncement(from: before, to: hidden), "hidden by a digit")
        XCTAssertNil(noteAnnouncement(from: hidden, to: before), "shown again by Erase")
    }

    func testArrowKeysMoveTheSelectionAndStopAtTheEdges() {
        XCTAssertEqual(moveSelection(nil, dRow: 0, dCol: 1), 0)
        XCTAssertEqual(moveSelection(40, dRow: 0, dCol: 1), 41)
        XCTAssertEqual(moveSelection(40, dRow: -1, dCol: 0), 31)
        XCTAssertEqual(moveSelection(8, dRow: 0, dCol: 1), 8)
        XCTAssertEqual(moveSelection(72, dRow: 1, dCol: 0), 72)
    }
}
