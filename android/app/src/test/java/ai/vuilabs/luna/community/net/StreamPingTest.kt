package ai.vuilabs.luna.community.net

import java.net.InetAddress
import java.net.ServerSocket
import java.net.SocketTimeoutException
import java.util.concurrent.CountDownLatch
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import okhttp3.mockwebserver.MockResponse
import okhttp3.mockwebserver.MockWebServer
import okio.ByteString.Companion.encodeUtf8
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class StreamPingTest {
    private class Client : WebSocketListener() {
        val opened = CountDownLatch(1)
        val failures = LinkedBlockingQueue<Throwable>()

        override fun onOpen(webSocket: WebSocket, response: Response) = opened.countDown()

        override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
            failures.add(t)
        }
    }

    /** Accepts the stream, then takes everything and never answers, like a lost connection. */
    private fun silentServer(): ServerSocket {
        val server = ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))
        thread(isDaemon = true) {
            server.accept().use { socket ->
                val input = socket.getInputStream().bufferedReader(Charsets.ISO_8859_1)
                var key = ""
                while (true) {
                    val line = input.readLine().orEmpty()
                    if (line.isEmpty()) break
                    if (line.startsWith("Sec-WebSocket-Key:", ignoreCase = true)) {
                        key = line.substringAfter(':').trim()
                    }
                }
                val accept = (key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").encodeUtf8().sha1().base64()
                socket.getOutputStream().write(
                    (
                        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n" +
                            "Connection: Upgrade\r\nSec-WebSocket-Accept: $accept\r\n\r\n"
                    ).toByteArray()
                )
                while (input.read() >= 0) Unit
            }
        }
        return server
    }

    @Test
    fun streamFailsWhenTheServerNoLongerAnswers() {
        silentServer().use { server ->
            val api = CommunityApiClient("http://127.0.0.1:${server.localPort}", pingIntervalMillis = 100)
            val client = Client()
            api.openStream(client)

            assertTrue(client.opened.await(10, TimeUnit.SECONDS))
            assertTrue(client.failures.poll(10, TimeUnit.SECONDS) is SocketTimeoutException)
            api.close()
        }
    }

    @Test
    fun quietStreamStaysOpen() {
        MockWebServer().use { server ->
            server.enqueue(MockResponse().withWebSocketUpgrade(object : WebSocketListener() {}))
            val api = CommunityApiClient("http://127.0.0.1:${server.port}", pingIntervalMillis = 100)
            val client = Client()
            val stream = api.openStream(client)

            assertTrue(client.opened.await(10, TimeUnit.SECONDS))
            assertNull(client.failures.poll(1, TimeUnit.SECONDS))
            stream.close(1000, null)
            api.close()
        }
    }
}
