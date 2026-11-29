import XCTest
@testable import Sudoku

final class ErrorFeedbackTests: XCTestCase {
    private func wrong(seq: UInt32, status: GameStatus = .playing, mistakes: UInt8 = 1) -> GameSnapshot {
        var s = snap(status: status, mistakes: mistakes)
        s.lastError = WrongEntry(index: 4, digit: 7)
        s.errorSeq = seq
        return s
    }

    func testNewWrongEntryGivesMistakeFeedback() {
        let fb = ErrorFeedback.react(to: wrong(seq: 1), handledSeq: 0)
        XCTAssertEqual(fb, .mistake(WrongEntry(index: 4, digit: 7)))
        XCTAssertEqual(fb.entry?.digit, 7)
    }

    func testThirdMistakeGivesGameOverFeedback() {
        let fb = ErrorFeedback.react(to: wrong(seq: 3, status: .lost, mistakes: 3), handledSeq: 2)
        XCTAssertEqual(fb, .gameOver(WrongEntry(index: 4, digit: 7)))
    }

    func testAlreadyHandledSequenceGivesNothing() {
        XCTAssertEqual(ErrorFeedback.react(to: wrong(seq: 2), handledSeq: 2), .none)
    }

    func testNoErrorGivesNothing() {
        XCTAssertEqual(ErrorFeedback.react(to: snap(), handledSeq: 0), .none)
        XCTAssertNil(ErrorFeedback.none.entry)
    }
}
