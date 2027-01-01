package io.github.mariamikv.sudoku.ui

import androidx.compose.runtime.Immutable
import io.github.mariamikv.sudoku.core.GameSnapshot

/** What a cell holds, as the core reports it. */
enum class CellKind { EMPTY, GIVEN, ENTRY, WRONG }

/**
 * Everything the board needs to draw one cell (game-screen spec, "Board Rendering").
 * Immutable, so Compose skips the cells that did not change; the list alone would stop that.
 */
@Immutable
data class CellLook(
    val kind: CellKind,
    /** 1–9, or 0 when empty. */
    val digit: Int,
    val selected: Boolean,
    /** In the selected cell's row, column or box. */
    val peer: Boolean,
    /** A given or correct digit equal to the selected cell's (not wrong) digit: drawn with a pill. */
    val sameDigit: Boolean,
    /** The player's notes, in order. Empty for a cell that shows a digit. */
    val notes: List<Int>,
    /** The note equal to the selected cell's (not wrong) digit: drawn with a pill. 0 when there is none. */
    val highlightedNote: Int,
)

/** Presentation only: which cells to tint. Every rule (what is wrong, what counts) is the core's. */
fun GameSnapshot.cellLook(i: Int): CellLook {
    val digit = cells[i].toInt()
    val kind = when {
        digit == 0 -> CellKind.EMPTY
        givens[i] -> CellKind.GIVEN
        wrong[i] -> CellKind.WRONG
        else -> CellKind.ENTRY
    }
    val sel = selected?.toInt()
    val highlight = sel?.takeIf { !wrong[it] }?.let { cells[it].toInt() } ?: 0
    return CellLook(
        kind = kind,
        digit = digit,
        selected = i == sel,
        peer = sel != null && i != sel && isPeer(i, sel),
        sameDigit = highlight != 0 && i != sel && digit == highlight &&
            (kind == CellKind.GIVEN || kind == CellKind.ENTRY),
        notes = notesIn(i),
        highlightedNote = highlight.takeIf { it in notesIn(i) } ?: 0,
    )
}

/** The notes the core reports for cell [i], in order: bit `d - 1` stands for digit `d`. */
private fun GameSnapshot.notesIn(i: Int): List<Int> {
    val mask = notes[i].toInt()
    return if (mask == 0) emptyList() else (1..9).filter { d -> mask and (1 shl (d - 1)) != 0 }
}

/** What the player just did to the notes in the selected cell. */
sealed interface NoteChange {
    data class Added(val digit: Int) : NoteChange
    data class Removed(val digit: Int) : NoteChange
    /** Erase took out several notes at once. */
    data object Cleared : NoteChange
}

/**
 * How the selected cell's notes differ between two snapshots, for the screen
 * reader. Null when a digit hid or showed the notes, and when only other cells
 * changed (tidying).
 */
fun noteChange(before: GameSnapshot, after: GameSnapshot): NoteChange? {
    val i = after.selected?.toInt() ?: return null
    if (before.selected != after.selected || before.cells[i].toInt() != 0 || after.cells[i].toInt() != 0) return null
    val now = after.notes[i].toInt()
    val changed = before.notes[i].toInt() xor now
    val digit = changed.countTrailingZeroBits() + 1
    return when {
        changed == 0 -> null
        changed.countOneBits() > 1 -> if (now == 0) NoteChange.Cleared else null
        now and changed == 0 -> NoteChange.Removed(digit)
        else -> NoteChange.Added(digit)
    }
}

/** The cell an arrow key moves to: one step, stopping at the edges. Nothing selected starts top-left. */
fun moveSelection(current: Int?, dRow: Int, dCol: Int): Int {
    if (current == null) return 0
    val row = (current / 9 + dRow).coerceIn(0, 8)
    val col = (current % 9 + dCol).coerceIn(0, 8)
    return row * 9 + col
}

private fun isPeer(a: Int, b: Int): Boolean {
    val (ra, ca) = a / 9 to a % 9
    val (rb, cb) = b / 9 to b % 9
    return ra == rb || ca == cb || (ra / 3 == rb / 3 && ca / 3 == cb / 3)
}
