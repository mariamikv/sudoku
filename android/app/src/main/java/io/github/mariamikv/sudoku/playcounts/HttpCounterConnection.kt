package io.github.mariamikv.sudoku.playcounts

import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Posts to the counter at [address]. The request says nothing about the phone: the
 * `User-Agent` is set because Android's own names the phone model.
 */
class HttpCounterConnection(
    private val address: String,
    private val appVersion: String,
    private val io: CoroutineDispatcher = Dispatchers.IO,
    private val open: (URL) -> HttpURLConnection = { it.openConnection() as HttpURLConnection },
) : CounterConnection {

    override suspend fun post(body: String): Int = withContext(io) {
        val bytes = body.toByteArray()
        val http = open(URL("$address/v1/counts")).apply { prepare(bytes.size) }
        // A blocked read doesn't notice that it was cancelled. Closing the connection ends it.
        val closer = launch(start = CoroutineStart.UNDISPATCHED) {
            try { awaitCancellation() } finally { http.disconnect() }
        }
        try {
            http.outputStream.use {
                // Until the connection is made, closing it does nothing. So if this was
                // cancelled meanwhile, stop here, before anything about a game is sent.
                ensureActive()
                it.write(bytes)
            }
            http.responseCode
        } catch (e: IOException) {
            ensureActive() // the closed connection's error, if this was cancelled
            throw e
        } finally {
            http.disconnect()
            closer.cancel()
        }
    }

    private fun HttpURLConnection.prepare(length: Int) {
        requestMethod = "POST"
        connectTimeout = TIMEOUT_MILLIS
        readTimeout = TIMEOUT_MILLIS
        useCaches = false
        instanceFollowRedirects = false
        doOutput = true
        setRequestProperty("User-Agent", "Sudoku/$appVersion")
        setRequestProperty("Content-Type", "application/json")
        setRequestProperty("Connection", "close") // nothing stays open afterwards
        setFixedLengthStreamingMode(length)
    }

    private companion object {
        const val TIMEOUT_MILLIS = 10_000
    }
}
