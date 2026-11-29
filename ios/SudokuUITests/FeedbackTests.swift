import XCTest

/// Wrong-entry feedback as the player sees it (game-screen spec). The red
/// flash lasts ~800 ms and haptics need a device, so this checks the outcome:
/// the counter goes up and the cell ends up empty again.
final class FeedbackTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testWrongDigitCountsAMistakeAndLeavesTheCellEmpty() {
        let app = XCUIApplication.launchFresh()
        var wrongCell: Int?
        // A correct digit locks its cell, so keep trying empty cells until one
        // digit turns out wrong.
        while wrongCell == nil, let i = (0..<81).first(where: app.isEmpty) {
            app.cell(i).tap()
            for d in 1...9 where app.digit(d).isEnabled {
                app.digit(d).tap()
                if app.mistakes == 1 { wrongCell = i; break }
                if !app.isEmpty(i) { break }
            }
        }
        guard let i = wrongCell else { return XCTFail("never made a mistake") }
        XCTAssertEqual(app.mistakesText, "Mistakes: 1/3")
        app.waitUntil { app.isEmpty(i) }
        screenshot(app, "after-wrong-entry")
    }
}
