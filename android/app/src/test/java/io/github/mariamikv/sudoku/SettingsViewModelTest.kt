package io.github.mariamikv.sudoku

import io.github.mariamikv.sudoku.settings.ThemePreference
import io.github.mariamikv.sudoku.settings.ThemeRepository
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.coroutines.launch
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

/** app-shell "Theme Preference": default System; a choice is stored and applied at once. */
@OptIn(ExperimentalCoroutinesApi::class)
class SettingsViewModelTest {

    private val dispatcher = StandardTestDispatcher()

    @Before fun setUp() = Dispatchers.setMain(dispatcher)
    @After fun tearDown() = Dispatchers.resetMain()

    private class FakeThemes(initial: ThemePreference? = null) : ThemeRepository {
        val stored = MutableStateFlow(initial)
        override val theme: Flow<ThemePreference?> = stored
        override suspend fun setTheme(theme: ThemePreference) { stored.value = theme }
    }

    @Test
    fun defaultsToSystem() = runTest(dispatcher) {
        val vm = SettingsViewModel(FakeThemes())
        advanceUntilIdle()
        assertEquals(ThemePreference.SYSTEM, vm.theme.value)
    }

    @Test
    fun readsTheStoredChoice() = runTest(dispatcher) {
        val vm = SettingsViewModel(FakeThemes(ThemePreference.LIGHT))
        val job = backgroundScope.launchCollect(vm)
        advanceUntilIdle()
        assertEquals(ThemePreference.LIGHT, vm.theme.value)
        job.cancel()
    }

    @Test
    fun choosingStoresAndApplies() = runTest(dispatcher) {
        val store = FakeThemes()
        val vm = SettingsViewModel(store)
        val job = backgroundScope.launchCollect(vm)
        vm.setTheme(ThemePreference.DARK)
        advanceUntilIdle()
        assertEquals(ThemePreference.DARK, store.stored.value)
        assertEquals(ThemePreference.DARK, vm.theme.value)
        job.cancel()
    }

    @Test
    fun darkModeFollowsTheChoice() {
        assertEquals(true, ThemePreference.DARK.isDark(systemDark = false))
        assertEquals(false, ThemePreference.LIGHT.isDark(systemDark = true))
        assertEquals(true, ThemePreference.SYSTEM.isDark(systemDark = true))
        assertEquals(false, ThemePreference.SYSTEM.isDark(systemDark = false))
    }

    /** `theme` is a WhileSubscribed StateFlow, so keep a subscriber like the UI does. */
    private fun kotlinx.coroutines.CoroutineScope.launchCollect(vm: SettingsViewModel) =
        launch(dispatcher) { vm.theme.collect {} }
}
