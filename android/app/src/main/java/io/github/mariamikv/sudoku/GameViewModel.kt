package io.github.mariamikv.sudoku

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameControllerInterface
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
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
    /** True while the Easy / Medium / Hard sheet is open (opened from New Game). */
    val levelSheetVisible: Boolean = false,
) {
    /** Level of the current game, as the core reports it. */
    val difficulty: Difficulty? get() = snapshot?.difficulty

    /** Level to preselect in the sheet: the last one picked, as the core reports it. */
    val lastDifficulty: Difficulty? get() = snapshot?.lastDifficulty

    /** What Home offers; `null` while the save is being opened. */
    val homeOffer: HomeOffer? get() = snapshot?.homeOffer()
}

/** Home's game buttons (app-shell spec, "Home Actions"). */
sealed interface HomeOffer {
    /** A game is in progress: Resume (primary) with its progress, plus New Game. */
    data class Resume(val level: Difficulty, val filled: Int) : HomeOffer

    /** No game, or it has ended: only New Game. */
    data object NewGameOnly : HomeOffer
}

/** Decided from the status alone. Filled = givens and correct digits (81 − what is still needed). */
fun GameSnapshot.homeOffer(): HomeOffer =
    if (status == GameStatus.PLAYING) {
        HomeOffer.Resume(difficulty, filled = 81 - remaining.sumOf { it.toInt() })
    } else {
        HomeOffer.NewGameOnly
    }

/**
 * Forwards user intents to the Rust core and exposes the latest snapshot.
 *
 * The ViewModel contains no game rules. Every intent runs on one serial
 * background worker (each move writes the save file), so moves are applied in
 * the order they were made.
 *
 * [onGameStartedOrEnded] is called on the main thread after a new game starts and
 * after a game is solved or lost: the moments to send play counts.
 */
class GameViewModel(
    engineFactory: () -> GameControllerInterface,
    private val worker: CoroutineDispatcher = Dispatchers.IO.limitedParallelism(1),
    private val onGameStartedOrEnded: () -> Unit = {},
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

    /** Clears the wrong digit in the selected cell (the core decides whether there is one). */
    fun erase() = perform { erase() }

    fun restart() = perform { restart() }

    /** New Game was tapped in a popup: show the level sheet. Ignored unless the core offers New Game. */
    fun openLevelSheet() {
        val snapshot = _state.value.snapshot ?: return
        if (_state.value.generating || GameAction.NEW_GAME !in snapshot.actions) return
        _state.update { it.copy(levelSheetVisible = true) }
    }

    /** Cancel: close the sheet. The popup it came from shows again. */
    fun dismissLevelSheet() = _state.update { it.copy(levelSheetVisible = false) }

    /** A level was picked: close the sheet and generate a puzzle at [level]. */
    fun newGame(level: Difficulty) {
        if (_state.value.generating) return
        _state.update { it.copy(generating = true, levelSheetVisible = false) }
        perform(started = true) { newGame(level) }
    }

    private fun perform(started: Boolean = false, action: GameControllerInterface.() -> GameSnapshot) {
        viewModelScope.launch {
            val snapshot = withContext(worker) { engine.await().action() }
            val wasPlaying = _state.value.snapshot?.status == GameStatus.PLAYING
            _state.update { it.copy(snapshot = snapshot, generating = false) }
            val ended = wasPlaying && snapshot.status != GameStatus.PLAYING
            if (started || ended) onGameStartedOrEnded()
        }
    }

    companion object {
        const val CELLS = 81
    }
}
