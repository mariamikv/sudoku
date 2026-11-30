import XCTest

/// game-screen "End-of-Game Cards" and "Level Sheet" (Out of mistakes).
final class EndCardTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testLosingShowsTheCardWithRestartNewGameAndHome() {
        let app = XCUIApplication.launchFresh()
        app.makeThreeMistakes()

        XCTAssertTrue(app.buttons["card_restart"].exists)
        XCTAssertTrue(app.buttons["card_new_game"].exists)
        XCTAssertTrue(app.buttons["card_home"].exists)
        XCTAssertFalse(app.buttons["erase"].exists, "the card replaces the pad")
        XCTAssertTrue((0..<81).contains { app.cell($0).label.contains(", incorrect") }, "wrong digits stay")
        screenshot(app, "out-of-mistakes")

        app.buttons["card_restart"].tap()
        app.waitUntil { app.mistakesText == "Mistakes: 0 of 3" }
        XCTAssertFalse(app.element("card_lost").exists)
        XCTAssertTrue(app.buttons["restart"].exists)
        XCTAssertTrue(app.buttons["erase"].exists)
    }

    func testNewGameFromTheCardHasNoWarningAndGivesAFreshBoard() {
        let app = XCUIApplication.launchFresh()
        let before = (0..<81).map { app.cell($0).label }
        app.makeThreeMistakes()

        app.buttons["card_new_game"].tap()
        XCTAssertTrue(app.buttons["level_medium"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertFalse(app.element("level_warning").exists, "no warning once the game has ended")
        app.buttons["level_cancel"].tap()
        XCTAssertTrue(app.element("card_lost").waitForExistence(timeout: XCUIApplication.timeout))

        app.buttons["card_new_game"].tap()
        XCTAssertTrue(app.buttons["level_medium"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["level_medium"].tap()
        app.waitUntil { app.mistakesText == "Mistakes: 0 of 3" && !app.element("card_lost").exists }
        let after = (0..<81).map { app.cell($0).label }
        XCTAssertNotEqual(before, after)
    }

    /// game-screen "Game Actions During Play": New Game while playing warns first.
    func testNewGameDuringPlayWarnsAndCancelKeepsTheGame() {
        let app = XCUIApplication.launchFresh()
        let board = app.boardLabels()
        app.buttons["new_game"].tap()
        XCTAssertTrue(app.element("level_warning").waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(app.staticTexts["Starting a new game replaces your saved Medium game."].exists)
        XCTAssertFalse(app.buttons["level_medium"].isSelected, "nothing preselected")
        screenshot(app, "level-sheet-warning")
        app.buttons["level_cancel"].tap()
        app.waitUntil { !app.buttons["level_cancel"].exists }
        XCTAssertEqual(app.boardLabels(), board)
    }
}
