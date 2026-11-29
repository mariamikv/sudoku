package io.github.mariamikv.sudoku

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * End-to-end on a device, using the real Rust core: lose with 3 mistakes →
 * game-over popup (Restart / New Game) → popup survives activity recreation →
 * Restart → lose again → New Game gives a fresh board.
 *
 * Note: the Rust game lives in the Application, so this is one test, run on a
 * fresh save file.
 */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class GameFlowTest {

    @get:Rule val compose = createEmptyComposeRule()
    private lateinit var scenario: ActivityScenario<MainActivity>

    @Before
    fun launchOnFreshSave() {
        val ctx = InstrumentationRegistry.getInstrumentation().targetContext
        File(ctx.filesDir, "game.json").delete()
        scenario = ActivityScenario.launch(MainActivity::class.java)
        compose.waitUntilAtLeastOneExists(hasTestTag("cell_0"), TIMEOUT)
    }

    @After
    fun close() = scenario.close()

    @Test
    fun loseRestartLoseNewGame() {
        assertEquals("Mistakes: 0/3", compose.mistakesText())
        compose.onNodeWithTag("restart").assertIsDisplayed()

        compose.makeThreeMistakes()
        compose.onNodeWithTag("game_over_dialog").assertIsDisplayed()
        compose.onNodeWithTag("dialog_restart").assertIsDisplayed()
        compose.onNodeWithTag("dialog_new_game").assertIsDisplayed()

        // The popup comes from the game status, so it is back after recreation.
        scenario.recreate()
        compose.waitUntilAtLeastOneExists(hasTestTag("game_over_dialog"), TIMEOUT)

        // Restart: same puzzle, no mistakes, no popup.
        val givensBefore = compose.givenCells()
        compose.onNodeWithTag("dialog_restart").performClick()
        compose.waitUntil(TIMEOUT) { compose.mistakesText() == "Mistakes: 0/3" }
        compose.waitUntilDoesNotExist(hasTestTag("game_over_dialog"), TIMEOUT)
        assertEquals(givensBefore, compose.givenCells())

        // Lose again, then New Game → pick Medium in the level sheet: a different puzzle.
        compose.makeThreeMistakes()
        compose.onNodeWithTag("dialog_new_game").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("level_sheet"), TIMEOUT)
        compose.onNodeWithTag("level_medium").performClick()
        compose.waitUntilDoesNotExist(hasTestTag("level_sheet"), TIMEOUT)
        compose.waitUntilDoesNotExist(hasTestTag("game_over_dialog"), TIMEOUT)
        compose.waitUntil(TIMEOUT) { compose.mistakesText() == "Mistakes: 0/3" }
        assertNotEquals(givensBefore, compose.givenCells())
    }

    private companion object {
        const val TIMEOUT = 10_000L

        fun ComposeTestRule.mistakesText(): String =
            onNodeWithTag("mistakes").fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.Text)?.joinToString("") { it.text }.orEmpty()

        fun ComposeTestRule.cellDescription(i: Int): String =
            onNodeWithTag("cell_$i", useUnmergedTree = true).fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString().orEmpty()

        fun ComposeTestRule.isEmptyCell(i: Int) = cellDescription(i).endsWith("empty")

        fun ComposeTestRule.givenCells(): List<String> =
            (0 until 81).map { cellDescription(it) }.filter { it.endsWith("given") }

        fun ComposeTestRule.digitEnabled(d: Int): Boolean =
            onNodeWithTag("digit_$d").fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.Disabled) == null

        /** Tries digits on empty cells until three wrong entries have been made. */
        fun ComposeTestRule.makeThreeMistakes() {
            var mistakes = mistakesText().filter(Char::isDigit).first().digitToInt()
            while (mistakes < 3) {
                val cell = (0 until 81).first { isEmptyCell(it) }
                onNodeWithTag("cell_$cell").performClick()
                for (d in 1..9) {
                    if (!digitEnabled(d)) continue
                    val before = mistakes
                    onNodeWithTag("digit_$d").performClick()
                    waitUntil(TIMEOUT) {
                        mistakesText().filter(Char::isDigit).first().digitToInt() != before ||
                            !isEmptyCell(cell)
                    }
                    mistakes = mistakesText().filter(Char::isDigit).first().digitToInt()
                    if (mistakes >= 3 || !isEmptyCell(cell)) break
                }
            }
            waitUntilAtLeastOneExists(hasTestTag("game_over_dialog"), TIMEOUT)
        }
    }
}
