import SwiftUI
import UIKit

/// Lets the system's swipe back start on a screen that hides the navigation
/// bar (app-shell spec, "Swipe Back on iOS"). iOS refuses it there, so while
/// the screen is showing this answers in place of the system's own delegate.
/// The rest stays with iOS and SwiftUI: following the finger, cancelling,
/// right-to-left, and emptying the navigation path.
struct SwipeBack: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> SwipeBackController { SwipeBackController() }
    func updateUIViewController(_ controller: SwipeBackController, context: Context) {}
}

final class SwipeBackController: UIViewController, UIGestureRecognizerDelegate {
    private weak var swipe: UIGestureRecognizer?
    private weak var systemDelegate: UIGestureRecognizerDelegate?

    /// Also called when a swipe is let go early and the screen comes back.
    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        guard let swipe = navigationController?.interactivePopGestureRecognizer, swipe.delegate !== self else { return }
        self.swipe = swipe
        systemDelegate = swipe.delegate
        swipe.delegate = self
    }

    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)
        if let swipe, swipe.delegate === self { swipe.delegate = systemDelegate }
    }

    /// Only with a screen to go back to, and not while a push or pop is still
    /// running: either can freeze the navigation controller.
    func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        guard let navigationController else { return false }
        return navigationController.viewControllers.count > 1 && navigationController.transitionCoordinator == nil
    }
}
