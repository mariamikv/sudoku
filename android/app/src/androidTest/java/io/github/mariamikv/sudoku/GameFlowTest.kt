package io.github.mariamikv.sudoku

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import android.content.pm.ActivityInfo
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.input.key.Key
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * End-to-end on a device, using the real Rust core: lose with 3 mistakes →
 * game-over popup (Restart / New Game) → popup survives activity recreation →
 * Restart → lose again → New Game → pick a level gives a fresh board; and the
 * level picker after a win.
 *
 * Note: the Rust game lives in the Application, so the tests share one game per
 * process: the save file is only fresh for the first test. Each test therefore
 * needs only a game in progress with no mistakes, which is how every test ends.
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
        compose.startGameFromHome("medium")
    }

    /**
     * game-screen "Board Rendering" and "Mistakes Indicator": a wrong digit
     * stays in its cell and reads "incorrect"; the pill counts it; arrow keys
     * move the selection when the board has keyboard focus.
     */
    @OptIn(ExperimentalTestApi::class)
    @Test
    fun wrongDigitStaysAndArrowKeysMoveTheSelection() {
        var cell = -1
        while (cell < 0) {
            val i = (0 until 81).first { compose.isEmptyCell(it) }
            compose.onNodeWithTag("cell_$i").performClick()
            for (d in 1..9) {
                compose.onNodeWithTag("digit_$d").performClick()
                compose.waitUntil(TIMEOUT) { !compose.isEmptyCell(i) || compose.mistakesText() != "Mistakes: 0 of 3" }
                if (compose.mistakesText() == "Mistakes: 1 of 3") { cell = i; break }
                if (!compose.isEmptyCell(i)) break
            }
        }
        assertTrue(compose.cellDescription(cell), compose.cellDescription(cell).contains(", incorrect"))
        assertTrue(compose.cellDescription(cell).endsWith(", selected"))

        val target = if (cell % 9 < 8) cell + 1 else cell - 1
        compose.onNodeWithTag("board").requestFocus()
        compose.onNodeWithTag("board").performKeyInput {
            pressKey(if (cell % 9 < 8) Key.DirectionRight else Key.DirectionLeft)
        }
        compose.waitUntil(TIMEOUT) { compose.cellDescription(target).endsWith(", selected") }
        // Leave the game with no mistakes for the next test.
        compose.onNodeWithTag("restart").performClick()
        compose.waitUntil(TIMEOUT) { compose.mistakesText() == "Mistakes: 0 of 3" }
    }

    /**
     * game-screen "Number Pad", "Completed Digit Key" and "Game Actions During
     * Play": keys read "Enter d, n left"; Erase clears a wrong digit; a digit
     * with nothing left reads "d, all placed" and does nothing; Restart and
     * New Game are both shown while playing.
     */
    @Test
    fun padCountsEraseAndPlayActions() {
        compose.onNodeWithTag("restart").assertIsDisplayed()
        compose.onNodeWithTag("new_game").assertIsDisplayed()
        compose.onNodeWithTag("erase").assertIsDisplayed()
        val board = compose.readBoard()
        for (d in 1..9) {
            val left = 9 - board.count { it == d }
            assertEquals("Enter $d, $left left", compose.keyDescription(d))
        }

        // Erase: leave a wrong digit, then erase it.
        var cell = -1
        while (cell < 0) {
            val i = (0 until 81).first { compose.isEmptyCell(it) }
            compose.onNodeWithTag("cell_$i").performClick()
            for (d in 1..9) {
                compose.onNodeWithTag("digit_$d").performClick()
                compose.waitUntil(TIMEOUT) { !compose.isEmptyCell(i) }
                if (compose.cellDescription(i).contains(", incorrect")) { cell = i; break }
                break // a correct digit locked the cell: try the next empty one
            }
        }
        compose.onNodeWithTag("erase").performClick()
        compose.waitUntil(TIMEOUT) { compose.isEmptyCell(cell) }
        assertEquals("Mistakes: 1 of 3", compose.mistakesText())

        // Fill every 1 correctly: its key turns completed and does nothing.
        val solution = compose.readBoard().copyOf().also { check(solve(it)) }
        for (i in 0 until 81) {
            if (solution[i] != 1 || !compose.isEmptyCell(i)) continue
            compose.onNodeWithTag("cell_$i").performClick()
            compose.onNodeWithTag("digit_1").performClick()
            compose.waitUntil(TIMEOUT) { !compose.isEmptyCell(i) }
        }
        compose.waitUntil(TIMEOUT) { compose.keyDescription(1) == "1, all placed" }
        val empty = (0 until 81).first { compose.isEmptyCell(it) }
        compose.onNodeWithTag("cell_$empty").performClick()
        compose.onNodeWithTag("digit_1").performClick()
        compose.waitForIdle()
        assertTrue(compose.isEmptyCell(empty))
        assertEquals("Mistakes: 1 of 3", compose.mistakesText())

        compose.onNodeWithTag("restart").performClick()
        compose.waitUntil(TIMEOUT) { compose.mistakesText() == "Mistakes: 0 of 3" }
    }

    /**
     * app-shell "Home Actions" and "Navigation": Home → New Game → level →
     * game; back → Home offers Resume with the level and progress; Resume
     * opens the same board.
     */
    @Test
    fun backToHomeThenResume() {
        val board = compose.readBoard().toList()
        compose.onNodeWithTag("back").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("home_resume"), TIMEOUT)
        val filled = board.count { it != 0 }
        assertEquals(
            "Resume Medium game, $filled of 81 cells filled",
            compose.onNodeWithTag("home_resume").fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString(),
        )
        compose.onNodeWithTag("home_new_game").assertIsDisplayed()

        compose.onNodeWithTag("home_resume").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("cell_0"), TIMEOUT)
        assertEquals(board, compose.readBoard().toList())
    }

    @After
    fun close() = scenario.close()

    /**
     * game-screen "End-of-Game Sheet" (Out of mistakes) and its dismissal: the
     * sheet replaces the pad and survives recreation; Restart plays the same
     * puzzle again; New Game opens the level sheet without the warning and
     * Cancel brings the sheet back; swiping it away leaves the board with its
     * wrong digits and Restart, New Game and Home below it.
     */
    @Test
    fun loseRestartLoseNewGame() {
        assertEquals("Mistakes: 0 of 3", compose.mistakesText())
        compose.makeThreeMistakes()
        compose.onNodeWithTag("lost_sheet").assertIsDisplayed()
        compose.onNodeWithTag("card_restart").assertIsDisplayed()
        compose.onNodeWithTag("card_new_game").assertIsDisplayed()
        compose.onNodeWithTag("card_home").assertIsDisplayed()
        compose.onNodeWithText("3 of 3").assertExists() // Mistakes tile
        assertTrue(compose.onAllNodesWithTag("erase").fetchSemanticsNodes().isEmpty())

        // The sheet comes from the game status, so it is back after recreation.
        scenario.recreate()
        compose.waitUntilAtLeastOneExists(hasTestTag("lost_sheet"), TIMEOUT)

        // Restart: same puzzle, no mistakes, no wrong digits, the pad again.
        val givensBefore = compose.givenCells()
        compose.onNodeWithTag("card_restart").performClick()
        compose.waitUntil(TIMEOUT) { compose.mistakesText() == "Mistakes: 0 of 3" }
        compose.waitUntilDoesNotExist(hasTestTag("lost_sheet"), TIMEOUT)
        compose.onNodeWithTag("erase").assertIsDisplayed()
        assertEquals(givensBefore, compose.givenCells())

        // Lose again; New Game → no warning; Cancel → the sheet again.
        compose.makeThreeMistakes()
        compose.onNodeWithTag("card_new_game").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("level_sheet"), TIMEOUT)
        assertTrue(compose.onAllNodesWithTag("level_warning").fetchSemanticsNodes().isEmpty())
        compose.onNodeWithTag("level_cancel").performClick()
        compose.waitUntilDoesNotExist(hasTestTag("level_sheet"), TIMEOUT)
        compose.waitUntilAtLeastOneExists(hasTestTag("lost_sheet"), TIMEOUT)

        // Swipe it away: the board with its wrong digits, and the actions below it.
        compose.onNodeWithTag("lost_sheet").performTouchInput { swipeDown() }
        compose.waitUntilDoesNotExist(hasTestTag("lost_sheet"), TIMEOUT)
        compose.onNodeWithTag("lost_restart").assertIsDisplayed()
        compose.onNodeWithTag("lost_home").assertIsDisplayed()
        assertTrue((0 until 81).any { compose.cellDescription(it).contains(", incorrect") })

        compose.onNodeWithTag("lost_new_game").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("level_sheet"), TIMEOUT)
        compose.onNodeWithTag("level_medium").performClick()
        compose.waitUntilDoesNotExist(hasTestTag("lost_new_game"), TIMEOUT)
        compose.waitUntilDoesNotExist(hasTestTag("generating"), TIMEOUT)
        compose.waitUntil(TIMEOUT) { compose.mistakesText() == "Mistakes: 0 of 3" }
        assertNotEquals(givensBefore, compose.givenCells())
    }

    /**
     * game-screen "Accessibility and Layout", Landscape: board on one side,
     * header, pad and buttons on the other, all visible; the game is unchanged.
     */
    @Test
    fun landscapeKeepsBoardPadAndGame() {
        val board = compose.readBoard().toList()
        scenario.onActivity { it.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        try {
            compose.waitUntil(TIMEOUT) {
                val root = compose.onRoot().fetchSemanticsNode().size
                root.width > root.height
            }
            compose.waitUntilAtLeastOneExists(hasTestTag("board"), TIMEOUT)
            for (tag in listOf("board", "mistakes", "digit_1", "digit_9", "erase", "restart", "new_game")) {
                compose.onNodeWithTag(tag).assertIsDisplayed()
            }
            assertEquals(board, compose.readBoard().toList())
        } finally {
            scenario.onActivity { it.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED }
        }
    }

    /**
     * game-screen "Level Sheet" and "Game Actions During Play": New Game while
     * playing warns that the saved game is replaced; Cancel keeps the game.
     */
    @Test
    fun newGameDuringPlayWarnsAndCancelKeepsTheGame() {
        val board = compose.readBoard().toList()
        compose.onNodeWithTag("new_game").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("level_sheet"), TIMEOUT)
        compose.onNodeWithTag("level_warning").assertIsDisplayed()
        compose.onNodeWithText("Starting a new game replaces your saved Medium game.").assertExists()
        for (level in listOf("easy", "medium", "hard")) {
            compose.onNodeWithTag("level_$level").assertIsNotSelected()
        }
        compose.onNodeWithTag("level_cancel").performClick()
        compose.waitUntilDoesNotExist(hasTestTag("level_sheet"), TIMEOUT)
        assertEquals(board, compose.readBoard().toList())
    }

    /**
     * game-screen "Solved Sheet", "Solved Sheet Dismissal" and "Level Sheet":
     * win → the Solved sheet with the level and mistakes → New Game → nothing
     * preselected, no warning → Cancel brings the sheet back → swipe it down →
     * the board with New Game and Home below it → New Game → Hard → a Hard
     * game, also after recreation.
     */
    @Test
    fun winThenPickHard() {
        compose.solveBoard()
        compose.waitUntilAtLeastOneExists(hasTestTag("solved_sheet"), TIMEOUT)
        compose.onNodeWithText("0 of 3").assertExists() // Mistakes tile
        compose.onNodeWithTag("card_home").assertIsDisplayed()
        assertTrue(compose.onAllNodesWithTag("card_restart").fetchSemanticsNodes().isEmpty())
        assertTrue(compose.onAllNodesWithTag("erase").fetchSemanticsNodes().isEmpty())

        compose.onNodeWithTag("card_new_game").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("level_sheet"), TIMEOUT)
        compose.onNodeWithTag("level_medium").assertIsNotSelected()
        assertTrue(compose.onAllNodesWithTag("level_warning").fetchSemanticsNodes().isEmpty())

        // Cancel: the Solved sheet comes back, no new game.
        compose.onNodeWithTag("level_cancel").performClick()
        compose.waitUntilDoesNotExist(hasTestTag("level_sheet"), TIMEOUT)
        compose.waitUntilAtLeastOneExists(hasTestTag("solved_sheet"), TIMEOUT)

        // Swipe it away: the solved board stays, with New Game and Home below it.
        compose.onNodeWithTag("solved_sheet").performTouchInput { swipeDown() }
        compose.waitUntilDoesNotExist(hasTestTag("solved_sheet"), TIMEOUT)
        compose.onNodeWithTag("won_home").assertIsDisplayed()
        compose.onNodeWithTag("board").assertIsDisplayed()

        // Pick Hard.
        compose.onNodeWithTag("won_new_game").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("level_sheet"), TIMEOUT)
        compose.onNodeWithTag("level_hard").performClick()
        compose.waitUntilDoesNotExist(hasTestTag("won_new_game"), TIMEOUT)
        compose.waitUntil(TIMEOUT) { compose.difficultyText() == "Hard" }
        assertEquals("Mistakes: 0 of 3", compose.mistakesText())

        scenario.recreate()
        compose.waitUntilAtLeastOneExists(hasTestTag("cell_0"), TIMEOUT)
        assertEquals("Hard", compose.difficultyText())
    }

    private companion object {
        const val TIMEOUT = 10_000L

        /** Every launch opens Home: New Game → pick [level] → a fresh game with no mistakes. */
        fun ComposeTestRule.startGameFromHome(level: String) {
            waitUntilAtLeastOneExists(hasTestTag("home_new_game"), TIMEOUT)
            onNodeWithTag("home_new_game").performClick()
            waitUntilAtLeastOneExists(hasTestTag("level_sheet"), TIMEOUT)
            onNodeWithTag("level_$level").performClick()
            waitUntilAtLeastOneExists(hasTestTag("cell_0"), TIMEOUT)
            waitUntilDoesNotExist(hasTestTag("generating"), TIMEOUT)
            waitUntil(TIMEOUT) { mistakesText().startsWith("Mistakes: 0") }
        }

        fun ComposeTestRule.difficultyText(): String =
            onNodeWithTag("difficulty").fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.Text)?.joinToString("") { it.text }.orEmpty()

        /** The board as 81 digits (0 = empty), read from the cells' accessibility labels. */
        fun ComposeTestRule.readBoard(): IntArray = IntArray(81) { i ->
            // "Row 3, column 5, 7, given" / "Row 3, column 5, 7" / "Row 3, column 5, empty"
            cellDescription(i).split(", ")[2].toIntOrNull() ?: 0
        }

        /** Solves the visible board and enters every missing digit through the UI. */
        fun ComposeTestRule.solveBoard() {
            val board = readBoard()
            val solution = board.copyOf()
            check(solve(solution)) { "board has no solution" }
            for (i in 0 until 81) {
                if (board[i] != 0) continue
                onNodeWithTag("cell_$i").performClick()
                onNodeWithTag("digit_${solution[i]}").performClick()
                waitUntil(TIMEOUT) { !isEmptyCell(i) }
            }
        }

        /** Backtracking solver, always branching on the empty cell with the fewest options. */
        fun solve(g: IntArray): Boolean {
            var best = -1
            var bestOptions = emptyList<Int>()
            for (i in 0 until 81) {
                if (g[i] != 0) continue
                val options = (1..9).filter { d -> fits(g, i, d) }
                if (best == -1 || options.size < bestOptions.size) {
                    best = i
                    bestOptions = options
                }
            }
            if (best == -1) return true
            for (d in bestOptions) {
                g[best] = d
                if (solve(g)) return true
            }
            g[best] = 0
            return false
        }

        fun fits(g: IntArray, i: Int, d: Int): Boolean {
            val r = i / 9
            val c = i % 9
            val b = (r / 3) * 27 + (c / 3) * 3
            for (k in 0 until 9) {
                if (g[r * 9 + k] == d || g[k * 9 + c] == d || g[b + (k / 3) * 9 + k % 3] == d) return false
            }
            return true
        }

        fun ComposeTestRule.mistakesText(): String =
            onNodeWithTag("mistakes").fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString().orEmpty()

        fun ComposeTestRule.cellDescription(i: Int): String =
            onNodeWithTag("cell_$i", useUnmergedTree = true).fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString().orEmpty()

        fun ComposeTestRule.keyDescription(d: Int): String =
            onNodeWithTag("digit_$d").fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString().orEmpty()

        fun ComposeTestRule.isEmptyCell(i: Int) = cellDescription(i).contains(", empty")

        fun ComposeTestRule.givenCells(): List<String> =
            (0 until 81).map { cellDescription(it) }.filter { it.contains(", given") }.map { it.removeSuffix(", selected") }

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
            waitUntilAtLeastOneExists(hasTestTag("lost_sheet"), TIMEOUT)
        }
    }
}
