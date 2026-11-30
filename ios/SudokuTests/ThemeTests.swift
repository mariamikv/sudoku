import UIKit
import XCTest
@testable import Sudoku

/// visual-design spec: "Colour Contrast" (every pair the colour board lists,
/// in both themes) and "Typography" (the bundled fonts load).
final class ThemeTests: XCTestCase {
    private struct Pair {
        let name: String
        let fg: Token
        let bg: Token
        let min: Double
    }

    private let pairs: [Pair] = {
        let text = 4.5, ui = 3.0
        let p = Palette.self
        return [
            Pair(name: "primary on surface", fg: p.primary, bg: p.surface, min: text),
            Pair(name: "primary on background", fg: p.primary, bg: p.background, min: text),
            Pair(name: "onPrimary on primary", fg: p.onPrimary, bg: p.primary, min: text),
            Pair(name: "thin line on surface", fg: p.boardLineThin, bg: p.surface, min: ui),
            Pair(name: "thin line on peer", fg: p.boardLineThin, bg: p.peer, min: ui),
            Pair(name: "thick line on surface", fg: p.boardLineThick, bg: p.surface, min: ui),
            Pair(name: "given on surface", fg: p.textGiven, bg: p.surface, min: text),
            Pair(name: "given on selection", fg: p.textGiven, bg: p.selection, min: text),
            Pair(name: "given on peer", fg: p.textGiven, bg: p.peer, min: text),
            Pair(name: "given on same digit", fg: p.textGiven, bg: p.sameDigit, min: text),
            Pair(name: "entry on surface", fg: p.textEntry, bg: p.surface, min: text),
            Pair(name: "entry on selection", fg: p.textEntry, bg: p.selection, min: text),
            Pair(name: "entry on peer", fg: p.textEntry, bg: p.peer, min: text),
            Pair(name: "entry on same digit", fg: p.textEntry, bg: p.sameDigit, min: text),
            Pair(name: "muted on surface", fg: p.textMuted, bg: p.surface, min: text),
            Pair(name: "muted on background", fg: p.textMuted, bg: p.background, min: text),
            Pair(name: "error on surface", fg: p.error, bg: p.surface, min: text),
            Pair(name: "error on selection", fg: p.error, bg: p.selection, min: text),
            Pair(name: "error on peer", fg: p.error, bg: p.peer, min: text),
            Pair(name: "success on surface", fg: p.success, bg: p.surface, min: text),
            Pair(name: "success on background", fg: p.success, bg: p.background, min: text),
            Pair(name: "selection outline", fg: p.primary, bg: p.selection, min: ui),
            Pair(name: "focus ring on background", fg: p.primary, bg: p.background, min: ui),
            Pair(name: "primary on tonal", fg: p.primary, bg: p.tonal, min: text),
        ]
    }()

    func testLightPairsMeetTheirMinimum() {
        for pair in pairs {
            let r = contrastRatio(pair.fg.light, pair.bg.light)
            XCTAssertGreaterThanOrEqual(r + 1e-9, pair.min, "light \(pair.name): \(r)")
        }
    }

    func testDarkPairsMeetTheirMinimum() {
        for pair in pairs {
            let r = contrastRatio(pair.fg.dark, pair.bg.dark)
            XCTAssertGreaterThanOrEqual(r + 1e-9, pair.min, "dark \(pair.name): \(r)")
        }
    }

    func testRatioMatchesWcagReferenceValues() {
        XCTAssertEqual(contrastRatio(.black, .white), 21, accuracy: 0.01)
        // Design board: primary #2B4C7E on surface #FFFCF5 is 8.4:1.
        XCTAssertEqual(contrastRatio(Palette.primary.light, Palette.surface.light), 8.4, accuracy: 0.1)
    }

    func testPlayerDigitsDifferFromGivens() {
        XCTAssertNotEqual(Palette.textEntry.light, Palette.textGiven.light)
        XCTAssertNotEqual(Palette.textEntry.dark, Palette.textGiven.dark)
    }

    func testBundledFontsLoad() {
        SudokuFonts.register()
        XCTAssertFalse(UIFont.fontNames(forFamilyName: "Inter").isEmpty, "Inter is not registered")
        XCTAssertFalse(UIFont.fontNames(forFamilyName: "Fraunces").isEmpty, "Fraunces is not registered")
        let bold = SudokuFonts.uiFont(SudokuFonts.inter, size: 20, weight: .bold)
        XCTAssertEqual(bold.familyName, "Inter")
        XCTAssertEqual(bold.pointSize, 20)
    }
}
