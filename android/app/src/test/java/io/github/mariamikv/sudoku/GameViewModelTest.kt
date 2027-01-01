package io.github.mariamikv.sudoku

import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameControllerInterface
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.core.Platform
import io.github.mariamikv.sudoku.core.PlayCountsMessage
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** ViewModel tests against a fake engine (no native library needed on the JVM). */
@OptIn(ExperimentalCoroutinesApi::class)
class GameViewModelTest {

    private val dispatcher = StandardTestDispatcher()

    @Before fun setUp() = Dispatchers.setMain(dispatcher)
    @After fun tearDown() = Dispatchers.resetMain()

    private fun snap(
        status: GameStatus = GameStatus.PLAYING,
        mistakes: Int = 0,
        selected: Int? = null,
        tag: Int = 0,
        difficulty: Difficulty = Difficulty.MEDIUM,
        lastDifficulty: Difficulty = difficulty,
        remaining: ByteArray = ByteArray(9) { 9 },
    ) = GameSnapshot(
        cells = ByteArray(81).also { it[0] = tag.toByte() },
        givens = List(81) { false },
        wrong = List(81) { false },
        selected = selected?.toUByte(),
        mistakes = mistakes.toUByte(),
        maxMistakes = 3u,
        status = status,
        actions = when (status) {
            GameStatus.PLAYING -> listOf(GameAction.RESTART, GameAction.NEW_GAME)
            GameStatus.LOST -> listOf(GameAction.RESTART, GameAction.NEW_GAME)
            GameStatus.WON, GameStatus.NO_GAME -> listOf(GameAction.NEW_GAME)
        },
        lastError = null,
        errorSeq = 0u,
        remaining = remaining,
        difficulty = difficulty,
        lastDifficulty = lastDifficulty,
    )

    /** Records calls in order and returns a canned snapshot for each. */
    private inner class FakeEngine : GameControllerInterface {
        val calls = mutableListOf<String>()
        var next = snap()
        private fun record(call: String): GameSnapshot { calls += call; return next }
        override fun enter(digit: UByte) = record("enter($digit)")
        override fun erase() = record("erase")
        override fun lastSaveError(): String? = null
        override fun newGame(difficulty: Difficulty) = record("newGame($difficulty)")
        override fun restart() = record("restart")
        override fun select(index: UByte) = record("select($index)")
        override fun snapshot() = record("snapshot")
        override fun sharingPlayCounts() = false
        override fun setSharingPlayCounts(on: Boolean) = on
        override fun nextPlayCounts(appVersion: String, platform: Platform, debug: Boolean): PlayCountsMessage? = null
        override fun playCountsDelivered(lastId: ULong) = Unit
    }

    private fun TestScope.viewModel(engine: FakeEngine) =
        GameViewModel(engineFactory = { engine }, worker = dispatcher).also { advanceUntilIdle() }

    /** app-shell "Home Actions": with no game yet the app waits on Home; nothing is generated. */
    @Test
    fun noGameAtLaunchWaitsForHome() = runTest(dispatcher) {
        val engine = FakeEngine().apply {
            next = snap(status = GameStatus.NO_GAME, lastDifficulty = Difficulty.HARD)
        }
        val vm = viewModel(engine)
        assertEquals(listOf("snapshot"), engine.calls)
        assertEquals(HomeOffer.NewGameOnly, vm.state.value.homeOffer)
    }

    @Test
    fun homeOffersResumeWithProgressWhilePlaying() = runTest(dispatcher) {
        // 43 still needed, so 38 of 81 cells hold givens or correct digits.
        val remaining = byteArrayOf(5, 5, 5, 5, 5, 5, 5, 4, 4)
        val engine = FakeEngine().apply { next = snap(difficulty = Difficulty.HARD, remaining = remaining) }
        val vm = viewModel(engine)
        assertEquals(HomeOffer.Resume(Difficulty.HARD, filled = 38), vm.state.value.homeOffer)
    }

    @Test
    fun homeOffersOnlyNewGameAfterTheGameEnds() {
        for (status in listOf(GameStatus.WON, GameStatus.LOST, GameStatus.NO_GAME)) {
            assertEquals(status.name, HomeOffer.NewGameOnly, snap(status = status).homeOffer())
        }
        assertEquals(null, GameUiState().homeOffer)
    }

    @Test
    fun loadsSavedGameOnStart() = runTest(dispatcher) {
        val engine = FakeEngine().apply { next = snap(mistakes = 2) }
        val vm = viewModel(engine)
        assertEquals(listOf("snapshot"), engine.calls)
        assertEquals(2, vm.state.value.snapshot!!.mistakes.toInt())
    }

    @Test
    fun stateIsEmptyUntilLoaded() = runTest(dispatcher) {
        val vm = GameViewModel(engineFactory = { FakeEngine() }, worker = dispatcher)
        assertNull(vm.state.value.snapshot)
        advanceUntilIdle()
        assertTrue(vm.state.value.snapshot != null)
    }

    @Test
    fun intentsRunInOrder() = runTest(dispatcher) {
        val engine = FakeEngine()
        val vm = viewModel(engine)
        vm.select(40)
        vm.enter(5)
        vm.enter(7)
        vm.erase()
        vm.restart()
        advanceUntilIdle()
        assertEquals(
            listOf("snapshot", "select(40)", "enter(5)", "enter(7)", "erase", "restart"),
            engine.calls,
        )
    }

    @Test
    fun invalidInputIsDropped() = runTest(dispatcher) {
        val engine = FakeEngine()
        val vm = viewModel(engine)
        vm.select(-1)
        vm.select(81)
        vm.enter(0)
        vm.enter(10)
        advanceUntilIdle()
        assertEquals(listOf("snapshot"), engine.calls)
    }

    @Test
    fun newGameShowsProgressThenNewSnapshot() = runTest(dispatcher) {
        val engine = FakeEngine().apply { next = snap(status = GameStatus.WON) }
        val vm = viewModel(engine)
        engine.next = snap(tag = 7)

        vm.newGame(Difficulty.EASY)
        assertTrue(vm.state.value.generating)
        vm.newGame(Difficulty.HARD) // a second tap while generating is ignored
        advanceUntilIdle()

        assertFalse(vm.state.value.generating)
        assertEquals(7, vm.state.value.snapshot!!.cells[0].toInt())
        assertEquals(listOf("newGame(EASY)"), engine.calls.filter { it.startsWith("newGame") })
    }

    /** play-counts "Sending": a new game and the end of a game are moments to send. */
    @Test
    fun tellsWhenAGameStartsOrEnds() = runTest(dispatcher) {
        var told = 0
        val engine = FakeEngine().apply { next = snap(status = GameStatus.LOST) }
        val vm = GameViewModel({ engine }, dispatcher, onGameStartedOrEnded = { told++ })
        advanceUntilIdle()
        assertEquals("opening an ended game is neither", 0, told)

        engine.next = snap(status = GameStatus.PLAYING)
        vm.newGame(Difficulty.EASY)
        advanceUntilIdle()
        assertEquals("started", 1, told)

        vm.select(3)
        vm.enter(4)
        vm.erase()
        vm.restart()
        advanceUntilIdle()
        assertEquals("moves in between", 1, told)

        engine.next = snap(status = GameStatus.WON)
        vm.enter(5)
        advanceUntilIdle()
        assertEquals("ended", 2, told)
        vm.select(3)
        advanceUntilIdle()
        assertEquals("only once", 2, told)
    }

    @Test
    fun latestSnapshotWins() = runTest(dispatcher) {
        val engine = FakeEngine()
        val vm = viewModel(engine)
        engine.next = snap(status = GameStatus.LOST, mistakes = 3)
        vm.enter(4)
        advanceUntilIdle()
        val s = vm.state.value.snapshot!!
        assertEquals(GameStatus.LOST, s.status)
        assertEquals(listOf(GameAction.RESTART, GameAction.NEW_GAME), s.actions)
    }

    // ---- add-difficulty-levels task 5.1: level sheet ----

    @Test
    fun levelsComeFromTheSnapshot() = runTest(dispatcher) {
        val engine = FakeEngine().apply {
            next = snap(difficulty = Difficulty.HARD, lastDifficulty = Difficulty.EASY)
        }
        val vm = viewModel(engine)
        assertEquals(Difficulty.HARD, vm.state.value.difficulty)
        assertEquals(Difficulty.EASY, vm.state.value.lastDifficulty)
    }

    @Test
    fun levelSheetOpensWhenTheCoreOffersNewGame() = runTest(dispatcher) {
        val engine = FakeEngine()
        val vm = viewModel(engine)
        vm.openLevelSheet() // playing: New Game is offered (redesign-paper-and-ink)
        assertTrue(vm.state.value.levelSheetVisible)
        vm.dismissLevelSheet()

        engine.next = snap(status = GameStatus.LOST, mistakes = 3)
        vm.enter(4)
        advanceUntilIdle()
        vm.openLevelSheet()
        assertTrue(vm.state.value.levelSheetVisible)
    }

    @Test
    fun cancellingTheSheetGoesBackWithoutANewGame() = runTest(dispatcher) {
        val engine = FakeEngine().apply { next = snap(status = GameStatus.WON) }
        val vm = viewModel(engine)
        vm.openLevelSheet()
        vm.dismissLevelSheet()
        advanceUntilIdle()
        assertFalse(vm.state.value.levelSheetVisible)
        assertEquals(GameStatus.WON, vm.state.value.snapshot!!.status)
        assertEquals(listOf("snapshot"), engine.calls)
    }

    @Test
    fun pickingALevelClosesTheSheetAndStartsThatLevel() = runTest(dispatcher) {
        val engine = FakeEngine().apply { next = snap(status = GameStatus.WON) }
        val vm = viewModel(engine)
        vm.openLevelSheet()
        engine.next = snap(difficulty = Difficulty.HARD)

        vm.newGame(Difficulty.HARD)
        assertFalse(vm.state.value.levelSheetVisible)
        assertTrue(vm.state.value.generating)
        advanceUntilIdle()

        assertEquals(listOf("snapshot", "newGame(HARD)"), engine.calls)
        assertEquals(Difficulty.HARD, vm.state.value.difficulty)
        assertFalse(vm.state.value.generating)
    }
}
