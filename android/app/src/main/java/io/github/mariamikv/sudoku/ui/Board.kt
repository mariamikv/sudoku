package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.WrongEntry
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors

/**
 * The 9x9 board. Highlights the selected cell, its row, column and box, and
 * every cell with the same digit. A wrong entry ([flash]) shows in red.
 */
@Composable
fun Board(
    snapshot: GameSnapshot,
    flash: WrongEntry?,
    enabled: Boolean,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val selected = snapshot.selected?.toInt()
    val selectedValue = selected?.let { snapshot.cells[it].toInt() } ?: 0
    val flashIndex = flash?.index?.toInt()

    BoxWithConstraints(
        modifier
            .aspectRatio(1f)
            .border(2.dp, colors.onSurface),
    ) {
        val fontSize: TextUnit = with(LocalDensity.current) { (maxWidth / 9 * 0.55f).toSp() }
        Column(Modifier.fillMaxSize()) {
            for (r in 0 until 9) {
                Row(Modifier.weight(1f)) {
                    for (c in 0 until 9) {
                        val i = r * 9 + c
                        val value = snapshot.cells[i].toInt()
                        val given = snapshot.givens[i]
                        val related = selected != null && isPeer(i, selected)
                        val background = when {
                            i == flashIndex -> colors.errorContainer
                            i == selected -> colors.primaryContainer
                            value != 0 && value == selectedValue -> colors.secondaryContainer
                            related -> colors.surfaceContainerHighest
                            else -> Color.Transparent
                        }
                        val description = when {
                            value == 0 -> stringResource(R.string.cell_empty, r + 1, c + 1)
                            given -> stringResource(R.string.cell_given, r + 1, c + 1, value)
                            else -> stringResource(R.string.cell_filled, r + 1, c + 1, value)
                        }
                        Box(
                            contentAlignment = Alignment.Center,
                            modifier = Modifier
                                .weight(1f)
                                .fillMaxHeight()
                                .background(background)
                                .clickable(enabled = enabled) { onSelect(i) }
                                .semantics {
                                    contentDescription = description
                                    this.selected = i == selected
                                }
                                .testTag("cell_$i"),
                        ) {
                            when {
                                i == flashIndex -> Text(
                                    text = flash.digit.toString(),
                                    color = colors.error,
                                    fontSize = fontSize,
                                    fontWeight = FontWeight.Medium,
                                )
                                value != 0 -> Text(
                                    text = value.toString(),
                                    color = if (given) colors.onSurface else LocalSudokuColors.current.textEntry,
                                    fontSize = fontSize,
                                    fontWeight = if (given) FontWeight.Bold else FontWeight.Normal,
                                )
                            }
                        }
                    }
                }
            }
        }
        GridLines(thin = colors.outlineVariant, thick = colors.onSurface)
    }
}

@Composable
private fun GridLines(thin: Color, thick: Color) {
    Canvas(Modifier.fillMaxSize()) {
        val step = size.width / 9f
        for (k in 1 until 9) {
            val boxEdge = k % 3 == 0
            val color = if (boxEdge) thick else thin
            val width = if (boxEdge) 2.dp.toPx() else 1.dp.toPx()
            val p = step * k
            drawLine(color, Offset(p, 0f), Offset(p, size.height), width)
            drawLine(color, Offset(0f, p), Offset(size.width, p), width)
        }
    }
}

private fun isPeer(a: Int, b: Int): Boolean {
    val (ra, ca) = a / 9 to a % 9
    val (rb, cb) = b / 9 to b % 9
    return ra == rb || ca == cb || (ra / 3 == rb / 3 && ca / 3 == cb / 3)
}
