import XCTest

/// app-shell "Settings Sheet": the play counts switch. CI builds have no counter
/// address, so a launch argument puts in a counter that accepts everything and
/// connects to nothing.
final class PlayCountsSwitchTests: XCTestCase {
    private static let fakeCounter = "-uiTestingPlayCounts"

    override func setUp() {
        continueAfterFailure = false
    }

    /// iOS may report a switch's value as 1 or 0.
    private func isOn(_ card: XCUIElement) -> Bool { ["On", "1"].contains(card.value as? String ?? "") }
    private func isOff(_ card: XCUIElement) -> Bool { ["Off", "0"].contains(card.value as? String ?? "") }

    private func launch(_ arguments: [String]) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = arguments
        app.launch()
        XCTAssertTrue(app.buttons["settings"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["settings"].tap()
        XCTAssertTrue(app.buttons["theme_system"].waitForExistence(timeout: XCUIApplication.timeout))
        return app
    }

    func testTheWholeCardIsOneSwitchAndTheChoiceSurvivesRelaunch() {
        let app = launch(["-uiTestingResetSave", Self.fakeCounter])
        let card = app.element("play_counts")
        XCTAssertTrue(card.waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(isOff(card), "off until the player turns it on: \(String(describing: card.value))")
        XCTAssertTrue(card.label.contains("Share anonymous play counts"), card.label)
        XCTAssertTrue(card.label.contains("No name, no device ID, no moves."), card.label)
        screenshot(app, "settings-play-counts-off")

        // On the text, away from the switch.
        card.coordinate(withNormalizedOffset: CGVector(dx: 0.1, dy: 0.8)).tap()
        app.waitUntil { self.isOn(card) }
        screenshot(app, "settings-play-counts-on")
        app.terminate()

        let reopened = launch([Self.fakeCounter])
        let again = reopened.element("play_counts")
        reopened.waitUntil { again.exists && self.isOn(again) }
        // On the switch itself this time.
        again.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        reopened.waitUntil { self.isOff(again) }
    }

    func testNoPrivacySectionWithoutACounterAddress() {
        let app = launch(["-uiTestingResetSave"])
        XCTAssertFalse(app.element("play_counts").exists)
        XCTAssertFalse(app.staticTexts["Privacy"].exists)
    }
}
