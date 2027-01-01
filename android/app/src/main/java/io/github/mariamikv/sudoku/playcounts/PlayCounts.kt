package io.github.mariamikv.sudoku.playcounts

import io.github.mariamikv.sudoku.core.GameControllerInterface
import io.github.mariamikv.sudoku.core.Platform
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull

/** The way to the counter. */
fun interface CounterConnection {
    /** Posts [body] and returns the HTTP status. Throws if there is no answer. */
    suspend fun post(body: String): Int
}

/**
 * Sends the optional play counts (play-counts spec). The core decides what is
 * counted and keeps the events until they are delivered; this class only
 * carries its messages to the counter. Nothing here holds up a move or shows an
 * error: what can't be sent waits for the next moment to try.
 *
 * Call it on the main thread, which [scope] must run on.
 *
 * @param connection `null` in a build without a counter address. Then there is no
 *   switch, and sharing is turned off if it was left on.
 */
class PlayCounts(
    private val engineFactory: () -> GameControllerInterface,
    private val connection: CounterConnection?,
    private val appVersion: String,
    private val debug: Boolean,
    private val scope: CoroutineScope,
    io: CoroutineDispatcher = Dispatchers.IO,
) {
    /** One at a time and in order, and never on the worker that plays the moves. */
    private val coreCalls = io.limitedParallelism(1)

    private val _sharing = MutableStateFlow<Boolean?>(null)

    /** The player's choice. `null` until it has been read, and in builds without a counter address. */
    val sharing: StateFlow<Boolean?> = _sharing.asStateFlow()

    private var sending: Job? = null
    private var again = false

    /** How often the player has used the switch, so that an older answer can't move it back. */
    private var choices = 0

    /** The app was launched or came back to the front. */
    fun onAppInFront() {
        val before = choices
        scope.launch {
            if (connection == null) {
                core { if (sharingPlayCounts()) setSharingPlayCounts(false) }
            } else {
                val on = core { sharingPlayCounts() }
                if (before == choices) _sharing.value = on
                send()
            }
        }
    }

    fun onGameStartedOrEnded() = send()

    /** The switch in Settings. Off also cancels a message on its way. */
    fun setSharing(on: Boolean) {
        if (connection == null) return
        if (!on) {
            _sharing.value = false
            sending?.cancel()
        }
        val mine = ++choices
        scope.launch {
            val now = core { setSharingPlayCounts(on) }
            if (mine == choices) _sharing.value = now
        }
    }

    private fun send() {
        if (connection == null || _sharing.value != true) return
        if (sending?.isActive == true) {
            again = true
            return
        }
        val cancelled = sending
        sending = scope.launch {
            cancelled?.join()
            do {
                again = false
                while (sendNext(connection)) { /* the next one */ }
            } while (again)
        }
    }

    /** Sends one message. True if it is dealt with and the next one can go. */
    private suspend fun sendNext(connection: CounterConnection): Boolean {
        val message = core { nextPlayCounts(appVersion, Platform.ANDROID, debug) } ?: return false
        val status = try {
            withTimeoutOrNull(TRY_MILLIS) { connection.post(message.body) }
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            null
        }
        if (status == null || !isFinal(status)) return false
        core { playCountsDelivered(message.lastId) }
        return true
    }

    /** Stored, or refused in a way that sending the same message again can't change. */
    private fun isFinal(status: Int) = status in 200..299 || (status in 400..499 && status != TOO_MANY_REQUESTS)

    private suspend fun <T> core(call: GameControllerInterface.() -> T): T =
        withContext(coreCalls) { engineFactory().call() }

    private companion object {
        const val TRY_MILLIS = 10_000L
        const val TOO_MANY_REQUESTS = 429
    }
}
