import XCTest

/// game-screen "Level Sheet" and "End-of-Game Cards" (Solved): win → New Game
/// → nothing preselected, no warning → Cancel returns to the card → pick Hard
/// → a Hard game with "Hard" in the header, also after relaunch.
final class LevelPickerTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testWinThenPickHard() {
        let app = XCUIApplication.launchFresh()
        XCTAssertEqual(app.staticTexts["difficulty"].label, "Medium")
        app.solveBoard()
        let card = app.element("card_solved")
        XCTAssertTrue(card.waitForExistence(timeout: XCUIApplication.timeout))

        app.buttons["card_new_game"].tap()
        let medium = app.buttons["level_medium"]
        XCTAssertTrue(medium.waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertFalse(medium.isSelected, "no level is preselected")
        XCTAssertFalse(app.element("level_warning").exists)
        XCTAssertEqual(medium.label, "Start Medium game. Fewer clues. Some steps need planning.")
        screenshot(app, "level-sheet")

        // Cancel: back to the card, no new game.
        app.buttons["level_cancel"].tap()
        XCTAssertTrue(card.waitForExistence(timeout: XCUIApplication.timeout))

        // Pick Hard.
        app.buttons["card_new_game"].tap()
        XCTAssertTrue(app.buttons["level_hard"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["level_hard"].tap()
        app.waitUntil { app.staticTexts["difficulty"].label == "Hard" }
        XCTAssertEqual(app.mistakesText, "Mistakes: 0 of 3")
        XCTAssertFalse(card.exists)
        screenshot(app, "hard-game")

        app.terminate()
        let reopened = XCUIApplication.relaunchAndResume()
        XCTAssertEqual(reopened.staticTexts["difficulty"].label, "Hard")
    }
}
