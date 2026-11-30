import XCTest
@testable import Sudoku

/// Proves the Rust static library links into the app and runs on the simulator.
final class SudokuCoreLinkTests: XCTestCase {
    private var dir: URL!

    override func setUpWithError() throws {
        dir = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: dir)
    }

    func testControllerOpensAFreshMediumGame() {
        let controller = GameController(storageDir: dir.path)
        let s = controller.snapshot()
        XCTAssertEqual(s.cells.count, 81)
        XCTAssertEqual(s.givens.count, 81)
        XCTAssertEqual(s.remaining.count, 9)
        XCTAssertEqual(s.maxMistakes, 3)
        XCTAssertEqual(s.status, .playing)
        XCTAssertEqual(s.actions, [.restart, .newGame])
        XCTAssertEqual(s.difficulty, .medium)
        XCTAssertTrue(FileManager.default.fileExists(atPath: dir.appendingPathComponent("game.json").path))
    }

    func testStorageDirectoryExists() {
        var isDir: ObjCBool = false
        XCTAssertTrue(FileManager.default.fileExists(atPath: GameStorage.directory().path, isDirectory: &isDir))
        XCTAssertTrue(isDir.boolValue)
    }
}
