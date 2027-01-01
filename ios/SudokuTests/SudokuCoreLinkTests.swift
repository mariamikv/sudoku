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

    func testControllerOpensWithNoGameThenStartsAMediumGame() {
        let controller = GameController(storageDir: dir.path)
        let first = controller.snapshot()
        XCTAssertEqual(first.status, .noGame)
        XCTAssertEqual(first.actions, [.newGame])
        XCTAssertFalse(FileManager.default.fileExists(atPath: dir.appendingPathComponent("game.json").path))

        let s = controller.newGame(difficulty: .medium)
        XCTAssertEqual(s.cells.count, 81)
        XCTAssertEqual(s.givens.count, 81)
        XCTAssertEqual(s.remaining.count, 9)
        XCTAssertEqual(s.maxMistakes, 3)
        XCTAssertEqual(s.status, .playing)
        XCTAssertEqual(s.actions, [.restart, .newGame])
        XCTAssertEqual(s.difficulty, .medium)
        XCTAssertTrue(FileManager.default.fileExists(atPath: dir.appendingPathComponent("game.json").path))
    }

    /// add-notes: notes and notes mode reach Swift, and both are in the save file.
    func testNotesAreWrittenAndSaved() throws {
        let controller = GameController(storageDir: dir.path)
        let game = controller.newGame(difficulty: .easy)
        let cell = try XCTUnwrap(game.cells.firstIndex(of: 0))
        let digit = try XCTUnwrap(game.remaining.firstIndex { $0 > 0 }) + 1

        _ = controller.select(index: UInt8(cell))
        XCTAssertTrue(controller.toggleNotesMode().notesMode)
        let noted = controller.enter(digit: UInt8(digit))
        XCTAssertEqual(noted.notes[cell], 1 << UInt16(digit - 1))
        XCTAssertEqual(noted.cells[cell], 0)
        XCTAssertEqual(noted.mistakes, 0)

        let reopened = GameController(storageDir: dir.path).snapshot()
        XCTAssertEqual(reopened.notes, noted.notes)
        XCTAssertTrue(reopened.notesMode)
    }

    func testStorageDirectoryExists() {
        var isDir: ObjCBool = false
        XCTAssertTrue(FileManager.default.fileExists(atPath: GameStorage.directory().path, isDirectory: &isDir))
        XCTAssertTrue(isDir.boolValue)
    }
}
