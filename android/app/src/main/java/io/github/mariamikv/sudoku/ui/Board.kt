package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Radius
import io.github.mariamikv.sudoku.ui.theme.SudokuType

private val ThinLine = 1.dp
private val ThickLine = 2.5.dp

/** Keeps notes clear of the selection outline and the grid lines. */
private val NoteInset = 3.dp

/**
 * The 9x9 board (game-screen spec, "Board Rendering"). Every state has a cue
 * besides colour: selection = fill + inset outline; peers = tint; same digit =
 * a round pill; wrong = error colour + underline bar + hatching; keyboard
 * focus = a double ring. Notes sit in a fixed 3x3 grid in an empty cell
 * ("Notes on the Board"). Never mirrored in right-to-left layouts.
 *
 * The board is one keyboard focus stop: arrow keys move the selection, 1–9
 * enter a digit (or a note, in notes mode), N switches notes mode and
 * Backspace / Delete erase.
 */
@Composable
fun Board(
    snapshot: GameSnapshot,
    enabled: Boolean,
    onSelect: (Int) -> Unit,
    onDigit: (Int) -> Unit,
    onErase: () -> Unit,
    onToggleNotes: () -> Unit,
    modifier: Modifier = Modifier,
    shakeCell: Int? = null,
    shakeOffset: () -> Float = { 0f },
) {
    val c = LocalSudokuColors.current
    var focused by remember { mutableStateOf(false) }
    val keyboard = LocalInputModeManager.current.inputMode == InputMode.Keyboard
    val boardLabel = stringResource(R.string.board_label)

    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        BoxWithConstraints(
            modifier
                .aspectRatio(1f)
                .clip(RoundedCornerShape(Radius.board))
                .background(c.surface)
                .border(ThickLine, c.boardLineThick, RoundedCornerShape(Radius.board))
                .onFocusChanged { focused = it.isFocused }
                .onPreviewKeyEvent { e ->
                    if (!enabled || e.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                    val sel = snapshot.selected?.toInt()
                    // A held key repeats, which would switch a note or the mode over and over,
                    // or erase a wrong digit and then the notes under it.
                    val held = e.nativeKeyEvent.repeatCount > 0
                    when (e.key) {
                        Key.DirectionLeft -> onSelect(moveSelection(sel, 0, -1))
                        Key.DirectionRight -> onSelect(moveSelection(sel, 0, 1))
                        Key.DirectionUp -> onSelect(moveSelection(sel, -1, 0))
                        Key.DirectionDown -> onSelect(moveSelection(sel, 1, 0))
                        Key.Backspace, Key.Delete -> if (!held) onErase()
                        Key.N -> if (!held) onToggleNotes()
                        else -> {
                            val digit = digitFor(e.key) ?: return@onPreviewKeyEvent false
                            if (!held) onDigit(digit)
                        }
                    }
                    true
                }
                .focusable(enabled)
                .semantics {
                    contentDescription = boardLabel
                    collectionInfo = CollectionInfo(rowCount = 9, columnCount = 9)
                }
                .testTag("board"),
        ) {
            val cell = (maxWidth - ThickLine * 2) / 9
            val fontSize = with(LocalDensity.current) { (cell * 0.6f).toSp() }
            val noteDigits = rememberNoteDigits(with(LocalDensity.current) { (cell * 0.3f).toSp() })
            Column(Modifier.fillMaxSize().padding(ThickLine)) {
                for (r in 0 until 9) {
                    Row(Modifier.weight(1f)) {
                        for (col in 0 until 9) {
                            val i = r * 9 + col
                            Cell(
                                look = snapshot.cellLook(i),
                                row = r,
                                col = col,
                                pill = cell * 0.78f,
                                fontSize = fontSize,
                                noteDigits = noteDigits,
                                showFocusRing = focused && keyboard && i == (snapshot.selected?.toInt() ?: 0),
                                enabled = enabled,
                                onClick = { onSelect(i) },
                                shake = if (i == shakeCell) shakeOffset else null,
                                modifier = Modifier.weight(1f).fillMaxHeight(),
                                index = i,
                            )
                        }
                    }
                }
            }
            GridLines(thin = c.boardLineThin, thick = c.boardLineThick)
        }
    }
}

@Composable
private fun Cell(
    look: CellLook,
    row: Int,
    col: Int,
    pill: Dp,
    fontSize: TextUnit,
    noteDigits: NoteDigits,
    showFocusRing: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
    shake: (() -> Float)?,
    modifier: Modifier,
    index: Int,
) {
    val c = LocalSudokuColors.current
    val description = cellDescription(look, row + 1, col + 1)
    val fill = when {
        look.selected -> c.selection
        look.peer -> c.peer
        else -> Color.Transparent
    }
    val wrongHatch = c.error.copy(alpha = 0.19f)
    val hasNotes = look.notes.isNotEmpty()
    Box(
        contentAlignment = Alignment.Center,
        modifier = modifier
            .then(if (hasNotes) Modifier.notes(look, noteDigits, c.textEntry, c.sameDigit) else Modifier)
            .background(fill)
            .then(
                if (look.kind == CellKind.WRONG) {
                    Modifier.drawBehind {
                        val step = 5.dp.toPx()
                        val w = 1.5.dp.toPx()
                        clipRect {
                            var x = -size.height
                            while (x < size.width) {
                                // 135°: from bottom-left to top-right.
                                drawLine(wrongHatch, Offset(x, size.height), Offset(x + size.height, 0f), w)
                                x += step
                            }
                        }
                    }
                } else {
                    Modifier
                },
            )
            .then(
                when {
                    // Narrower, and instead of the selection outline, so it stays clear of the notes.
                    showFocusRing && hasNotes -> Modifier.border(NoteInset / 2, c.textGiven).border(NoteInset, c.surface)
                    look.selected -> Modifier.border(2.5.dp, c.primary)
                    else -> Modifier
                },
            )
            .then(
                if (showFocusRing && !hasNotes) {
                    Modifier.border(6.dp, c.textGiven).border(3.dp, c.surface)
                } else {
                    Modifier
                },
            )
            .focusProperties { canFocus = false }
            .clickable(enabled = enabled, onClick = onClick)
            .semantics {
                contentDescription = description
                selected = look.selected
            }
            .testTag("cell_$index"),
    ) {
        if (look.digit != 0) {
            val style = when (look.kind) {
                CellKind.GIVEN -> SudokuType.givenDigit.copy(color = c.textGiven)
                CellKind.WRONG -> SudokuType.wrongDigit.copy(color = c.error)
                else -> SudokuType.entryDigit.copy(color = c.textEntry)
            }
            Box(
                contentAlignment = Alignment.Center,
                modifier = Modifier
                    .size(pill)
                    .then(if (shake != null) Modifier.offset { IntOffset(shake().toInt(), 0) } else Modifier)
                    .then(if (look.sameDigit) Modifier.background(c.sameDigit, CircleShape) else Modifier),
            ) {
                Text(look.digit.toString(), style = style.copy(fontSize = fontSize))
            }
            if (look.kind == CellKind.WRONG) {
                Box(
                    Modifier
                        .align(Alignment.BottomCenter)
                        .offset(y = -(pill * 0.12f))
                        .fillMaxWidth(0.44f)
                        .height(2.5.dp)
                        .background(c.error, RoundedCornerShape(2.dp)),
                )
            }
        }
    }
}

/** The digits 1 to 9 at note size, measured once for the whole board: plain, and for a highlighted note. */
private class NoteDigits(val plain: List<TextLayoutResult>, val matching: List<TextLayoutResult>)

@Composable
private fun rememberNoteDigits(fontSize: TextUnit): NoteDigits {
    val measurer = rememberTextMeasurer()
    return remember(measurer, fontSize) {
        fun measured(style: TextStyle) = (1..9).map { measurer.measure("$it", style.copy(fontSize = fontSize)) }
        NoteDigits(plain = measured(SudokuType.noteDigit), matching = measured(SudokuType.matchingNoteDigit))
    }
}

/** Draws the cell's notes over everything else: 1, 2, 3 in the top row to 7, 8, 9 in the bottom row. */
private fun Modifier.notes(look: CellLook, digits: NoteDigits, color: Color, pill: Color) = drawWithContent {
    drawContent()
    val inset = NoteInset.toPx()
    val place = Size((size.width - inset * 2) / 3, (size.height - inset * 2) / 3)
    for (d in look.notes) {
        val center = Offset(
            inset + place.width * ((d - 1) % 3 + 0.5f),
            inset + place.height * ((d - 1) / 3 + 0.5f),
        )
        val matching = d == look.highlightedNote
        val digit = (if (matching) digits.matching else digits.plain)[d - 1]
        if (matching) drawCircle(pill, radius = place.minDimension / 2, center = center)
        drawText(digit, color, topLeft = center - Offset(digit.size.width / 2f, digit.size.height / 2f))
    }
}

@Composable
private fun cellDescription(look: CellLook, row: Int, col: Int): String {
    val base = when (look.kind) {
        CellKind.EMPTY -> if (look.notes.isEmpty()) {
            stringResource(R.string.cell_empty, row, col)
        } else {
            pluralStringResource(R.plurals.cell_notes, look.notes.size, row, col, look.notes.joinToString(", "))
        }
        CellKind.GIVEN -> stringResource(R.string.cell_given, row, col, look.digit)
        CellKind.ENTRY -> stringResource(R.string.cell_filled, row, col, look.digit)
        CellKind.WRONG -> stringResource(R.string.cell_wrong, row, col, look.digit)
    }
    return if (look.selected) stringResource(R.string.cell_selected, base) else base
}

@Composable
private fun GridLines(thin: Color, thick: Color) {
    Canvas(Modifier.fillMaxSize()) {
        val edge = ThickLine.toPx()
        val step = (size.width - edge * 2) / 9f
        for (k in 1 until 9) {
            val box = k % 3 == 0
            val p = edge + step * k
            val w = if (box) ThickLine.toPx() else ThinLine.toPx()
            drawLine(if (box) thick else thin, Offset(p, 0f), Offset(p, size.height), w)
            drawLine(if (box) thick else thin, Offset(0f, p), Offset(size.width, p), w)
        }
    }
}

private fun digitFor(key: Key): Int? = when (key) {
    Key.One, Key.NumPad1 -> 1
    Key.Two, Key.NumPad2 -> 2
    Key.Three, Key.NumPad3 -> 3
    Key.Four, Key.NumPad4 -> 4
    Key.Five, Key.NumPad5 -> 5
    Key.Six, Key.NumPad6 -> 6
    Key.Seven, Key.NumPad7 -> 7
    Key.Eight, Key.NumPad8 -> 8
    Key.Nine, Key.NumPad9 -> 9
    else -> null
}
