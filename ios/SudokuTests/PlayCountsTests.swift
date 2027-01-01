import Combine
import XCTest
@testable import Sudoku

/// play-counts "Sending", "Turning Sharing Off" and "Builds Without a Counter
/// Address", with a fake core and a fake counter. The same cases as Android's `PlayCountsTest`.
@MainActor
final class PlayCountsTests: XCTestCase {

    private func playCounts(
        _ core: FakeCore, _ connection: CounterConnection?, tryTime: Duration = .seconds(10)
    ) -> PlayCounts {
        PlayCounts(makeEngine: { core }, connection: connection, appVersion: "1.0", debug: true, tryTime: tryTime)
    }

    private func eventually(
        _ what: String, file: StaticString = #filePath, line: UInt = #line, until condition: () -> Bool
    ) async {
        let deadline = Date().addingTimeInterval(30)
        while !condition() {
            if Date() > deadline { XCTFail("timed out: \(what)", file: file, line: line); return }
            try? await Task.sleep(nanoseconds: 2_000_000)
        }
    }

    /// Long enough for a wrong extra message to show up.
    private func pause() async { try? await Task.sleep(nanoseconds: 100_000_000) }

    func testTheSwitchShowsTheCoresChoice() async {
        for on in [true, false] {
            let counts = playCounts(FakeCore(on: on), FakeConnection())
            XCTAssertNil(counts.sharing, "unknown until read")
            counts.onAppInFront()
            await eventually("the choice") { counts.sharing == on }
        }
    }

    func testNothingIsSentWhileOff() async {
        let connection = FakeConnection()
        let counts = playCounts(FakeCore(on: false, waiting: [1]), connection)
        counts.onAppInFront()
        counts.onGameStartedOrEnded()
        await eventually("the choice") { counts.sharing == false }
        counts.onGameStartedOrEnded()
        await pause()
        XCTAssertEqual(connection.posts, [])
    }

    func testWaitingMessagesAreSentInOrderWhenTheAppComesToTheFront() async {
        let core = FakeCore(on: true, waiting: [1, 2, 3])
        let connection = FakeConnection()
        playCounts(core, connection).onAppInFront()
        await eventually("all sent") { core.waiting.isEmpty }
        XCTAssertEqual(connection.posts, ["1", "2", "3"])
        XCTAssertEqual(core.asked.first, "1.0 ios true")
        XCTAssertFalse(core.calledOnMainThread, "engine calls must not block the UI thread")
    }

    func testAStartedOrEndedGameIsSentToo() async {
        let core = FakeCore(on: true)
        let connection = FakeConnection()
        let counts = playCounts(core, connection)
        counts.onAppInFront()
        await eventually("the choice") { counts.sharing == true }
        core.add(1)
        counts.onGameStartedOrEnded()
        await eventually("sent") { connection.posts == ["1"] && core.waiting.isEmpty }
    }

    func testAnAnswerThatCannotGetBetterRemovesTheEvents() async {
        for status in [200, 204, 400, 404, 413] {
            let core = FakeCore(on: true, waiting: [1])
            playCounts(core, FakeConnection { status }).onAppInFront()
            await eventually("\(status) removes them") { core.waiting.isEmpty }
        }
    }

    func testAnyOtherResultKeepsThemForTheNextTry() async {
        let results: [@MainActor () async throws -> Int] = [
            { 429 }, { 500 }, { 503 }, { 301 }, { throw URLError(.notConnectedToInternet) },
        ]
        for (i, result) in results.enumerated() {
            let core = FakeCore(on: true, waiting: [1, 2])
            let connection = FakeConnection(result)
            let counts = playCounts(core, connection)
            counts.onAppInFront()
            await eventually("result \(i)") { connection.posts.count == 1 }
            await pause()
            XCTAssertEqual(core.waiting, [1, 2], "result \(i)")
            XCTAssertEqual(connection.posts, ["1"], "result \(i): one try")

            connection.answer = { 204 }
            counts.onAppInFront()
            await eventually("result \(i): next try") { core.waiting.isEmpty }
        }
    }

    func testATryEndsAfterItsTime() async {
        let core = FakeCore(on: true, waiting: [1])
        let connection = FakeConnection { try await never() }
        playCounts(core, connection, tryTime: .milliseconds(50)).onAppInFront()
        await eventually("the try") { connection.posts.count == 1 }
        await eventually("its end") { connection.open == 0 }
        XCTAssertEqual(core.waiting, [1])
    }

    func testOneMessageAtATimeAndEventsInBetweenAreNotForgotten() async {
        let core = FakeCore(on: true, waiting: [1])
        let gate = Gate()
        let connection = FakeConnection {
            try await gate.wait()
            return 204
        }
        let counts = playCounts(core, connection)
        counts.onAppInFront()
        await eventually("the first") { connection.open == 1 }
        core.add(2)
        counts.onGameStartedOrEnded()
        counts.onGameStartedOrEnded()
        await pause()
        XCTAssertEqual(connection.posts, ["1"], "the second waits for the first")
        gate.isOpen = true
        await eventually("both") { core.waiting.isEmpty }
        XCTAssertEqual(connection.posts, ["1", "2"])
        XCTAssertEqual(connection.mostOpen, 1)
    }

    func testAGameThatEndsDuringAFailingTryIsTriedAfterIt() async {
        let core = FakeCore(on: true, waiting: [1])
        let gate = Gate()
        let connection = FakeConnection {
            try await gate.wait()
            throw URLError(.notConnectedToInternet)
        }
        let counts = playCounts(core, connection)
        counts.onAppInFront()
        await eventually("the first") { connection.open == 1 }
        counts.onGameStartedOrEnded()
        connection.answer = { 204 }
        gate.isOpen = true
        await eventually("the second") { core.waiting.isEmpty }
        XCTAssertEqual(connection.posts, ["1", "1"])
    }

    func testTurningOffCancelsTheMessageOnItsWay() async {
        let core = FakeCore(on: true, waiting: [1])
        let connection = FakeConnection { try await never() }
        let counts = playCounts(core, connection)
        counts.onAppInFront()
        await eventually("the message") { connection.open == 1 }
        counts.setSharing(false)
        XCTAssertEqual(counts.sharing, false, "at once")
        await eventually("cancelled") { connection.open == 0 && !core.on }
        XCTAssertEqual(counts.sharing, false)
    }

    func testTurningOnAfterACancelledMessageSendsAgain() async {
        let core = FakeCore(on: true, waiting: [1])
        let connection = FakeConnection { try await never() }
        let counts = playCounts(core, connection)
        counts.onAppInFront()
        await eventually("the message") { connection.open == 1 }
        counts.setSharing(false)
        counts.setSharing(true)
        await eventually("on again") { counts.sharing == true }
        connection.answer = { 204 }
        core.add(2)
        counts.onGameStartedOrEnded()
        await eventually("sent") { connection.posts == ["1", "2"] && core.waiting.isEmpty }
    }

    func testTheSwitchDoesNotJumpBackWhenTurnedOffWhileTheChoiceIsRead() async {
        let core = FakeCore(on: true)
        let counts = playCounts(core, FakeConnection())
        var shown: [Bool?] = []
        let watching = counts.$sharing.sink { shown.append($0) }
        counts.onAppInFront()
        counts.setSharing(false)
        await eventually("off") { !core.on }
        await pause()
        XCTAssertFalse(shown.contains(true), "\(shown)")
        watching.cancel()
    }

    func testTheSwitchStaysOffWhenTheChoiceCannotBeStored() async {
        let core = FakeCore(on: false, canStore: false)
        let counts = playCounts(core, FakeConnection())
        counts.onAppInFront()
        await eventually("the choice") { counts.sharing == false }
        counts.setSharing(true)
        await eventually("the attempt") { core.switched == [true] }
        await pause()
        XCTAssertEqual(counts.sharing, false)
    }

    func testWithoutAnAddressSharingIsTurnedOffAndThereIsNoSwitch() async {
        let core = FakeCore(on: true, waiting: [1])
        let counts = playCounts(core, nil)
        counts.onAppInFront()
        counts.onGameStartedOrEnded()
        await eventually("off") { !core.on }
        await pause()
        XCTAssertNil(counts.sharing)
        XCTAssertEqual(core.asked, [], "never asks for a message")
    }
}

/// From the switch to the counter with the real core, across a relaunch.
@MainActor
final class PlayCountsWithTheRealCoreTests: XCTestCase {
    func testOnlyGamesAfterTurningOnAreSentAndOffDeletesTheFile() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let file = dir.appendingPathComponent("play_counts.json").path
        let connection = FakeConnection()
        func launch() -> (GameController, PlayCounts) {
            let core = GameController(storageDir: dir.path)
            let counts = PlayCounts(makeEngine: { core }, connection: connection, appVersion: "1.0", debug: true)
            counts.onAppInFront()
            return (core, counts)
        }
        func until(_ condition: () -> Bool) async {
            for _ in 0..<10_000 where !condition() { try? await Task.sleep(nanoseconds: 2_000_000) }
        }

        let (core, counts) = launch()
        await until { counts.sharing == false }
        _ = core.newGame(difficulty: .hard)
        XCTAssertFalse(FileManager.default.fileExists(atPath: file))

        counts.setSharing(true)
        await until { counts.sharing == true }
        _ = core.newGame(difficulty: .easy)
        counts.onGameStartedOrEnded()
        await until { !connection.posts.isEmpty }
        XCTAssertEqual(connection.posts, [
            #"{"app":"1.0","platform":"ios","debug":true,"#
                + #""counts":[{"level":"easy","event":"started","mistakes":0,"retry":false}]}"#,
        ])

        // Delivered and stored, so the first engine doesn't write the file again.
        await until { core.nextPlayCounts(appVersion: "1.0", platform: .ios, debug: true) == nil }

        let (_, relaunched) = launch()
        await until { relaunched.sharing == true }
        XCTAssertEqual(relaunched.sharing, true)
        relaunched.setSharing(false)
        await until { !FileManager.default.fileExists(atPath: file) }
        XCTAssertFalse(FileManager.default.fileExists(atPath: file))
    }
}

/// play-counts "Message Content": what a request says, and the counter's address.
final class HTTPCounterConnectionTests: XCTestCase {
    private let url = URL(string: "https://counter.invalid/v1/counts")!

    override func setUp() { StubCounter.reset() }

    private func connection() -> HTTPCounterConnection {
        HTTPCounterConnection(url: url, appVersion: "1.0", protocolClasses: [StubCounter.self])
    }

    func testPostsTheBodyAndNothingAboutThePhone() async throws {
        let status = try await connection().post(#"{"a":1}"#)
        XCTAssertEqual(status, 204)
        let (request, body) = try XCTUnwrap(StubCounter.requests.first)
        XCTAssertEqual(request.httpMethod, "POST")
        XCTAssertEqual(request.url, url)
        XCTAssertEqual(body, #"{"a":1}"#)
        XCTAssertEqual(request.value(forHTTPHeaderField: "User-Agent"), "Sudoku/1.0")
        XCTAssertEqual(request.value(forHTTPHeaderField: "Content-Type"), "application/json")
        XCTAssertEqual(request.value(forHTTPHeaderField: "Accept-Language"), "*", "not the phone's languages")
        XCTAssertNil(request.value(forHTTPHeaderField: "Cookie"))
        XCTAssertFalse(request.httpShouldHandleCookies)
    }

    func testReturnsRefusalsAsTheirStatus() async throws {
        StubCounter.status = 400
        let status = try await connection().post("{}")
        XCTAssertEqual(status, 400)
    }

    func testDoesNotFollowARedirect() {
        XCTAssertTrue(StayHere().responds(to: NSSelectorFromString(
            "URLSession:task:willPerformHTTPRedirection:newRequest:completionHandler:"
        )), "URLSession finds it")
        let session = URLSession(configuration: .ephemeral)
        let task = session.dataTask(with: url)
        let answered = expectation(description: "answered")
        StayHere().urlSession(
            session, task: task,
            willPerformHTTPRedirection: HTTPURLResponse(url: url, statusCode: 307, httpVersion: nil, headerFields: nil)!,
            newRequest: URLRequest(url: URL(string: "https://elsewhere.invalid")!)
        ) { next in
            XCTAssertNil(next)
            answered.fulfill()
        }
        wait(for: [answered], timeout: 1)
        session.invalidateAndCancel()
    }

    func testTheAddressIsAHostOrNothing() {
        XCTAssertEqual(
            HTTPCounterConnection.url(host: "counts.example.workers.dev")?.absoluteString,
            "https://counts.example.workers.dev/v1/counts"
        )
        for host in [nil, "", " ", "https://counts.example", "counts.example/v1", "$(SUDOKU_PLAY_COUNTS_HOST)"] {
            XCTAssertNil(HTTPCounterConnection.url(host: host), host ?? "nil")
        }
    }
}

/// iOS reads the privacy manifest from the app's top folder.
final class PrivacyManifestTests: XCTestCase {
    func testDeclaresPlayCountsAsNotLinkedAndNotTracking() throws {
        let url = try XCTUnwrap(Bundle.main.url(forResource: "PrivacyInfo", withExtension: "xcprivacy"))
        let plist = try PropertyListSerialization.propertyList(from: Data(contentsOf: url), format: nil)
        let manifest = try XCTUnwrap(plist as? [String: Any])
        XCTAssertEqual(manifest["NSPrivacyTracking"] as? Bool, false)
        let collected = try XCTUnwrap(manifest["NSPrivacyCollectedDataTypes"] as? [[String: Any]])
        XCTAssertEqual(collected.count, 1)
        XCTAssertEqual(
            collected[0]["NSPrivacyCollectedDataType"] as? String, "NSPrivacyCollectedDataTypeProductInteraction"
        )
        XCTAssertEqual(collected[0]["NSPrivacyCollectedDataTypeLinked"] as? Bool, false)
        XCTAssertEqual(collected[0]["NSPrivacyCollectedDataTypeTracking"] as? Bool, false)
    }
}

// MARK: - Fakes

/// A connection that gets no answer until it is cancelled.
private func never() async throws -> Int {
    try await Task.sleep(nanoseconds: 60_000_000_000)
    return 204
}

/// Holds an answer back until the test opens it.
@MainActor
private final class Gate {
    var isOpen = false
    func wait() async throws {
        while !isOpen { try await Task.sleep(nanoseconds: 2_000_000) }
    }
}

/// The core's part: messages "1", "2", … wait until they are delivered.
private final class FakeCore: GameControllerProtocol, @unchecked Sendable {
    private let lock = NSLock()
    private let canStore: Bool
    private var _on: Bool
    private var _waiting: [UInt64]
    private var _asked: [String] = []
    private var _switched: [Bool] = []
    private var _calledOnMainThread = false

    init(on: Bool, waiting: [UInt64] = [], canStore: Bool = true) {
        _on = on
        _waiting = waiting
        self.canStore = canStore
    }

    var on: Bool { lock.withLock { _on } }
    var waiting: [UInt64] { lock.withLock { _waiting } }
    /// What each message was asked for with: version, platform, debug.
    var asked: [String] { lock.withLock { _asked } }
    var switched: [Bool] { lock.withLock { _switched } }
    var calledOnMainThread: Bool { lock.withLock { _calledOnMainThread } }
    func add(_ id: UInt64) { lock.withLock { _waiting.append(id) } }

    private func call<T>(_ body: () -> T) -> T {
        lock.withLock {
            if Thread.isMainThread { _calledOnMainThread = true }
            return body()
        }
    }

    func sharingPlayCounts() -> Bool { call { _on } }

    func setSharingPlayCounts(on: Bool) -> Bool {
        call {
            _switched.append(on)
            _on = on && canStore
            if !on { _waiting = [] }
            return _on
        }
    }

    func nextPlayCounts(appVersion: String, platform: Platform, debug: Bool) -> PlayCountsMessage? {
        call {
            _asked.append("\(appVersion) \(platform) \(debug)")
            return _waiting.first.map { PlayCountsMessage(body: "\($0)", lastId: $0) }
        }
    }

    func playCountsDelivered(lastId: UInt64) { call { _waiting.removeAll { $0 <= lastId } } }

    func enter(digit: UInt8) -> GameSnapshot { snap() }
    func erase() -> GameSnapshot { snap() }
    func lastSaveError() -> String? { nil }
    func newGame(difficulty: Difficulty) -> GameSnapshot { snap() }
    func restart() -> GameSnapshot { snap() }
    func select(index: UInt8) -> GameSnapshot { snap() }
    func snapshot() -> GameSnapshot { snap() }
}

@MainActor
private final class FakeConnection: CounterConnection {
    private(set) var posts: [String] = []
    private(set) var open = 0
    private(set) var mostOpen = 0
    var answer: @MainActor () async throws -> Int

    init(_ answer: @escaping @MainActor () async throws -> Int = { 204 }) {
        self.answer = answer
    }

    func post(_ body: String) async throws -> Int {
        posts.append(body)
        open += 1
        mostOpen = max(mostOpen, open)
        defer { open -= 1 }
        return try await answer()
    }
}

/// Answers every request itself, so these tests never use the network.
private final class StubCounter: URLProtocol {
    static var status = 204
    static var requests: [(URLRequest, String)] = []

    static func reset() {
        status = 204
        requests = []
    }

    override class func canInit(with request: URLRequest) -> Bool { true }
    override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }
    override func stopLoading() {}

    override func startLoading() {
        Self.requests.append((request, Self.body(of: request)))
        let response = HTTPURLResponse(url: request.url!, statusCode: Self.status, httpVersion: nil, headerFields: nil)!
        client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
        client?.urlProtocolDidFinishLoading(self)
    }

    /// URLSession hands the body to a protocol as a stream.
    private static func body(of request: URLRequest) -> String {
        if let data = request.httpBody { return String(decoding: data, as: UTF8.self) }
        guard let stream = request.httpBodyStream else { return "" }
        stream.open()
        defer { stream.close() }
        var data = Data()
        var buffer = [UInt8](repeating: 0, count: 1024)
        while true {
            let count = stream.read(&buffer, maxLength: buffer.count)
            if count <= 0 { return String(decoding: data, as: UTF8.self) }
            data.append(contentsOf: buffer[0..<count])
        }
    }
}
