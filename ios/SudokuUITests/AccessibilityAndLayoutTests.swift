import XCTest

/// VoiceOver labels and layout (MVP task 7.7). CI also runs
/// `LayoutTests` on the smallest iPhone simulator (iPhone SE when available),
/// switched to dark appearance, so its screenshots also check dark mode.
final class AccessibilityTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }


    func testCellsAndKeysHaveSpokenLabels() {
        let app = XCUIApplication.launchFresh()
        let pattern = #"^Row [1-9], column [1-9], ([1-9], given|[1-9]|empty)$"#
        for i in [0, 8, 40, 72, 80] {
            let label = app.cell(i).label
            XCTAssertNotNil(label.range(of: pattern, options: .regularExpression), "cell_\(i): \(label)")
            XCTAssertTrue(label.hasPrefix("Row \(i / 9 + 1), column \(i % 9 + 1),"), label)
        }
        for d in 1...9 {
            let label = app.digit(d).label
            XCTAssertTrue(label.hasPrefix("Enter \(d), "), label)
            XCTAssertTrue(label.hasSuffix(" left"), label)
        }
        XCTAssertEqual(app.staticTexts["mistakes"].label, "Mistakes: 0/3")
    }

}

final class LayoutTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
    }

    /// Everything the player needs fits on screen without scrolling.
    func testWholeGameFitsOnScreenInPortrait() {
        let app = XCUIApplication.launchFresh()
        for i in [0, 8, 72, 80] {
            XCTAssertTrue(app.cell(i).isHittable, "cell_\(i) off screen")
        }
        for d in 1...9 {
            XCTAssertTrue(app.digit(d).isHittable, "digit_\(d) off screen")
        }
        XCTAssertTrue(app.buttons["restart"].isHittable, "Restart off screen")
        XCTAssertTrue(app.staticTexts["mistakes"].isHittable, "Mistakes off screen")
        screenshot(app, "portrait")
    }

    func testLandscapeShowsBoardAndControls() {
        let app = XCUIApplication.launchFresh()
        XCUIDevice.shared.orientation = .landscapeLeft
        // Wait for the rotation to settle before checking what is on screen.
        app.waitUntil { app.cell(80).isHittable && app.digit(9).isHittable && app.buttons["restart"].isHittable }
        XCTAssertTrue(app.digit(9).isHittable)
        XCTAssertTrue(app.buttons["restart"].isHittable)
        sleep(1) // let the rotation animation finish before the screenshot
        screenshot(app, "landscape")
        XCUIDevice.shared.orientation = .portrait
    }
}
