package ai.vuilabs.luna.community.ui

import android.content.ComponentName
import android.content.ContextWrapper
import android.content.Intent
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import okhttp3.mockwebserver.Dispatcher
import okhttp3.mockwebserver.MockResponse
import okhttp3.mockwebserver.MockWebServer
import okhttp3.mockwebserver.RecordedRequest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The controller against a local server that decides when to answer. */
class LunaCommunityControllerTest {
    private val serviceStarts = AtomicInteger()
    private val serviceStops = AtomicInteger()
    private val context = object : ContextWrapper(null) {
        override fun startForegroundService(service: Intent?): ComponentName? {
            serviceStarts.incrementAndGet()
            return null
        }

        override fun stopService(service: Intent?): Boolean {
            serviceStops.incrementAndGet()
            return true
        }
    }
    private val ticketAsked = CountDownLatch(1)
    private val ticketMayGo = CountDownLatch(1)
    private val streams = CopyOnWriteArrayList<ServerStream>()
    private val server = MockWebServer()
    private val controller = LunaCommunityController(context)

    /** The server's end of a stream. It answers a close only when told to. */
    private class ServerStream : WebSocketListener() {
        val closing = CountDownLatch(1)
        lateinit var socket: WebSocket

        override fun onOpen(webSocket: WebSocket, response: Response) {
            socket = webSocket
        }

        override fun onMessage(webSocket: WebSocket, text: String) {
            if ("\"start\"" in text) webSocket.send("""{"type":"session_started"}""")
        }

        override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
            closing.countDown()
        }
    }

    private fun connect(holdTicket: Boolean = false) {
        server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse = when (request.path) {
                "/api/config" -> json(
                    """{"community":true,"eventSchemaVersion":1,"defaultProvider":"demo",
                    "providers":[{"id":"demo","ready":true}],
                    "consumerSourceLanguages":["zh","en"],"consumerTargetLanguages":["zh","en"]}"""
                )
                "/api/community/login" -> json("""{"accessToken":"t"}""")
                "/api/consumer/ws/session" -> {
                    ticketAsked.countDown()
                    if (holdTicket) ticketMayGo.await(10, TimeUnit.SECONDS)
                    json("""{"sessionId":"s","provider":"demo","ticket":"k","eventSchemaVersion":1}""")
                }
                "/ws/translate" -> ServerStream().let {
                    streams.add(it)
                    MockResponse().withWebSocketUpgrade(it)
                }
                else -> MockResponse().setResponseCode(404)
            }
        }
        controller.setAddress("http://127.0.0.1:${server.port}")
        controller.connect()
        waitFor(WorkspacePhase.READY)
    }

    private fun json(body: String) = MockResponse().setHeader("Content-Type", "application/json").setBody(body)

    private fun waitFor(phase: WorkspacePhase) {
        val deadline = System.currentTimeMillis() + 10_000
        while (controller.state.value.phase != phase && System.currentTimeMillis() < deadline) Thread.sleep(5)
        assertEquals(controller.state.value.error, phase, controller.state.value.phase)
    }

    @After
    fun tearDown() {
        ticketMayGo.countDown()
        controller.destroy()
        server.close()
    }

    @Test
    fun cancelWhileTheTicketIsRequestedStartsNothing() {
        connect(holdTicket = true)
        controller.start(sample = false)
        assertTrue(ticketAsked.await(10, TimeUnit.SECONDS))

        controller.cancel()
        ticketMayGo.countDown()
        Thread.sleep(500)

        assertEquals(0, serviceStarts.get())
        assertEquals(0, streams.size)
        assertEquals(WorkspacePhase.READY, controller.state.value.phase)
        assertNull(controller.state.value.error)
    }

    /** Android ends the app when a service is stopped before it is in the foreground. */
    @Test
    fun serviceThatIsStillStartingIsNotStopped() {
        connect()
        // There is no microphone here, so the session fails right after its start.
        controller.start(sample = false)
        val deadline = System.currentTimeMillis() + 10_000
        while (controller.state.value.error == null && System.currentTimeMillis() < deadline) Thread.sleep(5)

        assertEquals("AudioRecord initialization failed on this device", controller.state.value.error)
        assertEquals(1, serviceStarts.get())
        assertEquals(0, serviceStops.get())

        // The server does not shut down while a stream waits for the answer to its close.
        val stream = streams.single()
        assertTrue(stream.closing.await(10, TimeUnit.SECONDS))
        stream.socket.close(1000, null)
    }

    @Test
    fun socketOfACancelledSessionDoesNotEndTheNextOne() {
        connect()
        controller.start(sample = true)
        waitFor(WorkspacePhase.STREAMING)
        controller.cancel()
        val old = streams.single()
        assertTrue(old.closing.await(10, TimeUnit.SECONDS))

        controller.start(sample = true)
        waitFor(WorkspacePhase.STREAMING)
        old.socket.close(1000, null)
        Thread.sleep(300)

        assertTrue(controller.state.value.busy)
        assertEquals(2, streams.size)
    }
}
