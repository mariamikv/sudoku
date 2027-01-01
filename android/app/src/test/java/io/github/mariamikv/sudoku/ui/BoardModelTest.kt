package io.github.mariamikv.sudoku.ui

import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** game-screen spec, "Board Rendering": what each cell shows, from the snapshot alone. */
class BoardModelTest {

    /** Cell 0 given 7, cell 1 correct 7, cell 2 wrong 7, cell 10 given 3; [selected] as given. */
    private fun snapshot(selected: Int?, notes: Map<Int, Int> = emptyMap()) = GameSnapshot(
        cells = ByteArray(81).also { it[0] = 7; it[1] = 7; it[2] = 7; it[10] = 3; it[80] = 7 },
        givens = List(81) { it == 0 || it == 10 },
        wrong = List(81) { it == 2 },
        notes = List(81) { (notes[it] ?: 0).toUShort() },
        notesMode = false,
        selected = selected?.toUByte(),
        mistakes = 1u,
        maxMistakes = 3u,
        status = GameStatus.PLAYING,
        actions = listOf(GameAction.RESTART, GameAction.NEW_GAME),
        lastError = null,
        errorSeq = 1u,
        remaining = ByteArray(9) { 9 },
        difficulty = Difficulty.MEDIUM,
        lastDifficulty = Difficulty.MEDIUM,
    )

    @Test
    fun kinds() {
        val s = snapshot(selected = null)
        assertEquals(CellKind.GIVEN, s.cellLook(0).kind)
        assertEquals(CellKind.ENTRY, s.cellLook(1).kind)
        assertEquals(CellKind.WRONG, s.cellLook(2).kind)
        assertEquals(CellKind.EMPTY, s.cellLook(3).kind)
        assertEquals(7, s.cellLook(2).digit)
    }

    @Test
    fun selectionPeersAndSameDigit() {
        val s = snapshot(selected = 0) // given 7 at row 1, column 1
        assertTrue(s.cellLook(0).selected)
        assertFalse(s.cellLook(0).sameDigit) // the selected cell has its own outline
        assertTrue(s.cellLook(1).peer) // same row
        assertTrue(s.cellLook(10).peer) // same box
        assertTrue(s.cellLook(72).peer) // same column
        assertFalse(s.cellLook(40).peer)
        assertTrue(s.cellLook(1).sameDigit) // a correct 7
        assertTrue(s.cellLook(80).sameDigit) // a 7 elsewhere
        assertFalse(s.cellLook(2).sameDigit) // wrong digits get no pill
    }

    @Test
    fun aWrongSelectedDigitHighlightsNothing() {
        val s = snapshot(selected = 2)
        assertFalse(s.cellLook(0).sameDigit)
        assertFalse(s.cellLook(80).sameDigit)
    }

    @Test
    fun noSelectionNoHighlights() {
        val s = snapshot(selected = null)
        for (i in 0 until 81) {
            val look = s.cellLook(i)
            assertFalse(look.selected || look.peer || look.sameDigit)
        }
    }

    // ---- add-notes: "Notes on the Board" and "Notes and Screen Readers" ----

    /** The set of notes with [digits]. */
    private fun mask(vararg digits: Int) = digits.fold(0) { m, d -> m or (1 shl (d - 1)) }

    @Test
    fun notesAreListedInOrder() {
        val s = snapshot(selected = null, notes = mapOf(3 to mask(7, 2, 4), 4 to mask(1, 9)))
        assertEquals(listOf(2, 4, 7), s.cellLook(3).notes)
        assertEquals(listOf(1, 9), s.cellLook(4).notes)
        assertEquals(emptyList<Int>(), s.cellLook(5).notes)
    }

    @Test
    fun matchingNotesAreHighlighted() {
        val notes = mapOf(3 to mask(2, 7), 40 to mask(7), 41 to mask(3))
        for (selected in listOf(0, 1)) { // a given 7, a correct 7
            val s = snapshot(selected, notes)
            assertEquals(7, s.cellLook(3).highlightedNote)
            assertEquals("anywhere on the board", 7, s.cellLook(40).highlightedNote)
            assertEquals("other notes stay plain", 0, s.cellLook(41).highlightedNote)
        }
    }

    @Test
    fun noNoteIsHighlightedFromAnEmptyOrWrongCellOrWithoutASelection() {
        val notes = mapOf(3 to mask(2, 7), 40 to mask(7))
        for (selected in listOf(null, 3, 5, 2)) { // none, empty with notes, empty, a wrong 7
            val s = snapshot(selected, notes)
            assertEquals("selected $selected", 0, s.cellLook(3).highlightedNote)
            assertEquals("selected $selected", 0, s.cellLook(40).highlightedNote)
        }
    }

    @Test
    fun aNoteAddedToOrRemovedFromTheSelectedCellIsAChange() {
        val without = snapshot(3, mapOf(3 to mask(2)))
        val with = snapshot(3, mapOf(3 to mask(2, 4)))
        assertEquals(NoteChange.Added(4), noteChange(without, with))
        assertEquals(NoteChange.Removed(4), noteChange(with, without))
    }

    @Test
    fun erasingSeveralNotesIsOneChange() {
        val with = snapshot(3, mapOf(3 to mask(2, 4, 7)))
        assertEquals(NoteChange.Cleared, noteChange(with, snapshot(3)))
    }

    @Test
    fun nothingIsAnnouncedWhenNoNoteWasWritten() {
        val before = snapshot(3, mapOf(3 to mask(4), 4 to mask(4)))
        assertNull("nothing changed", noteChange(before, before))
        assertNull("another cell selected", noteChange(before, snapshot(5, mapOf(3 to mask(4)))))
        assertNull("notes tidied elsewhere", noteChange(before, snapshot(3, mapOf(3 to mask(4)))))

        // A wrong digit hides the one note, and Erase shows it again.
        val hidden = snapshot(3).let { s -> s.copy(cells = s.cells.copyOf().also { it[3] = 5 }) }
        assertNull("hidden by a digit", noteChange(before, hidden))
        assertNull("shown again by Erase", noteChange(hidden, before))
    }

    @Test
    fun arrowKeysMoveTheSelectionAndStopAtTheEdges() {
        assertEquals(0, moveSelection(null, 0, 1)) // nothing selected: start top-left
        assertEquals(41, moveSelection(40, 0, 1))
        assertEquals(31, moveSelection(40, -1, 0))
        assertEquals(49, moveSelection(40, 1, 0))
        assertEquals(39, moveSelection(40, 0, -1))
        assertEquals(8, moveSelection(8, 0, 1))
        assertEquals(72, moveSelection(72, 1, 0))
        assertEquals(0, moveSelection(0, -1, -1))
    }
}
