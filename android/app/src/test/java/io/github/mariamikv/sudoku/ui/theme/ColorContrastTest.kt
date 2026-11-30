package io.github.mariamikv.sudoku.ui.theme

import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * visual-design spec, "Colour Contrast": every pair the design's colour board
 * lists meets WCAG 2.x, 4.5:1 for text and 3:1 for lines, icons and focus
 * rings, in both themes.
 */
class ColorContrastTest {

    private data class Pair(val name: String, val fg: Color, val bg: Color, val min: Double)

    private fun pairs(c: SudokuColors): List<Pair> {
        val text = 4.5
        val ui = 3.0
        return listOf(
            Pair("primary on surface", c.primary, c.surface, text),
            Pair("primary on background", c.primary, c.background, text),
            Pair("onPrimary on primary", c.onPrimary, c.primary, text),
            Pair("thin line on surface", c.boardLineThin, c.surface, ui),
            Pair("thin line on peer", c.boardLineThin, c.peer, ui),
            Pair("thick line on surface", c.boardLineThick, c.surface, ui),
            Pair("given on surface", c.textGiven, c.surface, text),
            Pair("given on selection", c.textGiven, c.selection, text),
            Pair("given on peer", c.textGiven, c.peer, text),
            Pair("given on same digit", c.textGiven, c.sameDigit, text),
            Pair("entry on surface", c.textEntry, c.surface, text),
            Pair("entry on selection", c.textEntry, c.selection, text),
            Pair("entry on peer", c.textEntry, c.peer, text),
            Pair("entry on same digit", c.textEntry, c.sameDigit, text),
            Pair("muted on surface", c.textMuted, c.surface, text),
            Pair("muted on background", c.textMuted, c.background, text),
            Pair("error on surface", c.error, c.surface, text),
            Pair("error on selection", c.error, c.selection, text),
            Pair("error on peer", c.error, c.peer, text),
            Pair("success on surface", c.success, c.surface, text),
            Pair("success on background", c.success, c.background, text),
            Pair("selection outline on selection", c.primary, c.selection, ui),
            Pair("focus ring on background", c.primary, c.background, ui),
            Pair("primary on tonal", c.primary, c.tonal, text),
        )
    }

    private fun check(name: String, colors: SudokuColors) {
        val failures = pairs(colors).mapNotNull { p ->
            val r = contrastRatio(p.fg, p.bg)
            if (r + 1e-9 < p.min) "$name ${p.name}: %.2f < %.1f".format(r, p.min) else null
        }
        assertTrue(failures.joinToString("\n"), failures.isEmpty())
    }

    @Test fun lightPairsMeetTheirMinimum() = check("light", LightSudokuColors)

    @Test fun darkPairsMeetTheirMinimum() = check("dark", DarkSudokuColors)

    @Test
    fun ratioMatchesWcagReferenceValues() {
        assertEquals(21.0, contrastRatio(Color.Black, Color.White), 0.01)
        assertEquals(1.0, contrastRatio(Color.White, Color.White), 0.001)
        // Design board: primary #2B4C7E on surface #FFFCF5 is 8.4:1.
        assertEquals(8.4, contrastRatio(LightSudokuColors.primary, LightSudokuColors.surface), 0.1)
    }

    /** Player digits stay distinct from givens with a fixed palette (no wallpaper colours). */
    @Test
    fun playerDigitsDifferFromGivens() {
        for (c in listOf(LightSudokuColors, DarkSudokuColors)) {
            assertNotEquals(c.textGiven, c.textEntry)
        }
    }
}
