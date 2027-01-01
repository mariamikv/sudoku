package io.github.mariamikv.sudoku

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.LayoutDirection
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.ui.GameScreen
import io.github.mariamikv.sudoku.ui.theme.SudokuTheme
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * visual-design "Right-to-Left Layout": the header mirrors (back on the
 * right, mistakes on the left); the board and the number pad do not.
 */
@RunWith(AndroidJUnit4::class)
class RtlLayoutTest {

    @get:Rule val compose = createComposeRule()

    private val snapshot = GameSnapshot(
        cells = ByteArray(81),
        givens = List(81) { false },
        wrong = List(81) { false },
        notes = List(81) { 0u },
        notesMode = false,
        selected = null,
        mistakes = 1u,
        maxMistakes = 3u,
        status = GameStatus.PLAYING,
        actions = listOf(GameAction.RESTART, GameAction.NEW_GAME),
        lastError = null,
        errorSeq = 0u,
        remaining = ByteArray(9) { 9 },
        difficulty = Difficulty.MEDIUM,
        lastDifficulty = Difficulty.MEDIUM,
    )

    @Test
    fun headerMirrorsBoardAndPadDoNot() {
        compose.setContent {
            SudokuTheme(darkTheme = false) {
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                    GameScreen(
                        state = GameUiState(snapshot = snapshot),
                        onBack = {}, onSelect = {}, onDigit = {}, onErase = {}, onToggleNotes = {}, onRestart = {}, onNewGame = {},
                    )
                }
            }
        }
        val mid = compose.onRoot().getBoundsInRoot().right / 2
        fun left(tag: String) = compose.onNodeWithTag(tag).getBoundsInRoot().left

        assertTrue("back button sits on the right", left("back") > mid)
        assertTrue("mistakes pill sits on the left", left("mistakes") < mid)
        assertTrue("column 1 stays on the left", left("cell_0") < left("cell_8"))
        assertTrue("pad keeps 1 → 5 left to right", left("digit_1") < left("digit_5"))
        assertTrue("Erase stays last", left("digit_6") < left("erase"))
    }
}
