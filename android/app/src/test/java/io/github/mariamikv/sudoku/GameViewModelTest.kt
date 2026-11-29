package io.github.mariamikv.sudoku

import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameControllerInterface
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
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
    ) = GameSnapshot(
        cells = ByteArray(81).also { it[0] = tag.toByte() },
        givens = List(81) { false },
        selected = selected?.toUByte(),
        mistakes = mistakes.toUByte(),
        maxMistakes = 3u,
        status = status,
        actions = when (status) {
            GameStatus.PLAYING -> listOf(GameAction.RESTART)
            GameStatus.LOST -> listOf(GameAction.RESTART, GameAction.NEW_GAME)
            GameStatus.WON -> listOf(GameAction.NEW_GAME)
        },
        lastError = null,
        errorSeq = 0u,
        remaining = ByteArray(9) { 9 },
        difficulty = Difficulty.MEDIUM,
        lastDifficulty = Difficulty.MEDIUM,
    )

    /** Records calls in order and returns a canned snapshot for each. */
    private inner class FakeEngine : GameControllerInterface {
        val calls = mutableListOf<String>()
        var next = snap()
        private fun record(call: String): GameSnapshot { calls += call; return next }
        override fun enter(digit: UByte) = record("enter($digit)")
        override fun lastSaveError(): String? = null
        override fun newGame(difficulty: Difficulty) = record("newGame")
        override fun restart() = record("restart")
        override fun select(index: UByte) = record("select($index)")
        override fun snapshot() = record("snapshot")
    }

    private fun TestScope.viewModel(engine: FakeEngine) =
        GameViewModel(engineFactory = { engine }, worker = dispatcher).also { advanceUntilIdle() }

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
        vm.restart()
        advanceUntilIdle()
        assertEquals(
            listOf("snapshot", "select(40)", "enter(5)", "enter(7)", "restart"),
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

        vm.newGame()
        assertTrue(vm.state.value.generating)
        vm.newGame() // a second tap while generating is ignored
        advanceUntilIdle()

        assertFalse(vm.state.value.generating)
        assertEquals(7, vm.state.value.snapshot!!.cells[0].toInt())
        assertEquals(1, engine.calls.count { it == "newGame" })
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
}
