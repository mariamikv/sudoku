package io.github.mariamikv.sudoku.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.runtime.Composable

private val MarkInk = Color(0xFF2B4C7E)
private val MarkPaper = Color(0xFFF6F1E7)

/**
 * The app mark from the design's icon board: an ink-blue tile with a 3x3 grid
 * of outlined squares and a filled centre square. Same in light and dark.
 * Decorative; callers give it a label when it stands alone.
 */
@Composable
fun AppMark(modifier: Modifier = Modifier) {
    Canvas(modifier) {
        val u = size.minDimension / 100f
        drawRoundRect(MarkInk, cornerRadius = CornerRadius(24 * u))
        val stroke = Stroke(width = 4.5f * u)
        for (row in 0 until 3) {
            for (col in 0 until 3) {
                if (row == 1 && col == 1) {
                    drawRoundRect(
                        MarkPaper,
                        topLeft = Offset(39.75f * u, 39.75f * u),
                        size = Size(20.5f * u, 20.5f * u),
                        cornerRadius = CornerRadius(5 * u),
                    )
                } else {
                    drawRoundRect(
                        MarkPaper,
                        topLeft = Offset((19 + 23 * col) * u, (19 + 23 * row) * u),
                        size = Size(16 * u, 16 * u),
                        cornerRadius = CornerRadius(3.5f * u),
                        style = stroke,
                    )
                }
            }
        }
    }
}
