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
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Radius
import io.github.mariamikv.sudoku.ui.theme.SudokuType

private val ThinLine = 1.dp
private val ThickLine = 2.5.dp

/**
 * The 9x9 board (game-screen spec, "Board Rendering"). Every state has a cue
 * besides colour: selection = fill + inset outline; peers = tint; same digit =
 * a round pill; wrong = error colour + underline bar + hatching; keyboard
 * focus = a double ring. Never mirrored in right-to-left layouts.
 *
 * The board is one keyboard focus stop: arrow keys move the selection, 1–9
 * enter a digit and Backspace / Delete erase.
 */
@Composable
fun Board(
    snapshot: GameSnapshot,
    enabled: Boolean,
    onSelect: (Int) -> Unit,
    onDigit: (Int) -> Unit,
    onErase: () -> Unit,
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
                    when (e.key) {
                        Key.DirectionLeft -> onSelect(moveSelection(sel, 0, -1))
                        Key.DirectionRight -> onSelect(moveSelection(sel, 0, 1))
                        Key.DirectionUp -> onSelect(moveSelection(sel, -1, 0))
                        Key.DirectionDown -> onSelect(moveSelection(sel, 1, 0))
                        Key.Backspace, Key.Delete -> onErase()
                        else -> digitFor(e.key)?.let(onDigit) ?: return@onPreviewKeyEvent false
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
    pill: androidx.compose.ui.unit.Dp,
    fontSize: androidx.compose.ui.unit.TextUnit,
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
    Box(
        contentAlignment = Alignment.Center,
        modifier = modifier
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
            .then(if (look.selected) Modifier.border(2.5.dp, c.primary) else Modifier)
            .then(
                if (showFocusRing) {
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

@Composable
private fun cellDescription(look: CellLook, row: Int, col: Int): String {
    val base = when (look.kind) {
        CellKind.EMPTY -> stringResource(R.string.cell_empty, row, col)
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
