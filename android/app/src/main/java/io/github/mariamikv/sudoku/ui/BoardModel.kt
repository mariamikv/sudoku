package io.github.mariamikv.sudoku.ui

import io.github.mariamikv.sudoku.core.GameSnapshot

/** What a cell holds, as the core reports it. */
enum class CellKind { EMPTY, GIVEN, ENTRY, WRONG }

/** Everything the board needs to draw one cell (game-screen spec, "Board Rendering"). */
data class CellLook(
    val kind: CellKind,
    /** 1–9, or 0 when empty. */
    val digit: Int,
    val selected: Boolean,
    /** In the selected cell's row, column or box. */
    val peer: Boolean,
    /** A given or correct digit equal to the selected cell's (not wrong) digit: drawn with a pill. */
    val sameDigit: Boolean,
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
    )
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
