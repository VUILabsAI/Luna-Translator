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
    private val context = object : ContextWrapper(null) {
        override fun startForegroundService(service: Intent?): ComponentName? {
            serviceStarts.incrementAndGet()
            return null
        }
    }
    private val configAsked = CountDownLatch(1)
    private val configMayGo = CountDownLatch(1)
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
        serve(holdTicket = holdTicket)
        controller.connect()
        waitFor(WorkspacePhase.READY)
    }

    private fun serve(holdConfig: Boolean = false, holdTicket: Boolean = false) {
        server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse = when (request.path) {
                "/api/config" -> {
                    configAsked.countDown()
                    if (holdConfig) configMayGo.await(10, TimeUnit.SECONDS)
                    json(
                        """{"community":true,"eventSchemaVersion":1,"defaultProvider":"demo",
                        "providers":[{"id":"demo","ready":true}],
                        "consumerSourceLanguages":["zh","en"],"consumerTargetLanguages":["zh","en"]}"""
                    )
                }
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
    }

    private fun json(body: String) = MockResponse().setHeader("Content-Type", "application/json").setBody(body)

    private fun waitFor(phase: WorkspacePhase) {
        val deadline = System.currentTimeMillis() + 10_000
        while (controller.state.value.phase != phase && System.currentTimeMillis() < deadline) Thread.sleep(5)
        assertEquals(controller.state.value.error, phase, controller.state.value.phase)
    }

    @After
    fun tearDown() {
        configMayGo.countDown()
        ticketMayGo.countDown()
        controller.destroy()
        server.close()
    }

    @Test
    fun cancelWhileConnectingStaysDisconnected() {
        serve(holdConfig = true)
        controller.connect()
        assertTrue(configAsked.await(10, TimeUnit.SECONDS))

        controller.cancelConnect()
        configMayGo.countDown()
        Thread.sleep(500)

        assertEquals(WorkspacePhase.DISCONNECTED, controller.state.value.phase)
        assertNull(controller.state.value.error)
        assertEquals(1, server.requestCount)

        controller.connect()
        waitFor(WorkspacePhase.READY)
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
