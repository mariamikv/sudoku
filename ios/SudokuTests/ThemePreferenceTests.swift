import SwiftUI
import XCTest
@testable import Sudoku

/// app-shell "Theme Preference": System follows the device; Light and Dark override it.
final class ThemePreferenceTests: XCTestCase {
    func testColorSchemeFollowsTheChoice() {
        XCTAssertNil(ThemePreference.system.colorScheme)
        XCTAssertEqual(ThemePreference.light.colorScheme, .light)
        XCTAssertEqual(ThemePreference.dark.colorScheme, .dark)
    }

    func testStoredValuesAndDefault() {
        XCTAssertEqual(ThemePreference(rawValue: "dark"), .dark)
        XCTAssertNil(ThemePreference(rawValue: "sepia"))
        XCTAssertEqual(ThemePreference.storageKey, "theme")
        XCTAssertEqual(ThemePreference.allCases, [.system, .light, .dark])
    }
}
