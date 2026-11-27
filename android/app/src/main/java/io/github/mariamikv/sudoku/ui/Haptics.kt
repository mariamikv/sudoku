package io.github.mariamikv.sudoku.ui

import android.content.Context
import android.os.Build
import android.os.VibrationAttributes
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.provider.Settings
import android.view.HapticFeedbackConstants
import android.view.View

/** Error vibrations (spec: game-screen "Wrong Entry Feedback"). */
object Haptics {

    /** Short "reject" haptic for a wrong digit. */
    fun mistake(view: View) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            // Respects the system haptics setting automatically.
            view.performHapticFeedback(HapticFeedbackConstants.REJECT)
        } else {
            vibrate(view.context, 50)
        }
    }

    /** Longer, stronger buzz for the third mistake, before the game-over popup. */
    fun gameOver(view: View) = vibrate(view.context, 150)

    private fun vibrate(context: Context, millis: Long) {
        val effect = VibrationEffect.createOneShot(millis, VibrationEffect.DEFAULT_AMPLITUDE)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val vibrator = context.getSystemService(VibratorManager::class.java)?.defaultVibrator
            if (vibrator?.hasVibrator() != true) return
            // USAGE_TOUCH makes the system apply the user's touch-feedback setting.
            vibrator.vibrate(effect, VibrationAttributes.createForUsage(VibrationAttributes.USAGE_TOUCH))
        } else {
            if (!legacyHapticsEnabled(context)) return
            @Suppress("DEPRECATION")
            val vibrator = context.getSystemService(Vibrator::class.java)
            if (vibrator?.hasVibrator() != true) return
            vibrator.vibrate(effect)
        }
    }

    @Suppress("DEPRECATION") // the only way to read the setting before Android 13
    private fun legacyHapticsEnabled(context: Context): Boolean =
        Settings.System.getInt(context.contentResolver, Settings.System.HAPTIC_FEEDBACK_ENABLED, 1) != 0
}
