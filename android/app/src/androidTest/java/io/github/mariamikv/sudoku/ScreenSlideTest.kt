package io.github.mariamikv.sudoku

import android.os.ParcelFileDescriptor
import android.provider.Settings
import androidx.activity.BackEventCompat
import androidx.activity.ComponentActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.width
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameControllerInterface
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.core.Platform
import io.github.mariamikv.sudoku.core.PlayCountsMessage
import io.github.mariamikv.sudoku.playcounts.PlayCounts
import io.github.mariamikv.sudoku.settings.ThemePreference
import io.github.mariamikv.sudoku.settings.ThemeRepository
import io.github.mariamikv.sudoku.ui.SudokuApp
import io.github.mariamikv.sudoku.ui.theme.SudokuTheme
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flowOf
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * app-shell "Moving Between Screens": the game screen slides over Home and
 * back, both stay solid, the back swipe drags it, and reduced motion switches
 * at once. The clock is stopped partway to look at the screens as they move.
 * Offsets are fractions of the screen width from each screen's resting place:
 * positive is to the right.
 */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class ScreenSlideTest {

    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    private var homeRest = 0f
    private var gameRest = 0f
    private var gameWidth = 0f

    @Test
    fun gameSlidesInFromTheRightOverHome() {
        launchOnHome()
        tapAndStopAfter("home_resume", 150)
        assertBetween(0.05f, 0.95f, gameOffset())
        assertBetween(-0.25f, -0.01f, homeOffset())
    }

    @Test
    fun gameIsInPlaceAfter300ms() {
        launchOnHome()
        // Three frames of slack to start and to remove Home.
        tapAndStopAfter("home_resume", 300 + 3 * FRAME)
        assertEquals(0f, gameOffset(), TOLERANCE)
        assertTrue("Home is gone", !exists("home_resume"))
    }

    @Test
    fun backSlidesTheGameOutToTheRight() {
        launchOnHome()
        openGame()
        tapAndStopAfter("back", 150)
        assertBetween(0.05f, 0.95f, gameOffset())
        assertBetween(-0.25f, -0.01f, homeOffset())
    }

    /** "Dark app on a light phone": the window behind (magenta here) never shows. */
    @Test
    fun nothingShowsThroughWhileMoving() {
        launchOnHome()
        assertEquals("opening the game", 0, mostMagentaAfterTapping("home_resume"))
        settle()
        assertEquals("going back", 0, mostMagentaAfterTapping("back"))
    }

    @Test
    fun rightToLeftSlidesInFromTheLeft() {
        launchOnHome(LayoutDirection.Rtl)
        tapAndStopAfter("home_resume", 150)
        assertBetween(-0.95f, -0.05f, gameOffset())
        assertBetween(0.01f, 0.25f, homeOffset())
    }

    @Test
    fun backSwipeFromTheLeftEdgeDragsTheGameRight() {
        launchOnHome()
        openGame()
        swipeBackTo(0.5f, BackEventCompat.EDGE_LEFT)
        assertEquals(0.5f, gameOffset(), TOLERANCE)
        assertEquals("not shrunk", gameWidth, boardWidth(), 1f)
        assertBetween(-0.25f, -0.01f, homeOffset())
    }

    @Test
    fun backSwipeFromTheRightEdgeDragsTheGameLeft() {
        launchOnHome()
        openGame()
        swipeBackTo(0.5f, BackEventCompat.EDGE_RIGHT)
        assertEquals(-0.5f, gameOffset(), TOLERANCE)
        assertBetween(0.01f, 0.25f, homeOffset())
    }

    @Test
    fun backSwipeLetGoEarlyPutsTheGameBack() {
        launchOnHome()
        openGame()
        swipeBackTo(0.3f, BackEventCompat.EDGE_LEFT)
        assertEquals(0.3f, gameOffset(), TOLERANCE)
        compose.runOnUiThread { compose.activity.onBackPressedDispatcher.dispatchOnBackCancelled() }
        settle()
        assertEquals(0f, gameOffset(), TOLERANCE)
        assertTrue("Home is gone", !exists("home_resume"))
    }

    @Test
    fun backSwipeFinishedSlidesOnFromTheFinger() {
        launchOnHome()
        openGame()
        swipeBackTo(0.5f, BackEventCompat.EDGE_LEFT)
        compose.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.mainClock.advanceTimeBy(2 * FRAME)
        assertBetween(0.48f, 0.95f, gameOffset())
        settle()
        assertTrue("the game is gone", !exists("board"))
        assertEquals(homeRest, left("home_resume"), 1f)
    }

    @Test
    fun reducedMotionSwitchesAtOnce() = withAnimationsOff {
        launchOnHome()
        tapAndStopAfter("home_resume", 3 * FRAME)
        val almostAtOnce = screenPixels()
        settle()
        assertArrayEquals("already looks as it will stay", screenPixels(), almostAtOnce)
        assertEquals(0f, gameOffset(), TOLERANCE)
    }

    @Test
    fun reducedMotionKeepsTheGameStillDuringTheBackSwipe() = withAnimationsOff {
        launchOnHome()
        openGame()
        swipeBackTo(0.5f, BackEventCompat.EDGE_LEFT)
        assertEquals(0f, gameOffset(), TOLERANCE)
        assertEquals("not shrunk", gameWidth, boardWidth(), 1f)
    }

    // --- steps ---

    /** Home with a game to resume, after one visit to the game screen to learn where things rest. */
    private fun launchOnHome(direction: LayoutDirection = LayoutDirection.Ltr) {
        val game = GameViewModel(engineFactory = { GameInProgress })
        val settings = SettingsViewModel(SystemTheme)
        val playCounts = PlayCounts({ GameInProgress }, null, "0.0.0", debug = true, CoroutineScope(Dispatchers.Main))
        compose.setContent {
            SudokuTheme(darkTheme = true) {
                CompositionLocalProvider(LocalLayoutDirection provides direction) {
                    Box(Modifier.fillMaxSize().background(Color.Magenta).testTag("window")) {
                        SudokuApp(game, settings, playCounts)
                    }
                }
            }
        }
        compose.waitUntilAtLeastOneExists(hasTestTag("home_resume"), TIMEOUT)
        homeRest = left("home_resume")
        openGame()
        gameRest = left("board")
        gameWidth = boardWidth()
        compose.onNodeWithTag("back").performClick()
        compose.waitUntilDoesNotExist(hasTestTag("board"), TIMEOUT)
    }

    private fun openGame() {
        compose.onNodeWithTag("home_resume").performClick()
        compose.waitUntilDoesNotExist(hasTestTag("home_resume"), TIMEOUT)
    }

    private fun tapAndStopAfter(tag: String, millis: Long) {
        compose.mainClock.autoAdvance = false
        compose.onNodeWithTag(tag).performClick()
        compose.mainClock.advanceTimeBy(millis)
    }

    private fun settle() {
        compose.mainClock.autoAdvance = true
        compose.waitForIdle()
    }

    /** The system's back gesture, held at [progress] (0 to 1). */
    private fun swipeBackTo(progress: Float, edge: Int) {
        compose.mainClock.autoAdvance = false
        val back = compose.activity.onBackPressedDispatcher
        compose.runOnUiThread { back.dispatchOnBackStarted(BackEventCompat(0f, 500f, 0f, edge)) }
        compose.mainClock.advanceTimeBy(3 * FRAME)
        compose.runOnUiThread { back.dispatchOnBackProgressed(BackEventCompat(0f, 500f, progress, edge)) }
        compose.mainClock.advanceTimeBy(3 * FRAME)
    }

    private fun withAnimationsOff(test: () -> Unit) {
        val key = Settings.Global.ANIMATOR_DURATION_SCALE
        val before = shell("settings get global $key").trim()
        shell("settings put global $key 0")
        try {
            test()
        } finally {
            shell(if (before == "null") "settings delete global $key" else "settings put global $key $before")
        }
    }

    private fun shell(command: String): String {
        val out = InstrumentationRegistry.getInstrumentation().uiAutomation.executeShellCommand(command)
        return ParcelFileDescriptor.AutoCloseInputStream(out).bufferedReader().use { it.readText() }
    }

    // --- what is on screen ---

    private fun exists(tag: String) = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    private fun left(tag: String) = compose.onNodeWithTag(tag).getUnclippedBoundsInRoot().left.value

    private fun boardWidth() = compose.onNodeWithTag("board").getUnclippedBoundsInRoot().width.value

    private fun screenWidth() = compose.onNodeWithTag("window").getUnclippedBoundsInRoot().width.value

    private fun gameOffset() = (left("board") - gameRest) / screenWidth()

    private fun homeOffset() = (left("home_resume") - homeRest) / screenWidth()

    private fun screenshot() = compose.onNodeWithTag("window").captureToImage().toPixelMap()

    private fun screenPixels(): IntArray = screenshot().buffer

    /** Looks every 50 ms while the screens move. */
    private fun mostMagentaAfterTapping(tag: String): Int {
        tapAndStopAfter(tag, 50)
        return (1..6).maxOf {
            magentaPixels().also { compose.mainClock.advanceTimeBy(50) }
        }
    }

    /** Pixels with the window's magenta in them. The dark palette has no colour near it. */
    private fun magentaPixels(): Int {
        val pixels = screenshot()
        var count = 0
        for (y in 0 until pixels.height step 4) {
            for (x in 0 until pixels.width step 4) {
                val c = pixels[x, y]
                if (c.red > c.green + 0.04f && c.blue > c.green + 0.04f) count++
            }
        }
        return count
    }

    private fun assertBetween(low: Float, high: Float, actual: Float) =
        assertTrue("expected $low to $high, was $actual", actual in low..high)

    private companion object {
        const val TIMEOUT = 10_000L
        const val FRAME = 16L
        const val TOLERANCE = 0.02f
    }
}

/** A Medium game in progress that no input changes; these tests only move between screens. */
private object GameInProgress : GameControllerInterface {
    private val game = GameSnapshot(
        cells = ByteArray(81),
        givens = List(81) { false },
        wrong = List(81) { false },
        selected = null,
        mistakes = 0u,
        maxMistakes = 3u,
        status = GameStatus.PLAYING,
        actions = listOf(GameAction.RESTART, GameAction.NEW_GAME),
        lastError = null,
        errorSeq = 0u,
        remaining = ByteArray(9) { 9 },
        difficulty = Difficulty.MEDIUM,
        lastDifficulty = Difficulty.MEDIUM,
    )

    override fun enter(digit: UByte) = game
    override fun erase() = game
    override fun lastSaveError(): String? = null
    override fun newGame(difficulty: Difficulty) = game
    override fun restart() = game
    override fun select(index: UByte) = game
    override fun snapshot() = game
    override fun sharingPlayCounts() = false
    override fun setSharingPlayCounts(on: Boolean) = false
    override fun nextPlayCounts(appVersion: String, platform: Platform, debug: Boolean): PlayCountsMessage? = null
    override fun playCountsDelivered(lastId: ULong) = Unit
}

private object SystemTheme : ThemeRepository {
    override val theme: Flow<ThemePreference?> = flowOf(null)
    override suspend fun setTheme(theme: ThemePreference) = Unit
}
