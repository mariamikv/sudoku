import XCTest

/// Level picker (add-difficulty-levels task 6.2, game-screen spec): win → New
/// Game → the last level is preselected → Cancel returns to the win popup →
/// pick Hard → a Hard game with "Hard" in the header, also after relaunch.
final class LevelPickerTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testWinThenPickHard() {
        let app = XCUIApplication.launchFresh()
        XCTAssertEqual(app.staticTexts["difficulty"].label, "Medium")
        app.solveBoard()
        let won = app.alerts["Puzzle solved!"]
        XCTAssertTrue(won.waitForExistence(timeout: XCUIApplication.timeout))

        won.buttons["New Game"].firstMatch.tap()
        let medium = app.buttons["level_medium"]
        XCTAssertTrue(medium.waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(medium.isSelected, "last level is preselected")
        XCTAssertFalse(app.buttons["level_hard"].isSelected)
        screenshot(app, "level-sheet")

        // Cancel: back to the win popup, no new game.
        app.buttons["level_cancel"].tap()
        XCTAssertTrue(won.waitForExistence(timeout: XCUIApplication.timeout))

        // Pick Hard.
        won.buttons["New Game"].firstMatch.tap()
        XCTAssertTrue(app.buttons["level_hard"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["level_hard"].tap()
        app.waitUntil { app.staticTexts["difficulty"].label == "Hard" }
        XCTAssertEqual(app.mistakesText, "Mistakes: 0/3")
        XCTAssertFalse(won.exists)
        screenshot(app, "hard-game")

        app.terminate()
        let reopened = XCUIApplication()
        reopened.launch()
        XCTAssertTrue(reopened.cell(0).waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertEqual(reopened.staticTexts["difficulty"].label, "Hard")
    }
}
