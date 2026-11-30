package io.github.mariamikv.sudoku.ui.theme

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Shapes
import androidx.compose.ui.unit.dp

/** 4dp spacing scale from the design's type board. */
object Space {
    val s1 = 4.dp // icon to label
    val s2 = 8.dp // board margin, key gap
    val s3 = 12.dp // button stack
    val s4 = 16.dp // screen padding
    val s5 = 20.dp // Home padding
    val s6 = 24.dp // section gap
    val s7 = 32.dp // hero gap
    val s8 = 48.dp

    /** Minimum touch target on Android. */
    val minTarget = 48.dp
}

/** Corner radii from the design's type board. */
object Radius {
    val xs = 4.dp // bars
    val board = 8.dp
    val key = 14.dp // keys, notes
    val button = 20.dp // buttons, rows
    val sheet = 28.dp // sheet top
}

val SudokuShapes = Shapes(
    extraSmall = RoundedCornerShape(Radius.xs),
    small = RoundedCornerShape(Radius.board),
    medium = RoundedCornerShape(Radius.key),
    large = RoundedCornerShape(Radius.button),
    extraLarge = RoundedCornerShape(Radius.sheet),
)
