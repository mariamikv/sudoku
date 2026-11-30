import CoreText
import SwiftUI
import UIKit

/// Bundled fonts (SIL OFL 1.1, licences next to them in Fonts/): Inter for
/// interface text and digits, Fraunces for the wordmark and titles. Both are
/// variable fonts; each weight is the same file with its `wght` axis set.
enum SudokuFonts {
    static let inter = "Inter"
    static let fraunces = "Fraunces"

    private static var registered = false

    /// Registers the bundled fonts for this process. Safe to call more than once.
    static func register() {
        guard !registered else { return }
        registered = true
        for name in ["Inter", "Fraunces"] {
            guard let url = Bundle.main.url(forResource: name, withExtension: "ttf") else { continue }
            _ = CTFontManagerRegisterFontsForURL(url as CFURL, .process, nil)
        }
    }

    enum Weight: CGFloat {
        case regular = 400
        case medium = 500
        case semibold = 600
        case bold = 700
    }

    private static let wghtAxis = 0x7767_6874 // 'wght'
    private static let opszAxis = 0x6F70_737A // 'opsz'

    /// A UIFont of `family` at `size` and `weight`. Falls back to the system
    /// font if the family is missing.
    static func uiFont(_ family: String, size: CGFloat, weight: Weight, opticalSize: CGFloat? = nil) -> UIFont {
        register()
        var axes: [Int: CGFloat] = [wghtAxis: weight.rawValue]
        if let opticalSize { axes[opszAxis] = opticalSize }
        let descriptor = UIFontDescriptor(fontAttributes: [
            .family: family,
            UIFontDescriptor.AttributeName(rawValue: kCTFontVariationAttribute as String): axes,
        ])
        return UIFont(descriptor: descriptor, size: size)
    }

    /// Scales with Dynamic Type relative to `style`, up to 200 %.
    static func scaled(_ font: UIFont, relativeTo style: UIFont.TextStyle) -> UIFont {
        UIFontMetrics(forTextStyle: style).scaledFont(for: font, maximumPointSize: font.pointSize * 2)
    }
}

/// The design's type ramp. Chrome text scales with Dynamic Type; board and
/// pad digits keep their size (the Large Content Viewer covers them).
enum SudokuType {
    static func inter(_ size: CGFloat, _ weight: SudokuFonts.Weight, relativeTo style: UIFont.TextStyle = .body) -> Font {
        Font(SudokuFonts.scaled(SudokuFonts.uiFont(SudokuFonts.inter, size: size, weight: weight), relativeTo: style) as CTFont)
    }

    static func fraunces(_ size: CGFloat, relativeTo style: UIFont.TextStyle = .largeTitle) -> Font {
        let font = SudokuFonts.uiFont(SudokuFonts.fraunces, size: size, weight: .semibold, opticalSize: 48)
        return Font(SudokuFonts.scaled(font, relativeTo: style) as CTFont)
    }

    /// Wordmark: Fraunces 600, 44.
    static var wordmark: Font { fraunces(44) }
    /// Screen title: Fraunces 600, 34.
    static var screenTitle: Font { fraunces(34) }
    /// End-of-game card title: Fraunces 600, 30.
    static var cardTitle: Font { fraunces(30, relativeTo: .title1) }
    /// Sheet title: Inter 600, 22.
    static var sheetTitle: Font { inter(22, .semibold, relativeTo: .title2) }
    /// Bar title (the level in the game header): Inter 600, 17.
    static var barTitle: Font { inter(17, .semibold, relativeTo: .headline) }
    /// Buttons: Inter 600, 17.
    static var button: Font { inter(17, .semibold, relativeTo: .headline) }
    static var body: Font { inter(17, .regular, relativeTo: .body) }
    static var secondary: Font { inter(14, .regular, relativeTo: .subheadline) }
    static var label: Font { inter(14, .semibold, relativeTo: .subheadline) }

    /// Inter at a fixed size (pad labels), not scaled by Dynamic Type.
    static func fixed(_ size: CGFloat, _ weight: SudokuFonts.Weight) -> Font {
        Font(SudokuFonts.uiFont(SudokuFonts.inter, size: size, weight: weight) as CTFont)
    }

    /// Board digits: 0.6 × cell, tabular figures; never scaled by Dynamic Type.
    static func digit(size: CGFloat, weight: SudokuFonts.Weight) -> Font {
        Font(SudokuFonts.uiFont(SudokuFonts.inter, size: size, weight: weight) as CTFont).monospacedDigit()
    }
}

/// 4pt spacing scale and corner radii from the design's type board.
enum Space {
    static let s1: CGFloat = 4
    static let s2: CGFloat = 8
    static let s3: CGFloat = 12
    static let s4: CGFloat = 16
    static let s5: CGFloat = 20
    static let s6: CGFloat = 24
    static let s7: CGFloat = 32
    static let s8: CGFloat = 48
    /// Minimum touch target on iOS.
    static let minTarget: CGFloat = 44
}

enum Radius {
    static let xs: CGFloat = 4
    static let board: CGFloat = 8
    static let key: CGFloat = 14
    static let button: CGFloat = 20
    static let sheet: CGFloat = 28
}
