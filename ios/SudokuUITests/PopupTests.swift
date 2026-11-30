import XCTest

/// End-of-game popups (game-screen spec, End-of-Game Popups).
final class PopupTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testLosingShowsGameOverWithRestartAndNewGame() {
        let app = XCUIApplication.launchFresh()
        app.makeThreeMistakes()

        let alert = app.alerts["Game over"]
        XCTAssertTrue(alert.staticTexts["You made 3 mistakes."].exists)
        XCTAssertTrue(alert.buttons["Restart"].exists)
        XCTAssertTrue(alert.buttons["New Game"].exists)
        XCTAssertFalse(app.buttons["restart"].exists, "no Restart below the pad once lost")
        screenshot(app, "game-over")

        alert.buttons["Restart"].firstMatch.tap()
        app.waitUntil { app.mistakesText == "Mistakes: 0 of 3" }
        XCTAssertFalse(app.alerts["Game over"].exists)
        XCTAssertTrue(app.buttons["restart"].exists)
    }

    func testNewGameFromGameOverGivesAFreshBoard() {
        let app = XCUIApplication.launchFresh()
        let before = (0..<81).map { app.cell($0).label }
        app.makeThreeMistakes()

        app.alerts["Game over"].buttons["New Game"].firstMatch.tap()
        XCTAssertTrue(app.buttons["level_medium"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["level_medium"].tap()
        app.waitUntil { app.mistakesText == "Mistakes: 0 of 3" }
        XCTAssertFalse(app.alerts["Game over"].exists)
        let after = (0..<81).map { app.cell($0).label }
        XCTAssertNotEqual(before, after)
    }
}
