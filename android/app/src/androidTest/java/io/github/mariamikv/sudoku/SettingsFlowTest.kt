package io.github.mariamikv.sudoku

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import android.app.Instrumentation
import android.content.Intent
import android.net.Uri
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * app-shell "Settings Sheet", "Theme Preference" and "Privacy Policy Link":
 * Home → gear → Dark (applies at once) → relaunch → still Dark; the Privacy
 * Policy row opens the hosted policy in the browser and the sheet stays open.
 * The browser launch is intercepted, so the test needs no network.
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
    fun darkThemeSurvivesRelaunchAndPrivacyOpensBrowser() {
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

            val instrumentation = InstrumentationRegistry.getInstrumentation()
            var opened: Intent? = null
            val browser = object : Instrumentation.ActivityMonitor() {
                override fun onStartActivity(intent: Intent): Instrumentation.ActivityResult? {
                    if (intent.action != Intent.ACTION_VIEW) return null
                    opened = intent
                    return Instrumentation.ActivityResult(0, null) // blocks the real browser
                }
            }
            instrumentation.addMonitor(browser)
            try {
                compose.onNodeWithTag("privacy").performClick()
                compose.waitUntil(TIMEOUT) { opened != null }
                assertEquals(Uri.parse(PRIVACY_URL), opened?.data)
                compose.onNodeWithTag("settings_sheet").assertExists()
            } finally {
                instrumentation.removeMonitor(browser)
            }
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
        const val PRIVACY_URL = "https://mariamikv.github.io/sudoku-privacy-policy/"
    }
}
