import XCTest

/// MVP task 7.8: Restart mid-game, the win popup, and restoring the game
/// after the app is closed and reopened. Also app-shell "Swipe Back on iOS".
final class FlowTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testRestartMidGameResetsTheSamePuzzle() {
        let app = XCUIApplication.launchFresh()
        let givens = app.givenLabels()
        app.makeOneMistake()
        XCTAssertEqual(app.mistakesText, "Mistakes: 1 of 3")

        app.buttons["restart"].tap()
        app.waitUntil { app.mistakesText == "Mistakes: 0 of 3" }
        XCTAssertEqual(app.givenLabels(), givens, "Restart keeps the same puzzle")
    }

    func testSolvingTheBoardShowsTheSolvedSheet() {
        let app = XCUIApplication.launchFresh()
        app.solveBoard()

        XCTAssertTrue(app.element("solved_sheet").waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(app.hasLabel(containing: "0 of 3"), "Mistakes tile")
        XCTAssertTrue(app.buttons["card_new_game"].exists)
        XCTAssertTrue(app.buttons["card_home"].exists)
        XCTAssertFalse(app.buttons["card_restart"].exists, "no Restart once solved")
        screenshot(app, "solved")

        // Home: the finished game is not offered to resume.
        app.buttons["card_home"].tap()
        XCTAssertTrue(app.buttons["home_new_game"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertFalse(app.buttons["home_resume"].exists)
    }

    func testReopeningRestoresBoardAndMistakes() {
        let app = XCUIApplication.launchFresh()
        app.makeOneMistake()
        let board = app.boardLabels() // the wrong digit included (save format v3)
        app.terminate()

        // No reset: Home offers Resume, which opens the saved game.
        let reopened = XCUIApplication.relaunchAndResume()
        XCTAssertEqual(reopened.mistakesText, "Mistakes: 1 of 3")
        XCTAssertEqual(reopened.boardLabels(), board)
    }

    /// app-shell "Home Actions": a finished game is not offered to resume.
    func testReopeningAfterLosingOffersOnlyNewGame() {
        let app = XCUIApplication.launchFresh()
        app.makeThreeMistakes()
        app.terminate()

        let reopened = XCUIApplication()
        reopened.launch()
        XCTAssertTrue(reopened.buttons["home_new_game"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertFalse(reopened.buttons["home_resume"].exists)
    }

    /// Resume sets the same path again, so it opens nothing if the swipe left
    /// the old path behind. The swipe on Home must not disturb that either.
    func testSwipeBackGoesHomeAndResumeOpensTheSameBoard() {
        let app = XCUIApplication.launchFresh()
        app.makeOneMistake()
        let board = app.boardLabels()

        app.swipeBack()
        XCTAssertTrue(app.buttons["home_resume"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(app.waitForAbsence(of: app.cell(0), timeout: 5), "the game screen is gone")

        app.swipeBack() // nothing to go back to on Home
        app.buttons["home_resume"].tap()
        XCTAssertTrue(app.cell(0).waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertEqual(app.mistakesText, "Mistakes: 1 of 3")
        XCTAssertEqual(app.boardLabels(), board)

        app.buttons["back"].tap()
        XCTAssertTrue(app.waitForAbsence(of: app.cell(0), timeout: 5), "the reopened game still responds")
    }

    func testSwipeBackLetGoEarlyKeepsTheGame() throws {
        let app = XCUIApplication.launchFresh()
        let selected = app.cell(try XCTUnwrap((0..<81).first(where: app.isEmpty)))
        selected.tap()
        app.waitUntil { selected.label.hasSuffix(", selected") }
        let cells = (0..<81).map { app.cell($0).label }

        app.swipeBack(reach: 0.25)
        XCTAssertTrue(app.waitForAbsence(of: app.buttons["home_resume"], timeout: 5), "still on the game screen")
        XCTAssertEqual((0..<81).map { app.cell($0).label }, cells, "same digits, same selected cell")

        app.swipeBack(from: 0.5, reach: 0.95)
        XCTAssertTrue(app.waitForAbsence(of: app.buttons["home_resume"], timeout: 5), "a drag on the board is not a swipe back")
        XCTAssertTrue(app.cell(0).exists)

        app.swipeBack()
        XCTAssertTrue(app.buttons["home_resume"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(app.waitForAbsence(of: app.cell(0), timeout: 5), "the game screen is gone")
    }

    func testSwipeBackStartsAtTheRightEdgeInRightToLeft() {
        let app = XCUIApplication.launchFresh(XCUIApplication.rightToLeft)
        app.swipeBack(fromTheRight: true)
        XCTAssertTrue(app.buttons["home_resume"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(app.waitForAbsence(of: app.cell(0), timeout: 5), "the game screen is gone")
    }
}

extension XCUIApplication {
    /// Cell labels without ", selected" (the selection is not saved).
    func boardLabels() -> [String] {
        (0..<81).map { i in
            let label = cell(i).label
            return label.hasSuffix(", selected") ? String(label.dropLast(", selected".count)) : label
        }
    }
    func givenLabels() -> [String] { boardLabels().filter { $0.hasSuffix(", given") } }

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
