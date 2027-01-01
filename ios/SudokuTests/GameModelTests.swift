import XCTest
@testable import Sudoku

/// `GameModel` against a fake engine (no Rust needed for these).
@MainActor
final class GameModelTests: XCTestCase {

    func testLoadsSavedGameOnStart() async {
        let engine = FakeEngine(next: snap(mistakes: 2))
        let model = GameModel(makeEngine: { engine })
        XCTAssertNil(model.snapshot)
        await model.settle()
        XCTAssertEqual(engine.calls, ["snapshot"])
        XCTAssertEqual(model.snapshot?.mistakes, 2)
    }

    /// app-shell "Home Actions": with no game yet the app waits on Home.
    func testNoGameAtLaunchWaitsForHome() async {
        let engine = FakeEngine(next: snap(status: .noGame, lastDifficulty: .hard))
        let model = GameModel(makeEngine: { engine })
        await model.settle()
        XCTAssertEqual(engine.calls, ["snapshot"])
        XCTAssertEqual(model.homeOffer, .newGameOnly)
    }

    func testHomeOffersResumeWithProgressWhilePlaying() async {
        // 43 still needed, so 38 of 81 cells hold givens or correct digits.
        var s = snap(difficulty: .hard)
        s.remaining = Data([5, 5, 5, 5, 5, 5, 5, 4, 4])
        let engine = FakeEngine(next: s)
        let model = GameModel(makeEngine: { engine })
        await model.settle()
        XCTAssertEqual(model.homeOffer, .resume(level: .hard, filled: 38))
    }

    func testHomeOffersOnlyNewGameAfterTheGameEnds() {
        for status in [GameStatus.won, .lost, .noGame] {
            XCTAssertEqual(HomeOffer(snap(status: status)), .newGameOnly, "\(status)")
        }
    }

    func testIntentsRunInOrder() async {
        let engine = FakeEngine()
        let model = GameModel(makeEngine: { engine })
        model.select(40)
        model.enter(5)
        model.enter(7)
        model.erase()
        model.restart()
        await model.settle()
        XCTAssertEqual(engine.calls, ["snapshot", "select(40)", "enter(5)", "enter(7)", "erase", "restart"])
    }

    func testInvalidInputIsDropped() async {
        let engine = FakeEngine()
        let model = GameModel(makeEngine: { engine })
        model.select(-1)
        model.select(81)
        model.enter(0)
        model.enter(10)
        await model.settle()
        XCTAssertEqual(engine.calls, ["snapshot"])
    }

    func testNewGameShowsProgressThenNewSnapshot() async {
        let engine = FakeEngine(next: snap(status: .won))
        let model = GameModel(makeEngine: { engine })
        await model.settle()
        engine.next = snap(tag: 7)

        model.newGame(level: .easy)
        XCTAssertTrue(model.generating)
        model.newGame(level: .hard) // a second tap while generating is ignored
        await model.settle()

        XCTAssertFalse(model.generating)
        XCTAssertEqual(model.snapshot?.cells.first, 7)
        XCTAssertEqual(engine.calls.filter { $0.hasPrefix("newGame") }, ["newGame(easy)"])
    }

    func testNewGameRunsOffTheMainThread() async {
        let engine = FakeEngine(next: snap(status: .won))
        let model = GameModel(makeEngine: { engine })
        await model.settle()
        model.newGame(level: .easy)
        await model.settle()
        XCTAssertEqual(engine.mainThreadCalls, [], "engine calls must not block the UI thread")
        XCTAssertTrue(engine.calls.contains("newGame(easy)"))
    }

    /// play-counts "Sending": a new game and the end of a game are moments to send.
    func testTellsWhenAGameStartsOrEnds() async {
        var told = 0
        let engine = FakeEngine(next: snap(status: .lost))
        let model = GameModel(makeEngine: { engine }, onGameStartedOrEnded: { told += 1 })
        await model.settle()
        XCTAssertEqual(told, 0, "opening an ended game is neither")

        engine.next = snap(status: .playing)
        model.newGame(level: .easy)
        await model.settle()
        XCTAssertEqual(told, 1, "started")

        model.select(3)
        model.enter(4)
        model.erase()
        model.restart()
        await model.settle()
        XCTAssertEqual(told, 1, "moves in between")

        engine.next = snap(status: .won)
        model.enter(5)
        await model.settle()
        XCTAssertEqual(told, 2, "ended")
        model.select(3)
        await model.settle()
        XCTAssertEqual(told, 2, "only once")
    }

    func testLatestSnapshotWins() async {
        let engine = FakeEngine()
        let model = GameModel(makeEngine: { engine })
        engine.next = snap(status: .lost, mistakes: 3)
        model.enter(4)
        await model.settle()
        XCTAssertEqual(model.snapshot?.status, .lost)
        XCTAssertEqual(model.snapshot?.actions, [.restart, .newGame])
    }
}

// MARK: - Level sheet (add-difficulty-levels 6.1)

@MainActor
final class GameModelLevelTests: XCTestCase {

    func testLevelsComeFromTheSnapshot() async {
        let engine = FakeEngine(next: snap(difficulty: .hard, lastDifficulty: .easy))
        let model = GameModel(makeEngine: { engine })
        await model.settle()
        XCTAssertEqual(model.difficulty, .hard)
        XCTAssertEqual(model.lastDifficulty, .easy)
    }

    func testLevelSheetOpensWhenTheCoreOffersNewGame() async {
        let engine = FakeEngine()
        let model = GameModel(makeEngine: { engine })
        await model.settle()
        model.openLevelSheet() // playing: New Game is offered (redesign-paper-and-ink)
        XCTAssertTrue(model.levelSheetVisible)
        model.dismissLevelSheet()

        engine.next = snap(status: .lost, mistakes: 3)
        model.enter(4)
        await model.settle()
        model.openLevelSheet()
        XCTAssertTrue(model.levelSheetVisible)
    }

    func testCancellingTheSheetGoesBackWithoutANewGame() async {
        let engine = FakeEngine(next: snap(status: .won))
        let model = GameModel(makeEngine: { engine })
        await model.settle()
        model.openLevelSheet()
        model.dismissLevelSheet()
        await model.settle()
        XCTAssertFalse(model.levelSheetVisible)
        XCTAssertEqual(model.snapshot?.status, .won)
        XCTAssertEqual(engine.calls, ["snapshot"])
    }

    func testPickingALevelClosesTheSheetAndStartsThatLevel() async {
        let engine = FakeEngine(next: snap(status: .won))
        let model = GameModel(makeEngine: { engine })
        await model.settle()
        model.openLevelSheet()
        engine.next = snap(difficulty: .hard)

        model.newGame(level: .hard)
        XCTAssertFalse(model.levelSheetVisible)
        XCTAssertTrue(model.generating)
        await model.settle()

        XCTAssertEqual(engine.calls, ["snapshot", "newGame(hard)"])
        XCTAssertEqual(model.difficulty, .hard)
        XCTAssertFalse(model.generating)
    }
}

// MARK: - Fakes

func snap(
    status: GameStatus = .playing,
    mistakes: UInt8 = 0,
    selected: UInt8? = nil,
    tag: UInt8 = 0,
    difficulty: Difficulty = .medium,
    lastDifficulty: Difficulty? = nil
) -> GameSnapshot {
    var cells = Data(count: 81)
    cells[0] = tag
    let actions: [GameAction]
    switch status {
    case .playing: actions = [.restart, .newGame]
    case .lost: actions = [.restart, .newGame]
    case .won, .noGame: actions = [.newGame]
    }
    return GameSnapshot(
        cells: cells,
        givens: Array(repeating: false, count: 81),
        wrong: Array(repeating: false, count: 81),
        selected: selected,
        mistakes: mistakes,
        maxMistakes: 3,
        status: status,
        actions: actions,
        lastError: nil,
        errorSeq: 0,
        remaining: Data(repeating: 9, count: 9),
        difficulty: difficulty,
        lastDifficulty: lastDifficulty ?? difficulty
    )
}

/// Records calls in order and returns a canned snapshot for each.
final class FakeEngine: GameControllerProtocol, @unchecked Sendable {
    private let lock = NSLock()
    private var _calls: [String] = []
    private var _mainThreadCalls: [String] = []
    private var _next: GameSnapshot

    init(next: GameSnapshot = snap()) {
        _next = next
    }

    var calls: [String] { lock.withLock { _calls } }
    /// Calls that arrived on the main thread (should be none).
    var mainThreadCalls: [String] { lock.withLock { _mainThreadCalls } }
    var next: GameSnapshot {
        get { lock.withLock { _next } }
        set { lock.withLock { _next = newValue } }
    }

    private func record(_ call: String) -> GameSnapshot {
        lock.withLock {
            _calls.append(call)
            if Thread.isMainThread { _mainThreadCalls.append(call) }
            return _next
        }
    }

    func enter(digit: UInt8) -> GameSnapshot { record("enter(\(digit))") }
    func erase() -> GameSnapshot { record("erase") }
    func lastSaveError() -> String? { nil }
    func sharingPlayCounts() -> Bool { false }
    func setSharingPlayCounts(on: Bool) -> Bool { on }
    func nextPlayCounts(appVersion: String, platform: Platform, debug: Bool) -> PlayCountsMessage? { nil }
    func playCountsDelivered(lastId: UInt64) {}
    func newGame(difficulty: Difficulty) -> GameSnapshot { record("newGame(\(difficulty))") }
    func restart() -> GameSnapshot { record("restart") }
    func select(index: UInt8) -> GameSnapshot { record("select(\(index))") }
    func snapshot() -> GameSnapshot { record("snapshot") }
}
