package io.github.mariamikv.sudoku.ui.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalContext

/** The app's own accent (also the built-in schemes' `primary`). */
val BrandAccentLight = Color(0xFF3F51B5)
val BrandAccentDark = Color(0xFFB8C3FF)

private val Light = lightColorScheme(
    primary = BrandAccentLight,
    onPrimary = Color.White,
    primaryContainer = Color(0xFFDDE1FF),
    onPrimaryContainer = Color(0xFF001257),
    secondaryContainer = Color(0xFFE1E0F9),
    background = Color(0xFFFDF8F3),
    surface = Color(0xFFFDF8F3),
)

private val Dark = darkColorScheme(
    primary = BrandAccentDark,
    onPrimary = Color(0xFF002388),
    primaryContainer = Color(0xFF2F3F9E),
    onPrimaryContainer = Color(0xFFDDE1FF),
    secondaryContainer = Color(0xFF45455A),
    background = Color(0xFF15130F),
    surface = Color(0xFF15130F),
)

/** Material 3 theme. Uses wallpaper colours on Android 12+ and follows the system light/dark setting. */
@Composable
fun SudokuTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    dynamicColor: Boolean = true,
    content: @Composable () -> Unit,
) {
    val colors = when {
        dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
            val context = LocalContext.current
            if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        }
        darkTheme -> Dark
        else -> Light
    }
    MaterialTheme(colorScheme = colors, content = content)
}


/** Below this saturation, `primary` reads as grey next to the givens. */
private const val MIN_ENTRY_SATURATION = 0.15f

/**
 * Colour for the player's digits on the board. Normally `primary`; but
 * wallpaper (dynamic) colours from a grey or monochrome wallpaper make
 * `primary` almost the same as the givens' `onSurface`, so then the app's own
 * accent for this light/dark mode is used instead.
 */
fun ColorScheme.playerEntryColor(): Color {
    val max = maxOf(primary.red, primary.green, primary.blue)
    val min = minOf(primary.red, primary.green, primary.blue)
    val saturation = if (max == 0f) 0f else (max - min) / max
    if (saturation >= MIN_ENTRY_SATURATION) return primary
    return if (surface.luminance() < 0.5f) BrandAccentDark else BrandAccentLight
}
