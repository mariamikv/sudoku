package io.github.mariamikv.sudoku.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import io.github.mariamikv.sudoku.R

// Bundled variable fonts (SIL OFL 1.1, licences in assets/licenses). Each
// weight is an instance of the same file with its `wght` axis set.

private fun inter(weight: FontWeight) = Font(
    R.font.inter,
    weight = weight,
    variationSettings = FontVariation.Settings(FontVariation.weight(weight.weight)),
)

/** Fraunces at a display optical size (titles are 30–44sp). */
private fun fraunces(weight: FontWeight) = Font(
    R.font.fraunces,
    weight = weight,
    variationSettings = FontVariation.Settings(
        FontVariation.weight(weight.weight),
        FontVariation.Setting("opsz", 48f),
    ),
)

/** Interface text and digits. */
val InterFamily = FontFamily(
    inter(FontWeight.Normal),
    inter(FontWeight.Medium),
    inter(FontWeight.SemiBold),
    inter(FontWeight.Bold),
)

/** Wordmark, screen titles and card titles. */
val FrauncesFamily = FontFamily(
    fraunces(FontWeight.Medium),
    fraunces(FontWeight.SemiBold),
)

private val inter = TextStyle(fontFamily = InterFamily)

/** Material roles mapped to the design's type ramp. */
val SudokuTypography = Typography(
    headlineLarge = TextStyle(
        fontFamily = FrauncesFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 34.sp,
        lineHeight = 38.sp,
    ),
    titleLarge = inter.copy(fontWeight = FontWeight.SemiBold, fontSize = 22.sp, lineHeight = 28.sp),
    titleMedium = inter.copy(fontWeight = FontWeight.SemiBold, fontSize = 18.sp, lineHeight = 24.sp),
    titleSmall = inter.copy(fontWeight = FontWeight.SemiBold, fontSize = 14.sp, lineHeight = 20.sp),
    labelLarge = inter.copy(fontWeight = FontWeight.SemiBold, fontSize = 16.sp, lineHeight = 22.sp),
    labelMedium = inter.copy(fontWeight = FontWeight.Medium, fontSize = 12.sp, lineHeight = 16.sp),
    bodyLarge = inter.copy(fontWeight = FontWeight.Normal, fontSize = 17.sp, lineHeight = 27.sp),
    bodyMedium = inter.copy(fontWeight = FontWeight.Normal, fontSize = 14.sp, lineHeight = 20.sp),
    bodySmall = inter.copy(fontWeight = FontWeight.Normal, fontSize = 12.sp, lineHeight = 16.sp),
)

/** Styles with no Material role. Digit sizes on the board come from the cell size. */
object SudokuType {
    private const val FIGURES = "tnum, lnum"

    val wordmark = TextStyle(
        fontFamily = FrauncesFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 44.sp,
        lineHeight = 48.sp,
        letterSpacing = (-0.02).em,
    )
    val cardTitle = TextStyle(fontFamily = FrauncesFamily, fontWeight = FontWeight.SemiBold, fontSize = 30.sp)

    val givenDigit = inter.copy(fontWeight = FontWeight.Bold, fontFeatureSettings = FIGURES)
    val entryDigit = inter.copy(fontWeight = FontWeight.Normal, fontFeatureSettings = FIGURES)
    val wrongDigit = inter.copy(fontWeight = FontWeight.Medium, fontFeatureSettings = FIGURES)
    val noteDigit = inter.copy(fontWeight = FontWeight.Normal, fontFeatureSettings = FIGURES)
    val matchingNoteDigit = noteDigit.copy(fontWeight = FontWeight.SemiBold)
    val padDigit = inter.copy(fontWeight = FontWeight.Medium, fontSize = 24.sp, fontFeatureSettings = FIGURES)
    val padCount = inter.copy(fontWeight = FontWeight.Medium, fontSize = 12.sp, fontFeatureSettings = FIGURES)
}
