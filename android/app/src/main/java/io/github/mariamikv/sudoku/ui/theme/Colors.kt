package io.github.mariamikv.sudoku.ui.theme

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow

/**
 * "Paper and ink" colour tokens from the design's colour board
 * (redesign-paper-and-ink, design.md §7). A fixed palette: no wallpaper colours.
 */
@Immutable
data class SudokuColors(
    /** App ground (paper / ink). */
    val background: Color,
    /** Board, sheets, cards. */
    val surface: Color,
    /** Raised surfaces in dark mode (rows, sheet content); equals surface in light. */
    val raised: Color,
    /** Accent, primary button, focus ring, selection outline. */
    val primary: Color,
    val primaryPressed: Color,
    val onPrimary: Color,
    /** Tonal button fill and pressed tint. */
    val tonal: Color,
    val boardLineThin: Color,
    val boardLineThick: Color,
    val textGiven: Color,
    val textEntry: Color,
    val textMuted: Color,
    val selection: Color,
    val peer: Color,
    val sameDigit: Color,
    val error: Color,
    val success: Color,
    /** Hairlines and key / row borders. */
    val rule: Color,
    /** Notes and the theme control track. */
    val note: Color,
    val track: Color,
    val handle: Color,
    val scrim: Color,
    val disabledBackground: Color,
    val disabledText: Color,
    val disabledBorder: Color,
    val isDark: Boolean,
)

val LightSudokuColors = SudokuColors(
    background = Color(0xFFF6F1E7),
    surface = Color(0xFFFFFCF5),
    raised = Color(0xFFFFFCF5),
    primary = Color(0xFF2B4C7E),
    primaryPressed = Color(0xFF1F3A63),
    onPrimary = Color(0xFFFFFFFF),
    tonal = Color(0xFFE3E8F0),
    boardLineThin = Color(0xFF857B6A),
    boardLineThick = Color(0xFF2A251F),
    textGiven = Color(0xFF1F1B16),
    textEntry = Color(0xFF2B4C7E),
    textMuted = Color(0xFF5F574B),
    selection = Color(0xFFD6E1F2),
    peer = Color(0xFFECE5D6),
    sameDigit = Color(0xFFC3D3EC),
    error = Color(0xFFA8261C),
    success = Color(0xFF2D6A3E),
    rule = Color(0xFFE2DACB),
    note = Color(0xFFF1EBDD),
    track = Color(0xFFECE5D6),
    handle = Color(0xFF857B6A),
    scrim = Color(0x731F1B16), // 45 %
    disabledBackground = Color(0xFFE6E0D4),
    disabledText = Color(0xFF857B6A),
    disabledBorder = Color(0xFFC9C1B2),
    isDark = false,
)

val DarkSudokuColors = SudokuColors(
    background = Color(0xFF14120E),
    surface = Color(0xFF1E1B16),
    raised = Color(0xFF24211B),
    primary = Color(0xFFA9C2EE),
    primaryPressed = Color(0xFF8EAADC),
    onPrimary = Color(0xFF0F2140),
    tonal = Color(0xFF2C3444),
    boardLineThin = Color(0xFF7F7567),
    boardLineThick = Color(0xFFD9D0C0),
    textGiven = Color(0xFFF1EADC),
    textEntry = Color(0xFFA9C2EE),
    textMuted = Color(0xFFB3A996),
    selection = Color(0xFF2E405F),
    peer = Color(0xFF2A261F),
    sameDigit = Color(0xFF32466A),
    error = Color(0xFFF7B7B0),
    success = Color(0xFF93CFA0),
    rule = Color(0xFF36312A),
    note = Color(0xFF2A261F),
    track = Color(0xFF2A261F),
    handle = Color(0xFF8C8272),
    scrim = Color(0x99000000), // 60 %
    disabledBackground = Color(0xFF2A261F),
    disabledText = Color(0xFF8C8272),
    disabledBorder = Color(0xFF4A443A),
    isDark = true,
)

/** Board-only and other tokens that Material's ColorScheme has no slot for. */
val LocalSudokuColors = staticCompositionLocalOf { LightSudokuColors }

/** WCAG 2.x contrast ratio between two opaque colours (1 to 21). */
fun contrastRatio(a: Color, b: Color): Double {
    val la = relativeLuminance(a)
    val lb = relativeLuminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
}

private fun relativeLuminance(c: Color): Double {
    fun channel(v: Float): Double {
        val s = v.toDouble()
        return if (s <= 0.04045) s / 12.92 else ((s + 0.055) / 1.055).pow(2.4)
    }
    return 0.2126 * channel(c.red) + 0.7152 * channel(c.green) + 0.0722 * channel(c.blue)
}
