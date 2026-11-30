import SwiftUI
import UIKit

/// One colour token with its light and dark value (design.md §7).
struct Token {
    let light: UIColor
    let dark: UIColor

    init(_ light: UInt32, _ dark: UInt32, lightAlpha: CGFloat = 1, darkAlpha: CGFloat = 1) {
        self.light = UIColor(hex: light, alpha: lightAlpha)
        self.dark = UIColor(hex: dark, alpha: darkAlpha)
    }

    /// Follows the trait collection, so the app's light / dark choice applies at once.
    var ui: UIColor {
        let light = light, dark = dark
        return UIColor { $0.userInterfaceStyle == .dark ? dark : light }
    }

    var color: Color { Color(uiColor: ui) }
}

/// "Paper and ink" colour tokens from the design's colour board. A fixed
/// palette: the same on every device.
enum Palette {
    static let background = Token(0xF6F1E7, 0x14120E)
    static let surface = Token(0xFFFCF5, 0x1E1B16)
    /// Raised rows and sheet content in dark mode; equals surface in light.
    static let raised = Token(0xFFFCF5, 0x24211B)
    static let primary = Token(0x2B4C7E, 0xA9C2EE)
    static let primaryPressed = Token(0x1F3A63, 0x8EAADC)
    static let onPrimary = Token(0xFFFFFF, 0x0F2140)
    static let tonal = Token(0xE3E8F0, 0x2C3444)
    static let boardLineThin = Token(0x857B6A, 0x7F7567)
    static let boardLineThick = Token(0x2A251F, 0xD9D0C0)
    static let textGiven = Token(0x1F1B16, 0xF1EADC)
    static let textEntry = Token(0x2B4C7E, 0xA9C2EE)
    static let textMuted = Token(0x5F574B, 0xB3A996)
    static let selection = Token(0xD6E1F2, 0x2E405F)
    static let peer = Token(0xECE5D6, 0x2A261F)
    static let sameDigit = Token(0xC3D3EC, 0x32466A)
    static let error = Token(0xA8261C, 0xF7B7B0)
    static let success = Token(0x2D6A3E, 0x93CFA0)
    static let rule = Token(0xE2DACB, 0x36312A)
    static let note = Token(0xF1EBDD, 0x2A261F)
    static let track = Token(0xECE5D6, 0x2A261F)
    static let handle = Token(0x857B6A, 0x8C8272)
    static let scrim = Token(0x1F1B16, 0x000000, lightAlpha: 0.45, darkAlpha: 0.6)
    static let disabledBackground = Token(0xE6E0D4, 0x2A261F)
    static let disabledText = Token(0x857B6A, 0x8C8272)
    static let disabledBorder = Token(0xC9C1B2, 0x4A443A)
}

extension UIColor {
    convenience init(hex: UInt32, alpha: CGFloat = 1) {
        self.init(
            red: CGFloat((hex >> 16) & 0xFF) / 255,
            green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255,
            alpha: alpha
        )
    }
}

/// WCAG 2.x contrast ratio between two opaque colours (1 to 21).
func contrastRatio(_ a: UIColor, _ b: UIColor) -> Double {
    let la = relativeLuminance(a), lb = relativeLuminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
}

private func relativeLuminance(_ color: UIColor) -> Double {
    var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, a: CGFloat = 0
    color.getRed(&r, green: &g, blue: &b, alpha: &a)
    func channel(_ v: CGFloat) -> Double {
        let s = Double(v)
        return s <= 0.04045 ? s / 12.92 : pow((s + 0.055) / 1.055, 2.4)
    }
    return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}
