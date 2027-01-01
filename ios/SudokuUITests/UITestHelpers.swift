import XCTest

/// Shared steps for the UI tests. They drive the real app through its
/// accessibility identifiers (same names as the Android tests).
extension XCUIApplication {
    static let timeout: TimeInterval = 20
    /// Launch arguments that lay the app out right to left.
    static let rightToLeft = ["-AppleTextDirection", "YES", "-NSForceRightToLeftWritingDirection", "YES"]

    func cell(_ i: Int) -> XCUIElement { buttons["cell_\(i)"] }
    func digit(_ d: Int) -> XCUIElement { buttons["digit_\(d)"] }

    /// The mistakes pill ("Mistakes: 1 of 3"), whatever element type it is exposed as.
    var mistakesElement: XCUIElement { descendants(matching: .any)["mistakes"].firstMatch }
    var mistakesText: String { mistakesElement.label }
    var mistakes: Int { Int(mistakesText.filter(\.isNumber).prefix(1)) ?? 0 }

    func isEmpty(_ i: Int) -> Bool { cell(i).label.contains(", empty") }

    /// Launches on a fresh save file and starts a Medium game from Home
    /// (every launch opens Home; with no game it offers only New Game).
    static func launchFresh(_ extraArguments: [String] = []) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-uiTestingResetSave"] + extraArguments
        app.launch()
        XCTAssertTrue(app.buttons["home_new_game"].waitForExistence(timeout: timeout))
        XCTAssertFalse(app.buttons["home_resume"].exists, "nothing to resume on a fresh save")
        app.buttons["home_new_game"].tap()
        app.pickLevel("level_medium")
        XCTAssertTrue(app.cell(0).waitForExistence(timeout: timeout))
        return app
    }

    /// Taps a level, or "restart", in the level sheet. A tap that lands while the sheet is
    /// still sliding in can be dropped, so it is retried while the sheet stays.
    func pickLevel(_ identifier: String) {
        let level = buttons[identifier]
        XCTAssertTrue(level.waitForExistence(timeout: Self.timeout))
        // Still: a tap aimed at a row of a moving sheet can land on its neighbour.
        var last = CGRect.null
        waitUntil {
            let now = level.frame
            defer { last = now }
            return now == last
        }
        for _ in 0..<3 {
            level.tap()
            if waitForAbsence(of: element("level_sheet"), timeout: 5) { return }
        }
        XCTFail("the level sheet stayed open after tapping \(identifier)")
    }

    /// New Game → Restart this puzzle → the same game with no mistakes.
    func restartFromTheLevelSheet() {
        buttons["new_game"].tap()
        pickLevel("restart")
        waitUntil { self.mistakesText == "Mistakes: 0 of 3" }
    }

    /// The Notes switch, and whether it is on.
    var notes: XCUIElement { element("notes") }
    var notesAreOn: Bool { notes.value as? String == "1" }

    /// The system's swipe back: a drag from the leading edge at mid-height, held
    /// still before letting go, so only how far it gets decides whether it
    /// counts. `start` and `reach` are shares of the width from that edge.
    func swipeBack(from start: CGFloat = 0.005, reach: CGFloat = 0.9, fromTheRight: Bool = false) {
        func point(_ x: CGFloat) -> XCUICoordinate {
            coordinate(withNormalizedOffset: CGVector(dx: fromTheRight ? 1 - x : x, dy: 0.5))
        }
        point(start).press(forDuration: 0.05, thenDragTo: point(reach), withVelocity: .default, thenHoldForDuration: 0.3)
    }

    func waitForAbsence(of element: XCUIElement, timeout: TimeInterval) -> Bool {
        let deadline = Date().addingTimeInterval(timeout)
        while element.exists {
            if Date() > deadline { return false }
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        return true
    }

    /// Relaunches without resetting the save; Home offers Resume for a game in progress.
    static func relaunchAndResume() -> XCUIApplication {
        let app = XCUIApplication()
        app.launch()
        XCTAssertTrue(app.buttons["home_resume"].waitForExistence(timeout: timeout))
        app.buttons["home_resume"].tap()
        XCTAssertTrue(app.cell(0).waitForExistence(timeout: timeout))
        return app
    }

    /// Tries digits on empty cells until three wrong entries have been made.
    func makeThreeMistakes() {
        while mistakes < 3 {
            guard let i = (0..<81).first(where: isEmpty) else { XCTFail("no empty cell"); return }
            cell(i).tap()
            for d in 1...9 where digit(d).isEnabled {
                let before = mistakes
                digit(d).tap()
                waitUntil { self.mistakes != before || !self.isEmpty(i) }
                if mistakes >= 3 || !isEmpty(i) { break }
            }
        }
        XCTAssertTrue(element("lost_sheet").waitForExistence(timeout: Self.timeout))
    }

    /// Any element by accessibility identifier (sheets and notes are containers, not buttons).
    func element(_ identifier: String) -> XCUIElement {
        descendants(matching: .any)[identifier].firstMatch
    }

    /// Whether any element's label contains `text` (the result tiles combine label and value).
    func hasLabel(containing text: String) -> Bool {
        descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS %@", text)).firstMatch.exists
    }

    func waitUntil(_ condition: @escaping () -> Bool, file: StaticString = #filePath, line: UInt = #line) {
        let deadline = Date().addingTimeInterval(Self.timeout)
        while !condition() {
            if Date() > deadline { XCTFail("timed out", file: file, line: line); return }
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
    }
}

extension XCTestCase {
    func screenshot(_ app: XCUIApplication, _ name: String) {
        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }
}
