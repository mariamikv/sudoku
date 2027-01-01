package io.github.mariamikv.sudoku

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PixelMap
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.ui.GameScreen
import io.github.mariamikv.sudoku.ui.theme.LightSudokuColors
import io.github.mariamikv.sudoku.ui.theme.SudokuTheme
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** add-notes, game-screen spec: how notes and notes mode look and read, from a snapshot alone. */
@RunWith(AndroidJUnit4::class)
class NotesOnScreenTest {

    @get:Rule val compose = createComposeRule()

    private val colors = LightSudokuColors
    private var snapshot by mutableStateOf(snapshot())
    private lateinit var inputMode: InputModeManager
    private var toggles = 0
    private var erases = 0
    private val digits = mutableListOf<Int>()

    /** Cell 0 is a given 6; all 1s are placed. */
    private fun snapshot(
        selected: Int? = null,
        notes: Map<Int, List<Int>> = emptyMap(),
        notesMode: Boolean = false,
    ) = GameSnapshot(
        cells = ByteArray(81).also { it[0] = 6 },
        givens = List(81) { it == 0 },
        wrong = List(81) { false },
        notes = List(81) { i -> notes[i].orEmpty().fold(0) { m, d -> m or (1 shl (d - 1)) }.toUShort() },
        notesMode = notesMode,
        selected = selected?.toUByte(),
        mistakes = 0u,
        maxMistakes = 3u,
        status = GameStatus.PLAYING,
        actions = listOf(GameAction.RESTART, GameAction.NEW_GAME),
        lastError = null,
        errorSeq = 0u,
        remaining = ByteArray(9) { if (it == 0) 0 else 4 },
        difficulty = Difficulty.MEDIUM,
        lastDifficulty = Difficulty.MEDIUM,
    )

    private fun show(
        first: GameSnapshot,
        direction: LayoutDirection = LayoutDirection.Ltr,
        screen: Modifier = Modifier,
    ) {
        snapshot = first
        compose.setContent {
            inputMode = LocalInputModeManager.current
            SudokuTheme(darkTheme = false) {
                CompositionLocalProvider(LocalLayoutDirection provides direction) {
                    Box(screen) {
                        GameScreen(
                            state = GameUiState(snapshot = snapshot),
                            onBack = {}, onSelect = {}, onDigit = { digits += it }, onErase = { erases++ },
                            onToggleNotes = { toggles++ }, onRestart = {}, onNewGame = {},
                        )
                    }
                }
            }
        }
    }

    @Test
    fun everyNoteHasItsOwnPlace() = assertEveryNoteInItsPlace(LayoutDirection.Ltr)

    @Test
    fun notesAreNotMirroredInRightToLeft() = assertEveryNoteInItsPlace(LayoutDirection.Rtl)

    /** Cells 36 to 44 hold the single notes 1 to 9. */
    private fun assertEveryNoteInItsPlace(direction: LayoutDirection) {
        show(snapshot(notes = (1..9).associate { 35 + it to listOf(it) }), direction)
        for (d in 1..9) {
            val ink = pixels("cell_${35 + d}").placesOf(colors.textEntry)
            assertTrue("note $d is drawn", ink.isNotEmpty())
            val (row, col) = (d - 1) / 3 to (d - 1) % 3
            for (p in ink) {
                assertTrue("note $d in column $col: $p", p.x * 3 in col - 0.15f..col + 1.15f)
                assertTrue("note $d in row $row: $p", p.y * 3 in row - 0.15f..row + 1.15f)
            }
        }
    }

    @Test
    fun matchingNotesGetAPill() {
        show(snapshot(selected = 0, notes = mapOf(40 to listOf(3, 6), 41 to listOf(3))))
        assertTrue("the 6 has a pill", pixels("cell_40").placesOf(colors.sameDigit).isNotEmpty())
        assertEquals("the 3 has none", 0, pixels("cell_41").placesOf(colors.sameDigit).size)

        snapshot = snapshot(selected = 44, notes = mapOf(40 to listOf(3, 6), 41 to listOf(3)))
        assertEquals("nothing from an empty cell", 0, pixels("cell_40").placesOf(colors.sameDigit).size)
    }

    /** Design §6: the usual 6 dp ring would cover the outer notes. */
    @Test
    fun theFocusRingLeavesRoomForNotes() {
        show(snapshot(selected = 40, notes = mapOf(40 to (1..9).toList())))
        compose.runOnUiThread { inputMode.requestInputMode(InputMode.Keyboard) }
        compose.onNodeWithTag("board").requestFocus()
        compose.waitForIdle()
        val cell = pixels("cell_40")
        val ring = cell.placesOf(colors.textGiven)
        assertTrue("the ring is drawn", ring.isNotEmpty())
        val widthDp = with(compose.density) { cell.width.toDp().value }
        val deepest = ring.maxOf { minOf(it.x, it.y, 1 - it.x, 1 - it.y) } * widthDp
        assertTrue("ring reaches $deepest dp into the cell", deepest <= 3.5f)
    }

    /**
     * A held key repeats, which would add and remove a note over and over. A
     * held Backspace would take the notes under a wrong digit along with it.
     */
    @Test
    fun aHeldKeyCountsOnce() {
        show(snapshot(selected = 40))
        compose.onNodeWithTag("board").requestFocus()
        for (key in listOf(Key.N, Key.Four, Key.Backspace, Key.Delete)) {
            compose.onNodeWithTag("board").performKeyInput {
                keyDown(key)
                advanceEventTime(800)
                keyUp(key)
            }
        }
        compose.waitForIdle()
        assertEquals("N", 1, toggles)
        assertEquals("4", listOf(4), digits)
        assertEquals("Backspace and Delete", 2, erases)
    }

    @Test
    fun cellsReadTheirNotes() {
        show(snapshot(selected = 24, notes = mapOf(22 to listOf(2, 4, 7), 24 to listOf(9))))
        assertEquals("Row 3, column 5, empty, notes 2, 4, 7", description("cell_22"))
        assertEquals("Row 3, column 6, empty", description("cell_23"))
        assertEquals("Row 3, column 7, empty, note 9, selected", description("cell_24"))
    }

    @Test
    fun theNotesButtonIsASwitchBesideNewGame() {
        show(snapshot())
        compose.onNodeWithTag("notes").assertIsDisplayed().assertIsOff().assertContentDescriptionEquals("Notes")
        compose.onNodeWithTag("new_game").assertIsDisplayed()
        assertEquals("no Restart here", 0, compose.onAllNodesWithTag("restart").fetchSemanticsNodes().size)
        assertTrue("outlined", !buttonIsFilled())
        compose.onNodeWithTag("notes").performClick()
        assertEquals(1, toggles)

        snapshot = snapshot(notesMode = true)
        compose.onNodeWithTag("notes").assertIsOn().assertContentDescriptionEquals("Notes")
        assertTrue("filled", buttonIsFilled())
    }

    /** A short screen makes the board narrower. The buttons keep the full width, so no label wraps. */
    @Test
    fun buttonLabelsStayOnOneLineOnAShortPhone() {
        show(snapshot(notesMode = true), screen = Modifier.requiredSize(360.dp, 640.dp))
        for (tag in listOf("notes", "new_game")) {
            assertEquals(tag, 48f, compose.onNodeWithTag(tag).getBoundsInRoot().height.value, 0.5f)
        }
    }

    private fun buttonIsFilled(): Boolean {
        val button = pixels("notes")
        // Above the label, inside the outline.
        return button[button.width / 2, button.height / 8].isCloseTo(colors.primary)
    }

    @Test
    fun numberKeysLookAndReadLikeNotes() {
        show(snapshot())
        val size = compose.onNodeWithTag("digit_5").getBoundsInRoot()
        assertEquals("Enter 5, 4 left", description("digit_5"))
        assertEquals(0, pixels("digit_5").placesOf(colors.textEntry).size)
        val tall = pixels("digit_5").placesOf(colors.textGiven).heightCovered()
        val count = countLine("digit_5")
        val completed = pixels("digit_1").buffer

        snapshot = snapshot(notesMode = true)
        assertEquals("Note 5", description("digit_5"))
        val small = pixels("digit_5").placesOf(colors.textEntry).heightCovered()
        assertTrue("digit is smaller: $small of $tall", small > 0 && small < tall * 0.8f)
        assertEquals("\"4 left\" stays where it was", count, countLine("digit_5"))
        assertEquals("same key size", size, compose.onNodeWithTag("digit_5").getBoundsInRoot())
        assertEquals("1, all placed", description("digit_1"))
        assertTrue("completed key looks the same", completed.contentEquals(pixels("digit_1").buffer))
    }

    // --- what is on screen ---

    private fun description(tag: String) =
        compose.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode()
            .config[androidx.compose.ui.semantics.SemanticsProperties.ContentDescription].joinToString()

    private fun pixels(tag: String): PixelMap =
        compose.onNodeWithTag(tag, useUnmergedTree = true).captureToImage().toPixelMap()

    /** Where [color] is, as fractions of the image's width and height. */
    private fun PixelMap.placesOf(color: Color): List<Offset> = buildList {
        for (y in 0 until height) for (x in 0 until width) {
            if (this@placesOf[x, y].isCloseTo(color)) add(Offset((x + 0.5f) / width, (y + 0.5f) / height))
        }
    }

    /** The "4 left" line, in the lower half of a key. */
    private fun countLine(tag: String) = pixels(tag).placesOf(colors.textMuted).filter { it.y > 0.5f }

    private fun List<Offset>.heightCovered() = if (isEmpty()) 0f else maxOf { it.y } - minOf { it.y }

    private fun Color.isCloseTo(other: Color) =
        abs(red - other.red) < 0.03f && abs(green - other.green) < 0.03f && abs(blue - other.blue) < 0.03f
}
