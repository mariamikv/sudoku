package io.github.mariamikv.sudoku

import android.graphics.Color
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import io.github.mariamikv.sudoku.settings.DataStoreThemeRepository
import io.github.mariamikv.sudoku.ui.SudokuApp
import io.github.mariamikv.sudoku.ui.theme.SudokuTheme

class MainActivity : ComponentActivity() {

    private val playCounts get() = (application as SudokuApplication).playCounts

    private val viewModel: GameViewModel by viewModels {
        viewModelFactory {
            initializer {
                GameViewModel(
                    engineFactory = { (application as SudokuApplication).game },
                    onGameStartedOrEnded = playCounts::onGameStartedOrEnded,
                )
            }
        }
    }

    private val settings: SettingsViewModel by viewModels {
        viewModelFactory {
            initializer { SettingsViewModel(DataStoreThemeRepository(application)) }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        val splash = installSplashScreen()
        super.onCreate(savedInstanceState)
        // Keep the splash screen until the save has been read, so Home appears complete.
        splash.setKeepOnScreenCondition { viewModel.state.value.snapshot == null }
        splash.setOnExitAnimationListener { provider ->
            val reduceMotion = Settings.Global.getFloat(
                contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f,
            ) == 0f
            if (reduceMotion) {
                provider.remove()
                return@setOnExitAnimationListener
            }
            // Icon 1 → 0.85 and fade, 220 ms (design motion list, "Splash exit").
            provider.iconView.animate().scaleX(0.85f).scaleY(0.85f).setDuration(220).start()
            provider.view.animate().alpha(0f).setDuration(220).withEndAction { provider.remove() }.start()
        }
        enableEdgeToEdge()
        setContent {
            val theme by settings.theme.collectAsStateWithLifecycle()
            val dark = theme.isDark(systemDark = isSystemInDarkTheme())
            // System bar icons follow the app's theme, which may differ from the system's.
            DisposableEffect(dark) {
                val style = SystemBarStyle.auto(Color.TRANSPARENT, Color.TRANSPARENT) { dark }
                enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
                onDispose {}
            }
            SudokuTheme(darkTheme = dark) {
                SudokuApp(viewModel, settings, playCounts)
            }
        }
    }

    override fun onStart() {
        super.onStart()
        playCounts.onAppInFront()
    }
}
