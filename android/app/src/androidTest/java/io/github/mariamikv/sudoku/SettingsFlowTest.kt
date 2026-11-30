package io.github.mariamikv.sudoku

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * app-shell "Settings Sheet", "Theme Preference" and "Privacy Policy Screen":
 * Home → gear → Dark (applies at once) → relaunch → still Dark; Privacy Policy
 * opens from the sheet and Back returns to Home.
 */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class SettingsFlowTest {

    @get:Rule val compose = createEmptyComposeRule()

    private fun openSettings() {
        compose.waitUntilAtLeastOneExists(hasTestTag("settings"), TIMEOUT)
        compose.onNodeWithTag("settings").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("settings_sheet"), TIMEOUT)
    }

    @Test
    fun darkThemeSurvivesRelaunchAndPrivacyOpens() {
        var scenario = ActivityScenario.launch(MainActivity::class.java)
        try {
            openSettings()
            compose.onNodeWithTag("theme_system").assertIsSelected()
            compose.onNodeWithTag("theme_dark").performClick()
            compose.waitUntil(TIMEOUT) {
                runCatching { compose.onNodeWithTag("theme_dark").assertIsSelected() }.isSuccess
            }
            compose.onNodeWithTag("theme_light").assertIsNotSelected()
            compose.onNodeWithTag("settings_close").performClick()
            compose.waitUntilDoesNotExist(hasTestTag("settings_sheet"), TIMEOUT)
            scenario.close()

            scenario = ActivityScenario.launch(MainActivity::class.java)
            openSettings()
            compose.onNodeWithTag("theme_dark").assertIsSelected()

            compose.onNodeWithTag("privacy").performClick()
            compose.waitUntilAtLeastOneExists(hasTestTag("privacy_screen"), TIMEOUT)
            compose.onNodeWithText("Sudoku collects no data", substring = true).assertExists()
            compose.onNodeWithTag("back").performClick()
            compose.waitUntilAtLeastOneExists(hasTestTag("home_new_game"), TIMEOUT)
        } finally {
            // Leave the default for other tests.
            runCatching {
                openSettings()
                compose.onNodeWithTag("theme_system").performClick()
                compose.waitUntil(TIMEOUT) {
                    runCatching { compose.onNodeWithTag("theme_system").assertIsSelected() }.isSuccess
                }
            }
            scenario.close()
        }
    }

    private companion object {
        const val TIMEOUT = 10_000L
    }
}
