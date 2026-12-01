import XCTest

/// app-shell "Settings Sheet", "Theme Preference" and "Privacy Policy Link":
/// Home → gear → Dark → relaunch → still Dark; the Privacy Policy row opens
/// Safari and the sheet is still open on return. The page itself may not load
/// on CI; the test only checks the hand-off.
final class SettingsTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    private func openSettings(_ app: XCUIApplication) {
        XCTAssertTrue(app.buttons["settings"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["settings"].tap()
        XCTAssertTrue(app.buttons["theme_system"].waitForExistence(timeout: XCUIApplication.timeout))
    }

    func testDarkThemeSurvivesRelaunchAndPrivacyOpensSafari() {
        let app = XCUIApplication()
        app.launchArguments = ["-uiTestingResetSave"] // also resets the theme to System
        app.launch()
        openSettings(app)
        XCTAssertTrue(app.buttons["theme_system"].isSelected)
        app.buttons["theme_dark"].tap()
        app.waitUntil { app.buttons["theme_dark"].isSelected }
        XCTAssertFalse(app.buttons["theme_light"].isSelected)
        screenshot(app, "settings-dark")
        app.buttons["settings_close"].tap()
        app.waitUntil { !app.buttons["settings_close"].exists }
        app.terminate()

        let reopened = XCUIApplication()
        reopened.launch() // no reset
        openSettings(reopened)
        XCTAssertTrue(reopened.buttons["theme_dark"].isSelected)

        reopened.buttons["privacy"].tap()
        let safari = XCUIApplication(bundleIdentifier: "com.apple.mobilesafari")
        XCTAssertTrue(safari.wait(for: .runningForeground, timeout: XCUIApplication.timeout))
        reopened.activate()
        XCTAssertTrue(reopened.buttons["theme_dark"].waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(reopened.buttons["theme_dark"].isSelected)
    }
}
