package io.github.mariamikv.sudoku

import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameController
import io.github.mariamikv.sudoku.playcounts.CounterConnection
import io.github.mariamikv.sudoku.playcounts.PlayCounts
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.cancel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith

/** play-counts "Builds Without a Counter Address" and "Sending", on the device. */
@RunWith(AndroidJUnit4::class)
class PlayCountsInTheAppTest {

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val context = instrumentation.targetContext

    /** As after an update from a build that had an address, or from a restored backup. */
    @Test
    fun launchingWithoutAnAddressTurnsOffSharingThatWasLeftOn() {
        assumeTrue("this build has a counter address", BuildConfig.PLAY_COUNTS_URL.isEmpty())
        val game = (context.applicationContext as SudokuApplication).game
        val file = File(context.filesDir, "play_counts.json")
        assertTrue(game.setSharingPlayCounts(true))
        assertTrue(file.exists())
        try {
            ActivityScenario.launch(MainActivity::class.java).use {
                val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(10)
                while (game.sharingPlayCounts() && System.nanoTime() < deadline) Thread.sleep(20)
            }
            assertFalse(game.sharingPlayCounts())
            assertFalse(file.exists())
        } finally {
            game.setSharingPlayCounts(false)
        }
    }

    @Test
    fun aCounterThatNeverAnswersDoesNotHoldUpTheGame() {
        val dir = File(context.cacheDir, "slow-counter-test").apply { deleteRecursively(); mkdirs() }
        val scope = CoroutineScope(Dispatchers.Main)
        val waiting = CountDownLatch(1)
        val played = CountDownLatch(1)
        try {
            val core = GameController(dir.path)
            core.setSharingPlayCounts(true)
            core.newGame(Difficulty.EASY)
            val connection = CounterConnection { waiting.countDown(); awaitCancellation() }
            val counts = PlayCounts({ core }, connection, "0.3.0", debug = true, scope = scope)
            instrumentation.runOnMainSync { counts.onAppInFront() }
            assertTrue("a message is on its way", waiting.await(10, TimeUnit.SECONDS))

            thread {
                core.select(0u)
                core.restart()
                core.newGame(Difficulty.EASY)
                played.countDown()
            }
            assertTrue("moves go on", played.await(5, TimeUnit.SECONDS))
            instrumentation.runOnMainSync { assertEquals(true, counts.sharing.value) }
        } finally {
            scope.cancel()
            dir.deleteRecursively()
        }
    }
}
