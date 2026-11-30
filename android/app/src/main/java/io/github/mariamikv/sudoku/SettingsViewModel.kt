package io.github.mariamikv.sudoku

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import io.github.mariamikv.sudoku.settings.ThemePreference
import io.github.mariamikv.sudoku.settings.ThemeRepository
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

/** The Settings sheet's state: the theme choice, System until the player picks another. */
class SettingsViewModel(private val themes: ThemeRepository) : ViewModel() {

    val theme: StateFlow<ThemePreference> = themes.theme
        .map { it ?: ThemePreference.SYSTEM }
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), ThemePreference.SYSTEM)

    fun setTheme(theme: ThemePreference) {
        viewModelScope.launch { themes.setTheme(theme) }
    }
}
