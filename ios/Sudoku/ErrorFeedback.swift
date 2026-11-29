import UIKit

/// What to do when a snapshot arrives: nothing, the normal mistake feedback,
/// or the stronger game-over feedback. Decided once per wrong entry, keyed on
/// `errorSeq`, so a relaunch or a repeated snapshot never fires it again.
enum ErrorFeedback: Equatable {
    case none
    case mistake(WrongEntry)
    case gameOver(WrongEntry)

    static func react(to snapshot: GameSnapshot, handledSeq: UInt32) -> ErrorFeedback {
        guard snapshot.errorSeq != handledSeq, let error = snapshot.lastError else { return .none }
        return snapshot.status == .lost ? .gameOver(error) : .mistake(error)
    }

    var entry: WrongEntry? {
        switch self {
        case .none: return nil
        case .mistake(let e), .gameOver(let e): return e
        }
    }

    /// Plays the haptic (respects the system haptics setting).
    func play() {
        switch self {
        case .none:
            break
        case .mistake:
            UINotificationFeedbackGenerator().notificationOccurred(.error)
        case .gameOver:
            UIImpactFeedbackGenerator(style: .heavy).impactOccurred()
        }
    }
}
