package io.github.mariamikv.sudoku.settings

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

/** The theme choice in Settings (app-shell spec, "Theme Preference"). A UI preference, not a game rule. */
enum class ThemePreference {
    SYSTEM,
    LIGHT,
    DARK,
    ;

    fun isDark(systemDark: Boolean): Boolean = when (this) {
        SYSTEM -> systemDark
        LIGHT -> false
        DARK -> true
    }
}

/** Where the theme choice lives. `null` = never chosen (the app uses System). */
interface ThemeRepository {
    val theme: Flow<ThemePreference?>
    suspend fun setTheme(theme: ThemePreference)
}

private val Context.settings: DataStore<Preferences> by preferencesDataStore(name = "settings")
private val THEME = stringPreferencesKey("theme")

/** Stores the choice on the device with DataStore, apart from the game save. */
class DataStoreThemeRepository(context: Context) : ThemeRepository {
    private val store = context.applicationContext.settings

    override val theme: Flow<ThemePreference?> = store.data.map { prefs ->
        prefs[THEME]?.let { name -> ThemePreference.entries.firstOrNull { it.name == name } }
    }

    override suspend fun setTheme(theme: ThemePreference) {
        store.edit { it[THEME] = theme.name }
    }
}
