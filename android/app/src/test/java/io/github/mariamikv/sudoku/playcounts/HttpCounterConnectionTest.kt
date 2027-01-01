package io.github.mariamikv.sudoku.playcounts

import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.OutputStream
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.net.URL
import kotlin.concurrent.thread
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

/** play-counts "Message Content": what really goes over the wire, read from a socket on this computer. */
class HttpCounterConnectionTest {

    private val server = ServerSocket(0, 5, InetAddress.getLoopbackAddress())
    private val requests = mutableListOf<String>()

    @After fun tearDown() = server.close()

    /** Reads each request and answers it with [answer] (`null` = never). */
    private fun serve(answer: String?) = thread(isDaemon = true) {
        try {
            while (true) handle(server.accept(), answer)
        } catch (_: IOException) {
            // closed in tearDown
        }
    }

    private fun handle(socket: Socket, answer: String?) {
        val input = socket.getInputStream()
        val text = StringBuilder()
        while (!text.contains("\r\n\r\n")) text.append(input.read().toChar())
        val length = Regex("(?i)content-length: (\\d+)").find(text)?.groupValues?.get(1)?.toInt() ?: 0
        repeat(length) { text.append(input.read().toChar()) }
        synchronized(requests) { requests += text.toString() }
        if (answer != null) socket.use { it.getOutputStream().write(answer.toByteArray()) }
    }

    private val connection = HttpCounterConnection("http://127.0.0.1:${server.localPort}", "0.3.0")

    @Test
    fun postsTheBodyAndNothingAboutThePhone() {
        serve("HTTP/1.1 204 No Content\r\nSet-Cookie: id=1\r\nConnection: close\r\n\r\n")
        assertEquals(204, runBlocking { connection.post("""{"a":1}""") })
        assertEquals(204, runBlocking { connection.post("""{"a":2}""") })

        assertTrue(requests[0], requests[0].startsWith("POST /v1/counts HTTP/1.1\r\n"))
        assertTrue(requests[0], requests[0].endsWith("\r\n\r\n{\"a\":1}"))
        val headers = requests[1].substringBefore("\r\n\r\n").lines().drop(1)
            .associate { it.substringBefore(":").lowercase() to it.substringAfter(": ") }
        assertEquals("Sudoku/0.3.0", headers["user-agent"])
        assertEquals("application/json", headers["content-type"])
        assertEquals("no open connection stays behind", "close", headers["connection"])
        assertEquals(
            "nothing else, and no cookie after one was offered",
            setOf(
                "user-agent", "content-type", "content-length", "connection", "host", "accept",
                "cache-control", "pragma", // no-cache
            ),
            headers.keys,
        )
    }

    @Test
    fun returnsRefusalsAsTheirStatus() {
        serve("HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        assertEquals(400, runBlocking { connection.post("{}") })
    }

    @Test
    fun doesNotFollowARedirect() {
        serve("HTTP/1.1 307 Temporary Redirect\r\nLocation: /elsewhere\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        assertEquals(307, runBlocking { connection.post("{}") })
        assertEquals(1, requests.size)
    }

    @Test
    fun noConnectionIsAnIOException() {
        server.close()
        assertThrows(IOException::class.java) { runBlocking { connection.post("{}") } }
    }

    /** Like Android's, where `disconnect` does nothing until the connection is made. */
    private class FakeHttp(private val onConnected: () -> Unit = {}) : HttpURLConnection(URL("http://counter.invalid")) {
        val written = ByteArrayOutputStream()
        override fun getOutputStream(): OutputStream { onConnected(); return written }
        override fun getResponseCode() = 204
        override fun connect() = Unit
        override fun disconnect() = Unit
        override fun usingProxy() = false
    }

    @Test
    fun turnedOffWhileConnectingSendsNothing() = runBlocking(Dispatchers.Default) {
        lateinit var post: Job
        val http = FakeHttp(onConnected = { post.cancel() })
        post = launch(start = CoroutineStart.LAZY) {
            HttpCounterConnection("http://counter.invalid", "0.3.0", open = { http }).post("{}")
        }
        post.join()
        assertEquals("", http.written.toString())
    }

    /** On Android, opening the first https connection sets up TLS. */
    @Test
    fun opensTheConnectionOffTheCallersThread() {
        var opener: Thread? = null
        val connection = HttpCounterConnection("http://counter.invalid", "0.3.0", open = {
            opener = Thread.currentThread()
            FakeHttp()
        })
        assertEquals(204, runBlocking { connection.post("{}") })
        assertNotSame(Thread.currentThread(), opener)
    }

    @Test
    fun cancellingEndsAWaitingRequestAtOnce() {
        serve(answer = null)
        runBlocking(Dispatchers.Default) {
            val post = launch { connection.post("{}") }
            withTimeout(5_000) { while (synchronized(requests) { requests.isEmpty() }) delay(10) }
            withTimeout(2_000) { post.cancelAndJoin() }
        }
    }
}
