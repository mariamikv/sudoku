package io.github.mariamikv.sudoku

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.bottomLeft
import androidx.compose.ui.unit.dp
import androidx.compose.ui.geometry.Offset
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameController
import io.github.mariamikv.sudoku.playcounts.CounterConnection
import io.github.mariamikv.sudoku.playcounts.PlayCounts
import io.github.mariamikv.sudoku.settings.ThemePreference
import io.github.mariamikv.sudoku.ui.SettingsSheet
import io.github.mariamikv.sudoku.ui.theme.SudokuTheme
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** app-shell "Settings Sheet" (play counts switch), and play-counts with the real core and a fake counter. */
@RunWith(AndroidJUnit4::class)
class PlayCountsSwitchTest {

    @get:Rule val compose = createComposeRule()

    private fun showSettings(sharing: () -> Boolean?, onShare: (Boolean) -> Unit = {}) = compose.setContent {
        SudokuTheme(darkTheme = false) {
            SettingsSheet(
                theme = ThemePreference.SYSTEM, onTheme = {},
                sharingPlayCounts = sharing(), onSharePlayCounts = onShare,
                onRate = {}, onShare = {}, onFeedback = {}, onPrivacy = {}, onClose = {},
            )
        }
    }

    @Test
    fun theWholeCardIsOneSwitch() {
        var sharing by mutableStateOf<Boolean?>(false)
        showSettings({ sharing }, onShare = { sharing = it })
        val card = compose.onNodeWithTag("play_counts")
        card.performScrollTo().assertIsOff().assertHeightIsAtLeast(56.dp)
        // One control for a screen reader: label, explanation, role and state together.
        card.assertTextContains("Share anonymous play counts")
        card.assertTextContains("No name, no device ID, no moves.", substring = true)
        card.assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Switch))

        card.performTouchInput { down(bottomLeft + Offset(30f, -20f)); up() }
        card.assertIsOn()
        card.performClick()
        card.assertIsOff()
    }

    @Test
    fun noPrivacySectionWithoutACounterAddress() {
        showSettings({ null })
        compose.onNodeWithTag("settings_sheet").assertExists()
        compose.onNodeWithTag("play_counts").assertDoesNotExist()
        compose.onNodeWithText("Privacy").assertDoesNotExist()
    }

    @Test
    fun fromTheSwitchToTheCounterWithTheRealCore() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dir = File(context.cacheDir, "play-counts-test").apply { deleteRecursively(); mkdirs() }
        val core = GameController(dir.path)
        val posts = CopyOnWriteArrayList<String>()
        val scope = CoroutineScope(Dispatchers.Main)
        fun launchApp(core: GameController) =
            PlayCounts({ core }, CounterConnection { posts += it; 204 }, "0.3.0", debug = true, scope = scope)
                .also { compose.runOnUiThread { it.onAppInFront() } }
        try {
            val first = launchApp(core)
            compose.waitUntil(TIMEOUT) { first.sharing.value == false }
            core.newGame(Difficulty.HARD)
            compose.runOnUiThread { first.onGameStartedOrEnded() }

            compose.runOnUiThread { first.setSharing(true) }
            compose.waitUntil(TIMEOUT) { first.sharing.value == true }
            core.newGame(Difficulty.EASY)
            compose.runOnUiThread { first.onGameStartedOrEnded() }
            compose.waitUntil(TIMEOUT) { posts.isNotEmpty() }
            assertEquals(
                listOf(
                    """{"app":"0.3.0","platform":"android","debug":true,""" +
                        """"counts":[{"level":"easy","event":"started","mistakes":0,"retry":false}]}""",
                ),
                posts,
            )

            val relaunched = launchApp(GameController(dir.path))
            compose.waitUntil(TIMEOUT) { relaunched.sharing.value == true }
            assertTrue(File(dir, "play_counts.json").exists())
            compose.runOnUiThread { relaunched.setSharing(false) }
            compose.waitUntil(TIMEOUT) { !File(dir, "play_counts.json").exists() }
            assertFalse(relaunched.sharing.value!!)
        } finally {
            scope.cancel()
            dir.deleteRecursively()
        }
    }

    private companion object {
        const val TIMEOUT = 10_000L
    }
}
