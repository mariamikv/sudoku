import XCTest

/// VoiceOver labels and layout (game-screen "Accessibility and Layout",
/// visual-design "Font Scaling" and "Right-to-Left Layout"). CI also runs
/// `LayoutTests` on the smallest iPhone simulator (iPhone SE when available),
/// switched to dark appearance, so its screenshots also check dark mode.
final class AccessibilityTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testCellsAndKeysHaveSpokenLabels() {
        let app = XCUIApplication.launchFresh()
        let pattern = #"^Row [1-9], column [1-9], ([1-9], given|[1-9]|[1-9], incorrect|empty)(, selected)?$"#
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
        XCTAssertEqual(app.mistakesElement.label, "Mistakes: 0 of 3")
        XCTAssertEqual(app.buttons["back"].label, "Home")
        XCTAssertTrue(app.buttons["erase"].exists)
    }

    /// visual-design "Font Scaling": at the largest accessibility size Home and
    /// the game still show every control; board and pad digits keep their size.
    func testLargestTextSizeKeepsEverythingReachable() {
        let app = XCUIApplication.launchFresh(["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL"])
        XCTAssertTrue(app.cell(80).exists)
        XCTAssertTrue(app.buttons["erase"].exists)
        XCTAssertTrue(app.buttons["new_game"].exists)
        screenshot(app, "game-largest-text")
        app.buttons["back"].tap()
        XCTAssertTrue(app.buttons["home_resume"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(app.buttons["home_new_game"].exists)
        screenshot(app, "home-largest-text")
    }

    /// visual-design "Right-to-Left Layout": the header mirrors (back on the
    /// right); the board and the number pad keep left-to-right order.
    func testRightToLeftMirrorsTheHeaderButNotTheBoardOrPad() {
        let app = XCUIApplication.launchFresh(XCUIApplication.rightToLeft)
        let mid = app.windows.firstMatch.frame.midX
        XCTAssertGreaterThan(app.buttons["back"].frame.midX, mid, "back sits on the right")
        XCTAssertLessThan(app.mistakesElement.frame.midX, mid, "mistakes sit on the left")
        XCTAssertLessThan(app.cell(0).frame.minX, app.cell(8).frame.minX, "column 1 stays on the left")
        XCTAssertLessThan(app.digit(1).frame.minX, app.digit(5).frame.minX, "pad keeps 1 → 5")
        XCTAssertLessThan(app.digit(9).frame.minX, app.buttons["erase"].frame.minX, "Erase stays last")
        screenshot(app, "rtl")
    }
}

final class LayoutTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
    }

    /// Everything the player needs fits on screen without scrolling (iPhone SE included).
    func testWholeGameFitsOnScreenInPortrait() {
        let app = XCUIApplication.launchFresh()
        for i in [0, 8, 72, 80] {
            XCTAssertTrue(app.cell(i).isHittable, "cell_\(i) off screen")
        }
        for d in 1...9 {
            XCTAssertTrue(app.digit(d).isHittable, "digit_\(d) off screen")
        }
        XCTAssertTrue(app.buttons["erase"].isHittable, "Erase off screen")
        XCTAssertTrue(app.notes.isHittable, "Notes off screen")
        XCTAssertTrue(app.buttons["new_game"].isHittable, "New Game off screen")
        XCTAssertTrue(app.mistakesElement.isHittable, "Mistakes off screen")
        screenshot(app, "portrait")
    }

    /// add-notes "Notes on the Board": cells with all nine notes, and one digit
    /// highlighted among them. For the screenshots, also on the smallest iPhone.
    func testCellsFullOfNotes() throws {
        let app = XCUIApplication.launchFresh()
        let board = app.readBoard()
        app.notes.tap()
        for i in (0..<81).filter({ board[$0] == 0 }).prefix(4) {
            app.cell(i).tap()
            for d in 1...9 { app.digit(d).tap() }
            app.waitUntil { app.cell(i).label.contains("empty, notes ") }
        }
        screenshot(app, "notes")
        app.cell(try XCTUnwrap(board.firstIndex { $0 != 0 })).tap()
        sleep(1)
        screenshot(app, "notes-highlighted")
    }

    func testLandscapeShowsBoardAndControls() {
        let app = XCUIApplication.launchFresh()
        let board = app.boardLabels()
        XCUIDevice.shared.orientation = .landscapeLeft
        // Rotating rebuilds the board. isHittable fails the test, instead of
        // answering false, when it meets a cell that is just going away, so first
        // wait until the header is beside the board.
        app.waitUntil { app.buttons["back"].frame.minX > app.element("board").frame.maxX }
        app.waitUntil { app.cell(80).isHittable && app.digit(9).isHittable && app.notes.isHittable }
        XCTAssertTrue(app.buttons["erase"].isHittable)
        XCTAssertTrue(app.buttons["new_game"].isHittable)
        XCTAssertEqual(app.boardLabels(), board, "the game is unchanged")
        sleep(1) // let the rotation animation finish before the screenshot
        screenshot(app, "landscape")
        XCUIDevice.shared.orientation = .portrait
    }

    func testHomeShowsTheMarkAndNewGame() {
        let app = XCUIApplication.launchFresh()
        app.buttons["back"].tap()
        XCTAssertTrue(app.buttons["home_resume"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(app.buttons["home_resume"].isHittable)
        XCTAssertTrue(app.buttons["home_new_game"].isHittable)
        screenshot(app, "home")
    }
}
