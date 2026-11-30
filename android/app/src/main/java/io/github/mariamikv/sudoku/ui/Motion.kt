package io.github.mariamikv.sudoku.ui

import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext

/**
 * True when the system asks for reduced motion (Settings › Accessibility ›
 * Remove animations, which sets the animator duration scale to 0). Animations
 * then use their fallback (visual-design spec, "Motion").
 */
@Composable
fun rememberReduceMotion(): Boolean {
    val resolver = LocalContext.current.contentResolver
    return remember(resolver) {
        Settings.Global.getFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
    }
}
