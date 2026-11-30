import XCTest

/// app-shell "Settings Sheet", "Theme Preference" and "Privacy Policy Screen":
/// Home → gear → Dark → relaunch → still Dark; Privacy Policy opens from the
/// sheet and Back returns to Home.
final class SettingsTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    private func openSettings(_ app: XCUIApplication) {
        XCTAssertTrue(app.buttons["settings"].waitForExistence(timeout: XCUIApplication.timeout))
        app.buttons["settings"].tap()
        XCTAssertTrue(app.buttons["theme_system"].waitForExistence(timeout: XCUIApplication.timeout))
    }

    func testDarkThemeSurvivesRelaunchAndPrivacyOpens() {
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
        XCTAssertTrue(reopened.element("privacy_screen").waitForExistence(timeout: XCUIApplication.timeout))
        XCTAssertTrue(reopened.staticTexts["Privacy Policy"].exists)
        screenshot(reopened, "privacy-dark")
        reopened.buttons["back"].tap()
        XCTAssertTrue(reopened.buttons["home_new_game"].waitForExistence(timeout: XCUIApplication.timeout))
    }
}
