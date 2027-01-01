package io.github.mariamikv.sudoku.playcounts

import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameControllerInterface
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.Platform
import io.github.mariamikv.sudoku.core.PlayCountsMessage
import java.io.IOException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** play-counts "Sending", "Turning Sharing Off" and "Builds Without a Counter Address". */
@OptIn(ExperimentalCoroutinesApi::class)
class PlayCountsTest {

    /** The core's part: messages "1", "2", … wait until they are delivered. */
    private class FakeCore(var on: Boolean, vararg messages: Int) : GameControllerInterface {
        val waiting = messages.toMutableList()
        val askedFor = mutableListOf<Triple<String, Platform, Boolean>>()
        var canStore = true

        override fun sharingPlayCounts() = on
        override fun setSharingPlayCounts(on: Boolean): Boolean {
            this.on = on && canStore
            if (!on) waiting.clear()
            return this.on
        }
        override fun nextPlayCounts(appVersion: String, platform: Platform, debug: Boolean): PlayCountsMessage? {
            askedFor += Triple(appVersion, platform, debug)
            return waiting.firstOrNull()?.let { PlayCountsMessage("$it", it.toULong()) }
        }
        override fun playCountsDelivered(lastId: ULong) { waiting.removeAll { it <= lastId.toInt() } }

        override fun enter(digit: UByte): GameSnapshot = error("not used")
        override fun erase(): GameSnapshot = error("not used")
        override fun lastSaveError(): String? = null
        override fun newGame(difficulty: Difficulty): GameSnapshot = error("not used")
        override fun restart(): GameSnapshot = error("not used")
        override fun select(index: UByte): GameSnapshot = error("not used")
        override fun snapshot(): GameSnapshot = error("not used")
    }

    private class FakeConnection(var answer: suspend () -> Int = { 204 }) : CounterConnection {
        val posts = mutableListOf<String>()
        var open = 0
        var mostOpen = 0
        override suspend fun post(body: String): Int {
            posts += body
            mostOpen = maxOf(mostOpen, ++open)
            try { return answer() } finally { open-- }
        }
    }

    private fun TestScope.playCounts(core: FakeCore, connection: CounterConnection?) =
        StandardTestDispatcher(testScheduler).let { dispatcher ->
            PlayCounts({ core }, connection, "0.3.0", debug = true, scope = backgroundScope, io = dispatcher)
        }

    @Test
    fun theSwitchShowsTheCoresChoice() = runTest {
        for (on in listOf(true, false)) {
            val counts = playCounts(FakeCore(on), FakeConnection())
            assertNull("unknown until read", counts.sharing.value)
            counts.onAppInFront()
            runCurrent()
            assertEquals(on, counts.sharing.value)
        }
    }

    @Test
    fun nothingIsSentWhileOff() = runTest {
        val core = FakeCore(false, 1)
        val connection = FakeConnection()
        val counts = playCounts(core, connection)
        counts.onAppInFront()
        counts.onGameStartedOrEnded()
        runCurrent()
        counts.onGameStartedOrEnded()
        runCurrent()
        assertEquals(emptyList<String>(), connection.posts)
    }

    @Test
    fun waitingMessagesAreSentInOrderWhenTheAppComesToTheFront() = runTest {
        val core = FakeCore(true, 1, 2, 3)
        val connection = FakeConnection()
        playCounts(core, connection).onAppInFront()
        runCurrent()
        assertEquals(listOf("1", "2", "3"), connection.posts)
        assertTrue(core.waiting.isEmpty())
        assertEquals(Triple("0.3.0", Platform.ANDROID, true), core.askedFor.first())
    }

    @Test
    fun aStartedOrEndedGameIsSentToo() = runTest {
        val core = FakeCore(true)
        val connection = FakeConnection()
        val counts = playCounts(core, connection)
        counts.onAppInFront()
        runCurrent()
        core.waiting += 1
        counts.onGameStartedOrEnded()
        runCurrent()
        assertEquals(listOf("1"), connection.posts)
    }

    @Test
    fun anAnswerThatCannotGetBetterRemovesTheEvents() = runTest {
        for (status in listOf(200, 204, 400, 404, 413)) {
            val core = FakeCore(true, 1)
            playCounts(core, FakeConnection { status }).onAppInFront()
            runCurrent()
            assertEquals("$status", emptyList<Int>(), core.waiting)
        }
    }

    @Test
    fun anyOtherResultKeepsThemForTheNextTry() = runTest {
        val results = listOf<suspend () -> Int>(
            { 429 }, { 500 }, { 503 }, { 301 }, { -1 }, { throw IOException("offline") },
            { throw SecurityException("no internet permission") },
        )
        for ((i, result) in results.withIndex()) {
            val core = FakeCore(true, 1, 2)
            val connection = FakeConnection(result)
            val counts = playCounts(core, connection)
            counts.onAppInFront()
            runCurrent()
            assertEquals("result $i", listOf(1, 2), core.waiting)
            assertEquals("result $i: one try", listOf("1"), connection.posts)

            connection.answer = { 204 }
            counts.onAppInFront()
            runCurrent()
            assertEquals("result $i: next try", emptyList<Int>(), core.waiting)
        }
    }

    @Test
    fun aTryEndsAfterTenSeconds() = runTest {
        val core = FakeCore(true, 1)
        val connection = FakeConnection { awaitCancellation() }
        playCounts(core, connection).onAppInFront()
        runCurrent()
        testScheduler.advanceTimeBy(9_999)
        assertEquals(1, connection.open)
        testScheduler.advanceTimeBy(2)
        runCurrent()
        assertEquals(0, connection.open)
        assertEquals(listOf(1), core.waiting)
    }

    @Test
    fun oneMessageAtATimeAndEventsInBetweenAreNotForgotten() = runTest {
        val core = FakeCore(true, 1)
        val connection = FakeConnection { delay(3_000); 204 }
        val counts = playCounts(core, connection)
        counts.onAppInFront()
        runCurrent()
        core.waiting += 2
        counts.onGameStartedOrEnded()
        counts.onGameStartedOrEnded()
        testScheduler.advanceTimeBy(6_001)
        runCurrent()
        assertEquals(listOf("1", "2"), connection.posts)
        assertEquals(1, connection.mostOpen)
    }

    @Test
    fun aGameThatEndsDuringAFailingTryIsTriedAfterIt() = runTest {
        val core = FakeCore(true, 1)
        val connection = FakeConnection { delay(3_000); throw IOException("offline") }
        val counts = playCounts(core, connection)
        counts.onAppInFront()
        runCurrent()
        counts.onGameStartedOrEnded()
        testScheduler.advanceTimeBy(3_001)
        connection.answer = { 204 }
        testScheduler.advanceTimeBy(3_001)
        runCurrent()
        assertEquals(listOf("1", "1"), connection.posts)
    }

    @Test
    fun turningOffCancelsTheMessageOnItsWay() = runTest {
        val core = FakeCore(true, 1)
        var cancelled = false
        val connection = FakeConnection {
            try { awaitCancellation() } catch (e: CancellationException) { cancelled = true; throw e }
        }
        val counts = playCounts(core, connection)
        counts.onAppInFront()
        runCurrent()
        counts.setSharing(false)
        runCurrent()
        assertTrue(cancelled)
        assertFalse(core.on)
        assertEquals(false, counts.sharing.value)
        assertEquals(0L, currentTime)
    }

    @Test
    fun turningOnAfterACancelledMessageSendsAgain() = runTest {
        val core = FakeCore(true, 1)
        val connection = FakeConnection { awaitCancellation() }
        val counts = playCounts(core, connection)
        counts.onAppInFront()
        runCurrent()
        counts.setSharing(false)
        counts.setSharing(true)
        runCurrent()
        assertEquals(true, counts.sharing.value)
        connection.answer = { 204 }
        core.waiting += 2
        counts.onGameStartedOrEnded()
        runCurrent()
        assertEquals(listOf("1", "2"), connection.posts)
    }

    @Test
    fun theSwitchDoesNotJumpBackWhenTurnedOffWhileTheChoiceIsRead() = runTest {
        val core = FakeCore(true)
        val counts = playCounts(core, FakeConnection())
        val shown = mutableListOf<Boolean?>()
        backgroundScope.launch(UnconfinedTestDispatcher(testScheduler)) { counts.sharing.collect { shown += it } }
        counts.onAppInFront()
        counts.setSharing(false)
        runCurrent()
        assertEquals(listOf(null, false), shown)
        assertFalse(core.on)
    }

    @Test
    fun theSwitchStaysOffWhenTheChoiceCannotBeStored() = runTest {
        val core = FakeCore(false).apply { canStore = false }
        val counts = playCounts(core, FakeConnection())
        counts.onAppInFront()
        runCurrent()
        counts.setSharing(true)
        runCurrent()
        assertEquals(false, counts.sharing.value)
    }

    @Test
    fun withoutAnAddressSharingIsTurnedOffAndThereIsNoSwitch() = runTest {
        val core = FakeCore(true, 1)
        val counts = playCounts(core, connection = null)
        counts.onAppInFront()
        counts.onGameStartedOrEnded()
        runCurrent()
        assertFalse(core.on)
        assertNull(counts.sharing.value)
        assertTrue("never asks for a message", core.askedFor.isEmpty())
    }
}
