package io.github.mariamikv.sudoku

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import io.github.mariamikv.sudoku.settings.DataStoreThemeRepository
import io.github.mariamikv.sudoku.ui.SudokuApp
import io.github.mariamikv.sudoku.ui.theme.SudokuTheme

class MainActivity : ComponentActivity() {

    private val viewModel: GameViewModel by viewModels {
        viewModelFactory {
            initializer { GameViewModel(engineFactory = { (application as SudokuApplication).game }) }
        }
    }

    private val settings: SettingsViewModel by viewModels {
        viewModelFactory {
            initializer { SettingsViewModel(DataStoreThemeRepository(application)) }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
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
                SudokuApp(viewModel, settings)
            }
        }
    }
}
