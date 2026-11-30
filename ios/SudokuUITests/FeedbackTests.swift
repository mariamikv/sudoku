import XCTest

/// Wrong-entry feedback as the player sees it (game-screen spec). Haptics need
/// a device, so this checks the outcome: the counter goes up and the wrong
/// digit stays in the cell (redesign-paper-and-ink).
final class FeedbackTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testWrongDigitCountsAMistakeAndStaysInTheCell() {
        let app = XCUIApplication.launchFresh()
        var wrong: (cell: Int, digit: Int)?
        // A correct digit locks its cell, so keep trying empty cells until one
        // digit turns out wrong.
        while wrong == nil, let i = (0..<81).first(where: app.isEmpty) {
            app.cell(i).tap()
            for d in 1...9 where app.digit(d).isEnabled {
                app.digit(d).tap()
                if app.mistakes == 1 { wrong = (i, d); break }
                if !app.isEmpty(i) { break }
            }
        }
        guard let (i, d) = wrong else { return XCTFail("never made a mistake") }
        XCTAssertEqual(app.mistakesText, "Mistakes: 1 of 3")
        XCTAssertEqual(app.readBoard()[i], d, "the wrong digit stays in the cell")
        XCTAssertTrue(app.cell(i).label.contains(", incorrect"), app.cell(i).label)
        screenshot(app, "after-wrong-entry")

        // Erase clears it; the mistake still counts.
        app.buttons["erase"].tap()
        app.waitUntil { app.isEmpty(i) }
        XCTAssertEqual(app.mistakesText, "Mistakes: 1 of 3")
    }
}
