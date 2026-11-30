import XCTest

/// MVP task 7.8: Restart mid-game, the win popup, and restoring the game
/// after the app is closed and reopened.
final class FlowTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testRestartMidGameResetsTheSamePuzzle() {
        let app = XCUIApplication.launchFresh()
        let givens = app.givenLabels()
        app.makeOneMistake()
        XCTAssertEqual(app.mistakesText, "Mistakes: 1/3")

        app.buttons["restart"].tap()
        app.waitUntil { app.mistakesText == "Mistakes: 0/3" }
        XCTAssertEqual(app.givenLabels(), givens, "Restart keeps the same puzzle")
    }

    func testSolvingTheBoardShowsTheWinPopup() {
        let app = XCUIApplication.launchFresh()
        app.solveBoard()

        let alert = app.alerts["Puzzle solved!"]
        XCTAssertTrue(alert.waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(alert.buttons["New Game"].exists)
        XCTAssertFalse(alert.buttons["Restart"].exists, "no Restart once solved")
        screenshot(app, "won")

        alert.buttons["New Game"].firstMatch.tap()
        XCTAssertTrue(app.buttons["level_medium"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["level_medium"].tap()
        app.waitUntil { !app.alerts["Puzzle solved!"].exists }
        XCTAssertTrue(app.buttons["restart"].waitForExistence(timeout: XCUIApplication.timeout))
    }

    func testReopeningRestoresBoardAndMistakes() {
        let app = XCUIApplication.launchFresh()
        let wrongCell = app.makeOneMistake()
        // Wrong digits are saved from format v3 on (redesign task 1.5); until
        // then compare every other cell.
        let others = { (labels: [String]) in
            labels.enumerated().filter { $0.offset != wrongCell }.map(\.element)
        }
        let board = others(app.boardLabels())
        app.terminate()

        let reopened = XCUIApplication()
        reopened.launch() // no reset: opens the saved game
        XCTAssertTrue(reopened.cell(0).waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertEqual(reopened.mistakesText, "Mistakes: 1/3")
        XCTAssertEqual(others(reopened.boardLabels()), board)
    }

    func testReopeningAfterLosingShowsTheGameOverPopup() {
        let app = XCUIApplication.launchFresh()
        app.makeThreeMistakes()
        app.terminate()

        let reopened = XCUIApplication()
        reopened.launch()
        XCTAssertTrue(reopened.alerts["Game over"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(reopened.alerts["Game over"].buttons["Restart"].exists)
        XCTAssertTrue(reopened.alerts["Game over"].buttons["New Game"].exists)
    }
}

extension XCUIApplication {
    func boardLabels() -> [String] { (0..<81).map { cell($0).label } }
    func givenLabels() -> [String] { boardLabels().filter { $0.hasSuffix("given") } }

    /// The board as 81 digits (0 = empty), read from the cells' labels.
    func readBoard() -> [Int] {
        boardLabels().map { label in
            // "Row 3, column 5, 7, given" / "Row 3, column 5, 7" / "Row 3, column 5, empty"
            Int(label.components(separatedBy: ", ")[2]) ?? 0
        }
    }

    /// Makes exactly one wrong entry (a correct digit locks its cell, so it
    /// keeps trying empty cells until one digit is wrong). Returns that cell.
    @discardableResult
    func makeOneMistake() -> Int? {
        let start = mistakes
        while mistakes == start, let i = (0..<81).first(where: isEmpty) {
            cell(i).tap()
            for d in 1...9 where digit(d).isEnabled {
                digit(d).tap()
                if mistakes != start { return i }
                if !isEmpty(i) { break }
            }
        }
        return nil
    }

    /// Solves the visible board and enters every missing digit.
    func solveBoard() {
        let board = readBoard()
        var solution = board
        XCTAssertTrue(Self.solve(&solution), "board has no solution")
        for i in 0..<81 where board[i] == 0 {
            cell(i).tap()
            digit(solution[i]).tap()
        }
    }

    /// Backtracking solver, branching on the empty cell with the fewest options.
    static func solve(_ g: inout [Int]) -> Bool {
        var best = -1
        var bestOptions: [Int] = []
        for i in 0..<81 where g[i] == 0 {
            let options = (1...9).filter { fits(g, i, $0) }
            if best == -1 || options.count < bestOptions.count {
                best = i
                bestOptions = options
            }
        }
        if best == -1 { return true }
        for d in bestOptions {
            g[best] = d
            if solve(&g) { return true }
        }
        g[best] = 0
        return false
    }

    static func fits(_ g: [Int], _ i: Int, _ d: Int) -> Bool {
        let r = i / 9, c = i % 9, b = (r / 3) * 27 + (c / 3) * 3
        for k in 0..<9 where g[r * 9 + k] == d || g[k * 9 + c] == d || g[b + (k / 3) * 9 + k % 3] == d {
            return false
        }
        return true
    }
}
