import XCTest

/// game-screen "Level Sheet", "Solved Sheet" and its dismissal: win → New Game
/// → nothing preselected, no warning → Cancel brings the sheet back → swipe it
/// away → New Game below the board → pick Hard
/// → a Hard game with "Hard" in the header, also after relaunch.
final class LevelPickerTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testWinThenPickHard() {
        let app = XCUIApplication.launchFresh()
        XCTAssertEqual(app.staticTexts["difficulty"].label, "Medium")
        app.solveBoard()
        let sheet = app.element("solved_sheet")
        XCTAssertTrue(sheet.waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertFalse(app.buttons["erase"].exists, "the pad goes away once solved")

        app.buttons["card_new_game"].tap()
        let medium = app.buttons["level_medium"]
        XCTAssertTrue(medium.waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertFalse(medium.isSelected, "no level is preselected")
        XCTAssertFalse(app.element("level_warning").exists)
        XCTAssertEqual(medium.label, "Start Medium game. Fewer clues. Some steps need planning.")
        screenshot(app, "level-sheet")

        // Cancel: the Solved sheet comes back, no new game.
        app.buttons["level_cancel"].tap()
        XCTAssertTrue(sheet.waitForExistence(timeout: XCUIApplication.timeout))

        // Swipe it away: the solved board stays, with New Game and Home below it.
        sheet.swipeDown()
        XCTAssertTrue(app.buttons["won_new_game"].waitForExistence(timeout: XCUIApplication.timeout))
        app.waitUntil { !app.element("solved_sheet").exists }
        XCTAssertTrue(app.buttons["won_home"].exists)
        screenshot(app, "solved-board")

        // Pick Hard.
        app.buttons["won_new_game"].tap()
        XCTAssertTrue(app.buttons["level_hard"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["level_hard"].tap()
        app.waitUntil { app.staticTexts["difficulty"].label == "Hard" }
        XCTAssertEqual(app.mistakesText, "Mistakes: 0 of 3")
        XCTAssertFalse(app.buttons["won_new_game"].exists)
        screenshot(app, "hard-game")

        app.terminate()
        let reopened = XCUIApplication.relaunchAndResume()
        XCTAssertEqual(reopened.staticTexts["difficulty"].label, "Hard")
    }
}
