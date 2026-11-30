import SwiftUI

/// Continues the launch screen (the mark on the paper / ink background) until
/// the save has been read, then leaves: the mark scales to 0.85 and everything
/// fades in 220 ms, or a 150 ms crossfade with Reduce Motion (design motion
/// list, "Splash exit").
struct LaunchOverlay: View {
    let ready: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var gone = false

    var body: some View {
        if !gone {
            ZStack {
                Palette.background.color.ignoresSafeArea()
                AppMark()
                    .frame(width: 120, height: 120)
                    .scaleEffect(ready && !reduceMotion ? 0.85 : 1)
            }
            .opacity(ready ? 0 : 1)
            .animation(.easeOut(duration: reduceMotion ? 0.15 : 0.22), value: ready)
            .allowsHitTesting(!ready)
            .accessibilityHidden(true)
            .onChange(of: ready) { isReady in
                guard isReady else { return }
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { gone = true }
            }
        }
    }
}
