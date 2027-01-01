import XCTest

/// Launches the real app (Rust core included) and checks the game screen.
final class LaunchTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testGameScreenShowsHeaderBoardPadAndNotes() {
        let app = XCUIApplication.launchFresh()

        XCTAssertTrue(app.cell(0).exists)
        XCTAssertTrue(app.buttons["cell_80"].exists)
        for d in 1...9 {
            XCTAssertTrue(app.buttons["digit_\(d)"].exists, "digit_\(d)")
        }
        XCTAssertEqual(app.mistakesElement.label, "Mistakes: 0 of 3")
        XCTAssertTrue(app.notes.exists)
        XCTAssertTrue(app.buttons["new_game"].exists)
        XCTAssertFalse(app.buttons["restart"].exists, "Restart is in the level sheet")

        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "game-screen"
        shot.lifetime = .keepAlways
        add(shot)
    }
}
