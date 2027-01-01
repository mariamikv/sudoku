import XCTest

/// add-notes: the Notes button, writing, tidying and erasing notes, and
/// Restart from Home, with the real game.
final class NotesTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testWriteTidyAndEraseNotes() throws {
        var app = XCUIApplication.launchFresh()
        let board = app.readBoard()
        var solution = board
        XCTAssertTrue(XCUIApplication.solve(&solution))
        // Two empty cells in one row, each with its own digit to note in the other.
        func emptyCells(inRow r: Int) -> [Int] {
            (r * 9..<r * 9 + 9).filter { board[$0] == 0 }
        }
        let row = try XCTUnwrap((0..<9).first { emptyCells(inRow: $0).count > 1 })
        let empty = emptyCells(inRow: row)
        let (a, b) = (empty[0], empty[1])
        let (own, other) = (solution[a], solution[b])

        XCTAssertEqual(app.notes.label, "Notes")
        XCTAssertFalse(app.notesAreOn, app.notes.debugDescription)
        app.cell(a).tap()
        app.notes.tap()
        app.digit(own).tap()
        app.digit(other).tap()
        let both = [own, other].sorted().map(String.init).joined(separator: ", ")
        app.waitUntil { app.cell(a).label.hasSuffix("empty, notes \(both), selected") }
        XCTAssertTrue(app.notesAreOn, app.notes.debugDescription)
        XCTAssertEqual(app.digit(own).label, "Note \(own)")
        XCTAssertEqual(app.mistakesText, "Mistakes: 0 of 3")

        // Closed and opened again: the notes and the mode are still there.
        app.terminate()
        app = XCUIApplication.relaunchAndResume()
        XCTAssertTrue(app.cell(a).label.hasSuffix("empty, notes \(both)"), app.cell(a).label)
        XCTAssertTrue(app.notesAreOn)

        // Back to digits: the correct digit in b leaves only a's own note.
        app.notes.tap()
        app.waitUntil { app.digit(other).label.hasPrefix("Enter \(other), ") }
        XCTAssertFalse(app.notesAreOn)
        app.cell(b).tap()
        app.digit(other).tap()
        app.waitUntil { app.cell(a).label.hasSuffix("empty, note \(own)") }

        app.cell(a).tap()
        app.buttons["erase"].tap()
        app.waitUntil { app.cell(a).label.hasSuffix("empty, selected") }
        XCTAssertEqual(app.mistakesText, "Mistakes: 0 of 3")
    }

    /// "Restart from Home": New Game on Home → Restart this puzzle → the game, reset.
    func testRestartFromHomeOpensTheGame() {
        let app = XCUIApplication.launchFresh()
        let board = app.boardLabels()
        app.makeOneMistake()
        app.buttons["back"].tap()
        XCTAssertTrue(app.buttons["home_new_game"].waitForExistence(timeout: XCUIApplication.timeout))

        app.buttons["home_new_game"].tap()
        app.pickLevel("restart")
        XCTAssertTrue(app.cell(0).waitForExistence(timeout: XCUIApplication.timeout))
        app.waitUntil { app.mistakesText == "Mistakes: 0 of 3" }
        XCTAssertEqual(app.boardLabels(), board)
    }
}
