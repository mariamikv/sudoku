import Foundation

/// The way to the counter.
protocol CounterConnection: Sendable {
    /// Posts `body` and returns the HTTP status. Throws if there is no answer.
    func post(_ body: String) async throws -> Int
}

/// Sends the optional play counts (play-counts spec). The core decides what is
/// counted and keeps the events until they are delivered; this class only
/// carries its messages to the counter. Nothing here holds up a move or shows an
/// error: what can't be sent waits for the next moment to try.
///
/// The same as Android's `PlayCounts`.
@MainActor
final class PlayCounts: ObservableObject {
    /// The player's choice. `nil` until it has been read, and in builds without a counter address.
    @Published private(set) var sharing: Bool?

    private let makeEngine: @Sendable () -> GameControllerProtocol
    private let connection: CounterConnection?
    private let appVersion: String
    private let debug: Bool
    private let tryTime: Duration

    /// Engine calls run here: one at a time and in order, and never on the queue that plays the moves.
    /// Not at a lower priority: a move waits while the engine stores a change made here.
    private let queue = DispatchQueue(label: "io.github.mariamikv.sudoku.playcounts", qos: .userInitiated)
    private var sending: Task<Void, Never>?
    private var again = false
    /// How often the player has used the switch, so that an older answer can't move it back.
    private var choices = 0

    /// - Parameter connection: `nil` in a build without a counter address. Then there is
    ///   no switch, and sharing is turned off if it was left on.
    init(
        makeEngine: @escaping @Sendable () -> GameControllerProtocol,
        connection: CounterConnection?,
        appVersion: String,
        debug: Bool,
        tryTime: Duration = .seconds(10)
    ) {
        self.makeEngine = makeEngine
        self.connection = connection
        self.appVersion = appVersion
        self.debug = debug
        self.tryTime = tryTime
    }

    /// The app was launched or came back to the front.
    func onAppInFront() {
        if connection == nil {
            core({ engine -> Void in
                if engine.sharingPlayCounts() { _ = engine.setSharingPlayCounts(on: false) }
            }, then: { _ in })
        } else {
            let before = choices
            core({ $0.sharingPlayCounts() }, then: { on in
                if before == self.choices { self.sharing = on }
                self.send()
            })
        }
    }

    func onGameStartedOrEnded() {
        send()
    }

    /// The switch in Settings. Off also cancels a message on its way.
    func setSharing(_ on: Bool) {
        guard connection != nil else { return }
        if !on {
            sharing = false
            sending?.cancel()
        }
        choices += 1
        let mine = choices
        core({ $0.setSharingPlayCounts(on: on) }, then: { now in
            if mine == self.choices { self.sharing = now }
        })
    }

    private func send() {
        guard let connection, sharing == true else { return }
        if let sending, !sending.isCancelled {
            again = true
            return
        }
        let cancelled = sending
        sending = Task {
            await cancelled?.value
            repeat {
                again = false
                var more = true
                while more { more = await sendNext(over: connection) }
            } while again && !Task.isCancelled
            // A cancelled one stays, so that the next one waits for its end.
            if !Task.isCancelled { sending = nil }
        }
    }

    /// Sends one message. True if it is dealt with and the next one can go.
    private func sendNext(over connection: CounterConnection) async -> Bool {
        let appVersion = appVersion
        let debug = debug
        let next = await core { $0.nextPlayCounts(appVersion: appVersion, platform: .ios, debug: debug) }
        guard let message = next, !Task.isCancelled else { return false }
        guard let status = await answer(to: message.body, over: connection),
              Self.isFinal(status), !Task.isCancelled else { return false }
        await core { $0.playCountsDelivered(lastId: message.lastId) }
        return true
    }

    /// The HTTP status, or `nil` if there is none in time.
    private func answer(to body: String, over connection: CounterConnection) async -> Int? {
        let tryTime = tryTime
        return await withTaskGroup(of: Int?.self) { group in
            group.addTask { try? await connection.post(body) }
            group.addTask {
                try? await Task.sleep(for: tryTime)
                return nil
            }
            let first: Int? = await group.next() ?? nil
            group.cancelAll()
            return first
        }
    }

    /// Stored, or refused in a way that sending the same message again can't change.
    private static func isFinal(_ status: Int) -> Bool {
        (200..<300).contains(status) || ((400..<500).contains(status) && status != 429)
    }

    /// Runs `call` on `queue`, in the order of the calls, and hands the result to the main thread.
    private func core<T: Sendable>(
        _ call: @escaping @Sendable (GameControllerProtocol) -> T,
        then done: @escaping @MainActor (T) -> Void
    ) {
        let makeEngine = makeEngine
        queue.async {
            let result = call(makeEngine())
            DispatchQueue.main.async { done(result) }
        }
    }

    private func core<T: Sendable>(_ call: @escaping @Sendable (GameControllerProtocol) -> T) async -> T {
        await withCheckedContinuation { continuation in
            core(call, then: { continuation.resume(returning: $0) })
        }
    }
}
