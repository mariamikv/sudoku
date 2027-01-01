package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Radius
import io.github.mariamikv.sudoku.ui.theme.Space
import io.github.mariamikv.sudoku.ui.theme.SudokuType

/**
 * The number pad (game-screen spec, "Number Pad"): 1–5 on the first row, 6–9
 * and Erase on the second. Each key shows how many more of its digit are
 * needed. A digit with none left shows the completed state and does nothing
 * (it stays focusable). In notes mode the digits are drawn small, like the
 * notes they write. Never mirrored in right-to-left layouts.
 */
@Composable
fun NumberPad(
    remaining: ByteArray,
    notesMode: Boolean,
    enabled: Boolean,
    onDigit: (Int) -> Unit,
    onErase: () -> Unit,
    modifier: Modifier = Modifier,
) {
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Space.s2)) {
            for (row in 0 until 2) {
                Row(horizontalArrangement = Arrangement.spacedBy(Space.s2)) {
                    for (col in 0 until 5) {
                        val d = row * 5 + col + 1
                        val keyModifier = Modifier.weight(1f)
                        if (d <= 9) {
                            DigitKey(d, remaining[d - 1].toInt(), notesMode, enabled, { onDigit(d) }, keyModifier)
                        } else {
                            EraseKey(enabled, onErase, keyModifier)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun DigitKey(
    digit: Int,
    left: Int,
    notesMode: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier,
) {
    val c = LocalSudokuColors.current
    val done = left == 0
    val note = notesMode && !done
    val description = when {
        done -> stringResource(R.string.key_done, digit)
        note -> stringResource(R.string.key_note, digit)
        else -> stringResource(R.string.key_digit, digit, left)
    }
    val dashColor = c.boardLineThin
    Surface(
        onClick = { if (!done) onClick() },
        enabled = enabled,
        shape = RoundedCornerShape(Radius.key),
        color = if (done) c.background else c.surface,
        contentColor = if (done) c.textMuted else c.textGiven,
        border = if (done) null else BorderStroke(1.dp, c.rule),
        modifier = modifier
            .heightIn(min = 60.dp)
            .then(
                if (done) {
                    Modifier.drawWithContent {
                        drawContent()
                        val w = 1.5.dp.toPx()
                        drawRoundRect(
                            dashColor,
                            topLeft = androidx.compose.ui.geometry.Offset(w / 2, w / 2),
                            size = androidx.compose.ui.geometry.Size(size.width - w, size.height - w),
                            cornerRadius = CornerRadius(Radius.key.toPx()),
                            style = Stroke(w, pathEffect = PathEffect.dashPathEffect(floatArrayOf(5.dp.toPx(), 4.dp.toPx()))),
                        )
                    }
                } else {
                    Modifier
                },
            )
            .testTag("digit_$digit")
            .clearAndSetSemantics {
                contentDescription = description
                role = Role.Button
                if (enabled) onClick { if (!done) onClick(); true }
            },
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(5.dp, Alignment.CenterVertically),
        ) {
            Box(contentAlignment = Alignment.Center) {
                val style = SudokuType.padDigit.copy(fontSize = fixedSp(24f))
                if (note) {
                    // Keeps the big digit's room, so "4 left" stays where it is.
                    Text(digit.toString(), style = style, color = Color.Transparent)
                    Text(digit.toString(), style = style.copy(fontSize = fixedSp(16f)), color = c.textEntry)
                } else {
                    Text(digit.toString(), style = style)
                }
            }
            if (done) {
                Icon(
                    painterResource(R.drawable.ic_check),
                    contentDescription = null,
                    tint = c.textMuted,
                    modifier = Modifier.size(14.dp),
                )
            } else {
                Text(
                    stringResource(R.string.key_left, left),
                    style = SudokuType.padCount.copy(fontSize = fixedSp(12f)),
                    color = c.textMuted,
                )
            }
        }
    }
}

@Composable
private fun EraseKey(enabled: Boolean, onClick: () -> Unit, modifier: Modifier) {
    val c = LocalSudokuColors.current
    Surface(
        onClick = onClick,
        enabled = enabled,
        shape = RoundedCornerShape(Radius.key),
        color = c.surface,
        contentColor = c.primary,
        border = BorderStroke(1.dp, c.rule),
        modifier = modifier.heightIn(min = 60.dp).testTag("erase"),
    ) {
        Column(verticalArrangement = Arrangement.Center, horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                stringResource(R.string.erase),
                style = MaterialTheme.typography.labelLarge.copy(fontSize = fixedSp(15f)),
                maxLines = 1,
            )
        }
    }
}

/**
 * Key labels keep their design size at any font scale, like the board digits
 * (visual-design spec, "Font Scaling"): the keys are already large targets and
 * would otherwise overflow at 200 %.
 */
@Composable
private fun fixedSp(size: Float): androidx.compose.ui.unit.TextUnit =
    with(androidx.compose.ui.platform.LocalDensity.current) { size.dp.toSp() }
