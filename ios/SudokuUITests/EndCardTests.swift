import XCTest

/// game-screen "End-of-Game Sheet" (Out of mistakes), its dismissal, and "Level Sheet".
final class EndCardTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testLosingShowsTheSheetWithRestartNewGameAndHome() {
        let app = XCUIApplication.launchFresh()
        app.makeThreeMistakes()

        XCTAssertTrue(app.buttons["card_restart"].exists)
        XCTAssertTrue(app.buttons["card_new_game"].exists)
        XCTAssertTrue(app.buttons["card_home"].exists)
        XCTAssertTrue(app.hasLabel(containing: "3 of 3"), "Mistakes tile")
        XCTAssertFalse(app.buttons["erase"].exists, "the pad goes away")
        screenshot(app, "out-of-mistakes")

        app.buttons["card_restart"].tap()
        app.waitUntil { app.mistakesText == "Mistakes: 0 of 3" }
        app.waitUntil { !app.element("lost_sheet").exists }
        XCTAssertTrue(app.notes.exists)
        XCTAssertTrue(app.buttons["erase"].exists)
    }

    func testNewGameFromTheSheetThenDismissAndNewGame() {
        let app = XCUIApplication.launchFresh()
        let before = (0..<81).map { app.cell($0).label }
        app.makeThreeMistakes()

        // New Game: no warning; Cancel brings the sheet back.
        app.buttons["card_new_game"].tap()
        XCTAssertTrue(app.buttons["level_medium"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertFalse(app.element("level_warning").exists, "no warning once the game has ended")
        XCTAssertFalse(app.buttons["restart"].exists, "the Out of mistakes sheet has its own Restart")
        app.buttons["level_cancel"].tap()
        XCTAssertTrue(app.element("lost_sheet").waitForExistence(timeout: XCUIApplication.timeout))

        // Swipe it away: the board with its wrong digits, the actions below it.
        app.element("lost_sheet").swipeDown()
        XCTAssertTrue(app.buttons["lost_restart"].waitForExistence(timeout: XCUIApplication.timeout))
        app.waitUntil { !app.element("lost_sheet").exists }
        XCTAssertTrue(app.buttons["lost_home"].exists)
        XCTAssertTrue((0..<81).contains { app.cell($0).label.contains(", incorrect") }, "wrong digits stay")
        screenshot(app, "out-of-mistakes-board")

        app.buttons["lost_new_game"].tap()
        XCTAssertTrue(app.buttons["level_medium"].waitForExistence(timeout: XCUIApplication.timeout))
        app.pickLevel("level_medium")
        app.waitUntil { app.mistakesText == "Mistakes: 0 of 3" && !app.buttons["lost_new_game"].exists }
        let after = (0..<81).map { app.cell($0).label }
        XCTAssertNotEqual(before, after)
    }

    /// game-screen "Game Actions During Play": New Game while playing offers Restart and warns first.
    func testNewGameDuringPlayWarnsAndCancelKeepsTheGame() {
        let app = XCUIApplication.launchFresh()
        let board = app.boardLabels()
        app.buttons["new_game"].tap()
        XCTAssertTrue(app.element("level_warning").waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(app.staticTexts["Starting a new game replaces your saved Medium game."].exists)
        XCTAssertFalse(app.buttons["level_medium"].isSelected, "nothing preselected")
        let restart = app.buttons["restart"]
        XCTAssertEqual(restart.label, "Restart this puzzle. Clears your numbers and notes.")
        app.waitUntil { restart.frame.maxY <= app.element("level_warning").frame.minY } // Restart is above the warning
        screenshot(app, "level-sheet-warning")
        app.buttons["level_cancel"].tap()
        app.waitUntil { !app.buttons["level_cancel"].exists }
        XCTAssertEqual(app.boardLabels(), board)
    }
}
