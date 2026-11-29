package io.github.mariamikv.sudoku.ui.theme

import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Player entries must look different from the givens (game-screen spec, Board
 * Rendering). Wallpaper (dynamic) colours can make `primary` almost grey, the
 * same as the givens' `onSurface`; then the app's own accent is used instead.
 */
class EntryColorTest {

    @Test
    fun colourfulDynamicPrimaryIsKept() {
        val blue = Color(0xFFA8C7FA)
        val scheme = darkColorScheme(primary = blue, onSurface = Color(0xFFE3E2E6), surface = Color(0xFF131314))
        assertEquals(blue, scheme.playerEntryColor())
    }

    @Test
    fun monochromeDarkPrimaryFallsBackToTheDarkAccent() {
        // Pixel 10 in dark mode with a monochrome wallpaper: primary is near-white.
        val scheme = darkColorScheme(
            primary = Color(0xFFE2E2E2),
            onSurface = Color(0xFFE5E2E1),
            surface = Color(0xFF131313),
        )
        assertEquals(BrandAccentDark, scheme.playerEntryColor())
    }

    @Test
    fun monochromeLightPrimaryFallsBackToTheLightAccent() {
        val scheme = lightColorScheme(
            primary = Color(0xFF1F1F1F),
            onSurface = Color(0xFF1C1B1B),
            surface = Color(0xFFFCF8F8),
        )
        assertEquals(BrandAccentLight, scheme.playerEntryColor())
    }

    @Test
    fun builtInSchemesUseTheirOwnPrimary() {
        assertEquals(BrandAccentLight, lightColorScheme(primary = BrandAccentLight).playerEntryColor())
        assertEquals(BrandAccentDark, darkColorScheme(primary = BrandAccentDark).playerEntryColor())
    }
}
