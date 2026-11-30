package io.github.mariamikv.sudoku.ui.theme

import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.junit.Assert.assertEquals
import org.junit.Test

/** visual-design spec: "Typography" and "Spacing, Shape and Elevation" (design type board). */
class TypeAndShapeTest {

    @Test
    fun materialRampFollowsTheDesign() {
        val t = SudokuTypography
        assertEquals(34.sp, t.headlineLarge.fontSize) // screen title, Fraunces
        assertEquals(FrauncesFamily, t.headlineLarge.fontFamily)
        assertEquals(22.sp, t.titleLarge.fontSize) // sheet title
        assertEquals(FontWeight.SemiBold, t.titleLarge.fontWeight)
        assertEquals(18.sp, t.titleMedium.fontSize) // bar title
        assertEquals(16.sp, t.labelLarge.fontSize) // buttons (16sp on Android)
        assertEquals(17.sp, t.bodyLarge.fontSize)
        assertEquals(27.sp, t.bodyLarge.lineHeight)
        assertEquals(14.sp, t.bodyMedium.fontSize)
        for (style in listOf(t.titleLarge, t.labelLarge, t.bodyLarge, t.bodyMedium)) {
            assertEquals(InterFamily, style.fontFamily)
        }
    }

    @Test
    fun digitsUseTabularLiningFigures() {
        for (style in listOf(SudokuType.givenDigit, SudokuType.entryDigit, SudokuType.padDigit)) {
            assertEquals("tnum, lnum", style.fontFeatureSettings)
            assertEquals(InterFamily, style.fontFamily)
        }
        assertEquals(FontWeight.Bold, SudokuType.givenDigit.fontWeight)
        assertEquals(FontWeight.Normal, SudokuType.entryDigit.fontWeight)
        assertEquals(FontWeight.Medium, SudokuType.wrongDigit.fontWeight)
        assertEquals(24.sp, SudokuType.padDigit.fontSize)
        assertEquals(12.sp, SudokuType.padCount.fontSize)
    }

    @Test
    fun displayStylesUseFraunces() {
        assertEquals(FrauncesFamily, SudokuType.wordmark.fontFamily)
        assertEquals(44.sp, SudokuType.wordmark.fontSize)
        assertEquals(FrauncesFamily, SudokuType.cardTitle.fontFamily)
        assertEquals(30.sp, SudokuType.cardTitle.fontSize)
    }

    @Test
    fun spacingAndRadiiScales() {
        assertEquals(
            listOf(4.dp, 8.dp, 12.dp, 16.dp, 20.dp, 24.dp, 32.dp, 48.dp),
            listOf(Space.s1, Space.s2, Space.s3, Space.s4, Space.s5, Space.s6, Space.s7, Space.s8),
        )
        assertEquals(
            listOf(4.dp, 8.dp, 14.dp, 20.dp, 28.dp),
            listOf(Radius.xs, Radius.board, Radius.key, Radius.button, Radius.sheet),
        )
        assertEquals(48.dp, Space.minTarget)
    }
}
