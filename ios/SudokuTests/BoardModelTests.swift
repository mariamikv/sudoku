import XCTest
@testable import Sudoku

/// game-screen spec, "Board Rendering": what each cell shows, from the snapshot alone.
final class BoardModelTests: XCTestCase {

    /// Cell 0 given 7, cell 1 correct 7, cell 2 wrong 7, cell 10 given 3, cell 80 correct 7.
    private func board(selected: UInt8?) -> GameSnapshot {
        var s = snap(selected: selected)
        var cells = Data(count: 81)
        cells[0] = 7; cells[1] = 7; cells[2] = 7; cells[10] = 3; cells[80] = 7
        s.cells = cells
        s.givens = (0..<81).map { $0 == 0 || $0 == 10 }
        s.wrong = (0..<81).map { $0 == 2 }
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

    func testArrowKeysMoveTheSelectionAndStopAtTheEdges() {
        XCTAssertEqual(moveSelection(nil, dRow: 0, dCol: 1), 0)
        XCTAssertEqual(moveSelection(40, dRow: 0, dCol: 1), 41)
        XCTAssertEqual(moveSelection(40, dRow: -1, dCol: 0), 31)
        XCTAssertEqual(moveSelection(8, dRow: 0, dCol: 1), 8)
        XCTAssertEqual(moveSelection(72, dRow: 1, dCol: 0), 72)
    }
}
