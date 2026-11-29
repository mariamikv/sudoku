import XCTest

/// Launches the real app (Rust core included) and checks the game screen.
final class LaunchTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testGameScreenShowsHeaderBoardPadAndRestart() {
        let app = XCUIApplication.launchFresh()

        XCTAssertTrue(app.cell(0).exists)
        XCTAssertTrue(app.buttons["cell_80"].exists)
        for d in 1...9 {
            XCTAssertTrue(app.buttons["digit_\(d)"].exists, "digit_\(d)")
        }
        XCTAssertEqual(app.staticTexts["mistakes"].label, "Mistakes: 0/3")
        XCTAssertTrue(app.buttons["restart"].exists)

        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "game-screen"
        shot.lifetime = .keepAlways
        add(shot)
    }
}
