import Foundation

/// Forwards user intents to the Rust core and publishes the latest snapshot.
///
/// Holds no game rules. Every intent runs on one serial background queue (each
/// move writes the save file), so moves are applied in the order they were
/// made, and the result is published on the main thread.
@MainActor
final class GameModel: ObservableObject {
    static let cells = 81

    /// `nil` while the saved game is being opened.
    @Published private(set) var snapshot: GameSnapshot?
    /// True while a new puzzle is being generated.
    @Published private(set) var generating = false
    /// True while the Easy / Medium / Hard sheet is open (opened from New Game).
    @Published private(set) var levelSheetVisible = false

    /// Level of the current game, as the core reports it.
    var difficulty: Difficulty? { snapshot?.difficulty }
    /// Level to preselect in the sheet: the last one picked, as the core reports it.
    var lastDifficulty: Difficulty? { snapshot?.lastDifficulty }

    private let worker: Worker

    init(makeEngine: @escaping @Sendable () -> GameControllerProtocol) {
        worker = Worker(makeEngine: makeEngine)
        // Until Home lands (redesign task 5.1), "no game yet" starts a game at
        // the last level straight away, as Home's New Game will.
        perform { engine in
            let s = engine.snapshot()
            return s.status == .noGame ? engine.newGame(difficulty: s.lastDifficulty) : s
        }
    }

    func select(_ index: Int) {
        guard (0..<Self.cells).contains(index) else { return }
        perform { $0.select(index: UInt8(index)) }
    }

    func enter(_ digit: Int) {
        guard (1...9).contains(digit) else { return }
        perform { $0.enter(digit: UInt8(digit)) }
    }

    /// Clears the wrong digit in the selected cell (the core decides whether there is one).
    func erase() {
        perform { $0.erase() }
    }

    func restart() {
        perform { $0.restart() }
    }

    /// New Game was tapped in a popup: show the level sheet. Ignored unless the
    /// core offers New Game.
    func openLevelSheet() {
        guard let snapshot, !generating, snapshot.actions.contains(.newGame) else { return }
        levelSheetVisible = true
    }

    /// Cancel: close the sheet. The popup it came from shows again.
    func dismissLevelSheet() {
        levelSheetVisible = false
    }

    /// A level was picked: close the sheet and generate a puzzle at `level`.
    func newGame(level: Difficulty) {
        guard !generating else { return }
        generating = true
        levelSheetVisible = false
        perform { $0.newGame(difficulty: level) }
    }

    /// Resolves once every intent sent so far has been applied and published.
    func settle() async {
        await withCheckedContinuation { (done: CheckedContinuation<Void, Never>) in
            worker.queue.async {
                DispatchQueue.main.async { done.resume() }
            }
        }
    }

    private func perform(_ action: @escaping @Sendable (GameControllerProtocol) -> GameSnapshot) {
        let worker = worker
        worker.queue.async { [weak self] in
            let next = action(worker.engine)
            DispatchQueue.main.async {
                guard let self else { return }
                self.snapshot = next
                self.generating = false
            }
        }
    }
}

/// Owns the engine. Touched only on `queue`, so it is safe to share.
private final class Worker: @unchecked Sendable {
    let queue = DispatchQueue(label: "io.github.mariamikv.sudoku.engine", qos: .userInitiated)
    private let makeEngine: @Sendable () -> GameControllerProtocol
    private var cached: GameControllerProtocol?

    init(makeEngine: @escaping @Sendable () -> GameControllerProtocol) {
        self.makeEngine = makeEngine
    }

    /// Opens the saved game on first use (call only on `queue`).
    var engine: GameControllerProtocol {
        if let cached { return cached }
        let made = makeEngine()
        cached = made
        return made
    }
}
