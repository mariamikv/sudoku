package io.github.mariamikv.sudoku.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider

/** Material slots filled from the design tokens, so stock components match the palette. */
fun SudokuColors.toColorScheme(): ColorScheme {
    val base = if (isDark) darkColorScheme() else lightColorScheme()
    return base.copy(
        primary = primary,
        onPrimary = onPrimary,
        primaryContainer = tonal,
        onPrimaryContainer = primary,
        secondary = primary,
        onSecondary = onPrimary,
        secondaryContainer = tonal,
        onSecondaryContainer = primary,
        background = background,
        onBackground = textGiven,
        surface = surface,
        onSurface = textGiven,
        surfaceVariant = note,
        onSurfaceVariant = textMuted,
        surfaceContainerLowest = surface,
        surfaceContainerLow = surface,
        surfaceContainer = surface,
        surfaceContainerHigh = surface,
        surfaceContainerHighest = surface,
        surfaceBright = surface,
        surfaceDim = background,
        error = error,
        onError = surface,
        outline = boardLineThin,
        outlineVariant = rule,
        scrim = scrim,
    )
}

/**
 * The app theme: the fixed "paper and ink" palette (no wallpaper colours),
 * light or dark. Board-only tokens are in [LocalSudokuColors].
 */
@Composable
fun SudokuTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    val colors = if (darkTheme) DarkSudokuColors else LightSudokuColors
    CompositionLocalProvider(LocalSudokuColors provides colors) {
        MaterialTheme(
            colorScheme = colors.toColorScheme(),
            typography = SudokuTypography,
            shapes = SudokuShapes,
            content = content,
        )
    }
}
