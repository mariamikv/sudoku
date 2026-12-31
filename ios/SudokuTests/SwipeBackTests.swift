import UIKit
import XCTest
@testable import Sudoku

/// app-shell "Swipe Back on iOS": when the system's edge swipe may start while
/// the navigation bar is hidden. `FlowTests` makes the swipe itself.
@MainActor
final class SwipeBackTests: XCTestCase {
    func testMayStartWithAScreenToGoBackTo() throws {
        let (window, nav, _) = try show(screens: 2)
        defer { window.isHidden = true }
        XCTAssertTrue(try mayStart(nav))
    }

    /// Swiping on an empty stack can freeze a `UINavigationController`.
    func testMayNotStartOnTheFirstScreen() throws {
        let (window, nav, _) = try show(screens: 1)
        defer { window.isHidden = true }
        XCTAssertFalse(try mayStart(nav))
    }

    func testMayNotStartWhileAnotherScreenIsMovingIn() throws {
        let (window, nav, _) = try show(screens: 2)
        defer { window.isHidden = true }
        nav.pushViewController(UIViewController(), animated: true)
        XCTAssertNotNil(nav.transitionCoordinator, "the push is still running")
        XCTAssertFalse(try mayStart(nav))
    }

    func testSystemDecidesAgainOnceTheScreenIsGone() throws {
        let (window, nav, helper) = try show(screens: 2)
        defer { window.isHidden = true }
        let swipe = try XCTUnwrap(nav.interactivePopGestureRecognizer)
        helper.viewDidAppear(false) // again, as after a swipe let go early

        nav.popViewController(animated: false)
        spin { swipe.delegate !== helper }
        XCTAssertNotNil(swipe.delegate, "no delegate at all would let the swipe start on Home")
        XCTAssertFalse(swipe.delegate === helper)
    }

    /// A visible stack with its bar hidden. The last screen holds the helper,
    /// as the game screen does. Returns once the helper has taken over; without
    /// that check the system's own delegate could answer in its place.
    private func show(screens count: Int) throws -> (UIWindow, UINavigationController, SwipeBackController) {
        var scene: UIWindowScene? {
            UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
        }
        spin { scene != nil }

        let helper = SwipeBackController()
        let screens = (0..<count).map { _ in UIViewController() }
        let last = screens[count - 1]
        last.addChild(helper)
        last.view.addSubview(helper.view)
        helper.didMove(toParent: last)

        let nav = UINavigationController()
        nav.setNavigationBarHidden(true, animated: false)
        nav.setViewControllers(screens, animated: false)
        let window = UIWindow(windowScene: try XCTUnwrap(scene))
        window.rootViewController = nav
        window.isHidden = false
        spin { nav.interactivePopGestureRecognizer?.delegate === helper }
        XCTAssertTrue(nav.interactivePopGestureRecognizer?.delegate === helper, "the helper has not taken over")
        return (window, nav, helper)
    }

    /// What the swipe's delegate answers when a finger starts at the edge.
    private func mayStart(_ nav: UINavigationController) throws -> Bool {
        let swipe = try XCTUnwrap(nav.interactivePopGestureRecognizer)
        return try XCTUnwrap(swipe.delegate?.gestureRecognizerShouldBegin?(swipe))
    }

    private func spin(until done: () -> Bool) {
        let deadline = Date().addingTimeInterval(5)
        while !done() && Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.02))
        }
    }
}
