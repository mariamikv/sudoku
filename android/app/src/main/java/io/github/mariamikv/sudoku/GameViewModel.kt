package io.github.mariamikv.sudoku

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameControllerInterface
import io.github.mariamikv.sudoku.core.GameSnapshot
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** What the screen renders. */
data class GameUiState(
    /** `null` while the saved game is being opened. */
    val snapshot: GameSnapshot? = null,
    /** True while a new puzzle is being generated. */
    val generating: Boolean = false,
)

/**
 * Forwards user intents to the Rust core and exposes the latest snapshot.
 *
 * The ViewModel contains no game rules. Every intent runs on one serial
 * background worker (each move writes the save file), so moves are applied in
 * the order they were made.
 */
class GameViewModel(
    engineFactory: () -> GameControllerInterface,
    private val worker: CoroutineDispatcher = Dispatchers.IO.limitedParallelism(1),
) : ViewModel() {

    private val _state = MutableStateFlow(GameUiState())
    val state: StateFlow<GameUiState> = _state.asStateFlow()

    private val engine: Deferred<GameControllerInterface> =
        viewModelScope.async(worker) { engineFactory() }

    init {
        perform { snapshot() }
    }

    fun select(index: Int) {
        if (index in 0 until CELLS) perform { select(index.toUByte()) }
    }

    fun enter(digit: Int) {
        if (digit in 1..9) perform { enter(digit.toUByte()) }
    }

    fun restart() = perform { restart() }

    fun newGame() {
        if (_state.value.generating) return
        _state.update { it.copy(generating = true) }
        // Until the level picker lands (task 5.x), repeat the last level picked.
        val level = _state.value.snapshot?.lastDifficulty ?: Difficulty.MEDIUM
        perform { newGame(level) }
    }

    private fun perform(action: GameControllerInterface.() -> GameSnapshot) {
        viewModelScope.launch {
            val snapshot = withContext(worker) { engine.await().action() }
            _state.value = GameUiState(snapshot = snapshot, generating = false)
        }
    }

    companion object {
        const val CELLS = 81
    }
}
