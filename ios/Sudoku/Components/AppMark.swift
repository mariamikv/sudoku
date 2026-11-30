import SwiftUI

/// The app mark from the design's icon board: an ink-blue tile with eight
/// outlined cells and a filled centre cell. The same in light and dark.
/// Decorative; callers label it when it stands alone.
struct AppMark: View {
    private static let ink = Color(uiColor: UIColor(hex: 0x2B4C7E))
    private static let paper = Color(uiColor: UIColor(hex: 0xF6F1E7))

    var body: some View {
        Canvas { context, size in
            let u = min(size.width, size.height) / 100
            let tile = CGRect(x: 0, y: 0, width: 100 * u, height: 100 * u)
            context.fill(Path(roundedRect: tile, cornerRadius: 24 * u), with: .color(Self.ink))
            for row in 0..<3 {
                for col in 0..<3 {
                    if row == 1 && col == 1 {
                        let centre = CGRect(x: 39.75 * u, y: 39.75 * u, width: 20.5 * u, height: 20.5 * u)
                        context.fill(Path(roundedRect: centre, cornerRadius: 5 * u), with: .color(Self.paper))
                    } else {
                        let x = CGFloat(19 + 23 * col) * u
                        let y = CGFloat(19 + 23 * row) * u
                        let cell = CGRect(x: x, y: y, width: 16 * u, height: 16 * u)
                        context.stroke(
                            Path(roundedRect: cell, cornerRadius: 3.5 * u),
                            with: .color(Self.paper),
                            lineWidth: 4.5 * u
                        )
                    }
                }
            }
        }
        .accessibilityHidden(true)
    }
}
