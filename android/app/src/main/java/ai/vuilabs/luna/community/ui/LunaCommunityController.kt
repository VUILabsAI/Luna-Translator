package ai.vuilabs.luna.community.ui

import ai.vuilabs.luna.community.audio.AndroidAudioBridge
import ai.vuilabs.luna.community.audio.InterpretingForegroundService
import ai.vuilabs.luna.community.net.CaptionEffect
import ai.vuilabs.luna.community.net.CaptionState
import ai.vuilabs.luna.community.net.CommunityApiClient
import ai.vuilabs.luna.community.net.StreamTicket
import ai.vuilabs.luna.community.net.WorkspaceConfig
import android.content.Context
import java.net.SocketTimeoutException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import okio.ByteString.Companion.toByteString

enum class WorkspacePhase {
    DISCONNECTED, CONNECTING, READY, STARTING, STREAMING, FINISHING
}

data class LunaUiState(
    val address: String = "http://10.0.2.2:8088",
    val password: String = "",
    val phase: WorkspacePhase = WorkspacePhase.DISCONNECTED,
    val config: WorkspaceConfig? = null,
    val provider: String = "",
    val source: String = "zh",
    val target: String = "en",
    val muted: Boolean = false,
    /** The headphones were disconnected; captions go on. */
    val speechPaused: Boolean = false,
    val runningSample: Boolean = false,
    val finished: Boolean = false,
    val captions: CaptionState = CaptionState(),
    val error: String? = null,
) {
    val busy: Boolean
        get() = phase == WorkspacePhase.STARTING || phase == WorkspacePhase.STREAMING || phase == WorkspacePhase.FINISHING

    val canStart: Boolean
        get() = phase == WorkspacePhase.READY && provider.isNotEmpty() && source != target
}

class LunaCommunityController(private val appContext: Context) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val _state = MutableStateFlow(LunaUiState())
    val state: StateFlow<LunaUiState> = _state.asStateFlow()

    private var api: CommunityApiClient? = null
    private var accessToken: String? = null

    /**
     * Held while a session starts, handles a callback or ends. Sockets and the microphone call
     * back on their own threads, also after their session is over.
     */
    private val sessionLock = Any()
    @Volatile private var activeSocket: WebSocket? = null
    private var audioBridge: AndroidAudioBridge? = null
    private var drainingBridge: AndroidAudioBridge? = null
    private var sessionJob: Job? = null
    private var connectJob: Job? = null

    fun setAddress(value: String) = _state.update { it.copy(address = value) }
    fun setPassword(value: String) = _state.update { it.copy(password = value) }
    fun setProvider(value: String) = _state.update { current ->
        val config = current.config ?: return@update current.copy(provider = value)
        val (src, tgt) = config.clampLanguagePair(value, current.source, current.target)
        current.copy(provider = value, source = src, target = tgt)
    }

    fun setSource(value: String) = _state.update { current ->
        val nextTarget = if (current.target == value) {
            current.config?.targetLanguagesFor(current.provider)?.firstOrNull { it != value }.orEmpty()
        } else {
            current.target
        }
        current.copy(source = value, target = nextTarget)
    }

    fun setTarget(value: String) = _state.update { it.copy(target = value) }

    fun toggleMute() {
        val next = !_state.value.muted
        _state.update { it.copy(muted = next) }
        audioBridge?.setMuted(next)
        drainingBridge?.setMuted(next)
    }

    /** Ends the pause that began when the headphones were disconnected. */
    fun useSpeaker() {
        audioBridge?.resumeSpeech()
    }

    fun connect() {
        val current = _state.value
        if (current.phase != WorkspacePhase.DISCONNECTED) return
        _state.update { it.copy(phase = WorkspacePhase.CONNECTING, error = null) }
        connectJob = scope.launch {
            var client: CommunityApiClient? = null
            try {
                val connecting = CommunityApiClient(current.address).also { client = it }
                val (config, token) = connecting.connect(current.password)
                val preferredProvider = config.preferredProviderId()
                val (src, tgt) = config.initialLanguagePair(preferredProvider)
                synchronized(sessionLock) {
                    ensureActive() // cancelled as the last answer came in
                    api = connecting
                    accessToken = token
                    _state.update {
                        it.copy(
                            phase = WorkspacePhase.READY,
                            config = config,
                            provider = preferredProvider,
                            source = src,
                            target = tgt,
                            password = "",
                            error = null,
                        )
                    }
                }
            } catch (e: Throwable) {
                client?.close()
                synchronized(sessionLock) {
                    ensureActive()
                    _state.update {
                        it.copy(
                            phase = WorkspacePhase.DISCONNECTED,
                            error = e.message ?: "Failed to connect workspace",
                        )
                    }
                }
            }
        }
    }

    fun cancelConnect() {
        synchronized(sessionLock) {
            if (_state.value.phase != WorkspacePhase.CONNECTING) return
            connectJob?.cancel()
            _state.update { it.copy(phase = WorkspacePhase.DISCONNECTED) }
        }
    }

    fun disconnect() {
        if (_state.value.busy) return
        closeDrainingBridge()
        api?.close()
        api = null
        accessToken = null
        _state.update {
            it.copy(
                phase = WorkspacePhase.DISCONNECTED,
                config = null,
                captions = CaptionState(),
                finished = false,
                error = null,
            )
        }
    }

    fun start(sample: Boolean) {
        val current = _state.value
        val client = api ?: return
        val token = accessToken ?: return
        if (!current.canStart) return
        if (sample && current.provider != "demo") return
        closeDrainingBridge()

        _state.update {
            it.copy(
                phase = WorkspacePhase.STARTING,
                runningSample = sample,
                finished = false,
                captions = CaptionState(),
                error = null,
            )
        }

        sessionJob = scope.launch {
            try {
                val ticket = client.prepareStream(current.provider, token)
                synchronized(sessionLock) {
                    ensureActive() // cancelled while the ticket was requested
                    openSession(client, ticket, current, sample)
                }
            } catch (e: Throwable) {
                synchronized(sessionLock) {
                    ensureActive()
                    failSession(e.message ?: "Could not start interpreting session")
                }
            }
        }
    }

    private fun openSession(
        client: CommunityApiClient,
        ticket: StreamTicket,
        current: LunaUiState,
        sample: Boolean,
    ) {
        val bridge = AndroidAudioBridge(appContext, ::onSpeechPaused).also {
            it.setMuted(_state.value.muted)
            it.startPlayback()
        }
        audioBridge = bridge
        if (!sample) {
            runCatching { InterpretingForegroundService.start(appContext) }
        }

        val listener = object : WebSocketListener() {
            private var started = false

            override fun onOpen(webSocket: WebSocket, response: Response) {
                webSocket.send(
                    CommunityApiClient.encodeStartFrame(
                        ticket = ticket,
                        sourceLanguage = current.source,
                        targetLanguage = current.target,
                    )
                )
            }

            override fun onMessage(webSocket: WebSocket, text: String) {
                ifActive(webSocket) { handleMessage(webSocket, text) }
            }

            private fun handleMessage(webSocket: WebSocket, text: String) {
                try {
                    val event = CommunityApiClient.parseStreamEvent(text)
                    if (!started) {
                        if (event.type == "error") {
                            failSession(event.error ?: "Session start failed")
                            return
                        }
                        if (event.type == "session_started") {
                            started = true
                            _state.update { it.copy(phase = WorkspacePhase.STREAMING) }
                            if (sample) {
                                sendSimulationChunks(webSocket)
                            } else {
                                bridge.startCapture(
                                    onFrame = { frame ->
                                        webSocket.send(frame.toByteString(0, frame.size))
                                    },
                                    onError = { err ->
                                        ifActive(webSocket) {
                                            failSession(err.message ?: "Microphone capture error")
                                        }
                                    },
                                )
                            }
                            return
                        }
                    }
                    val (nextCaptions, effect) = _state.value.captions.apply(event)
                    _state.update { it.copy(captions = nextCaptions) }
                    when (effect) {
                        CaptionEffect.None -> Unit
                        is CaptionEffect.PlayAudio ->
                            bridge.enqueuePlayback(effect.pcm16, effect.sampleRate)
                        CaptionEffect.Finished ->
                            finishSessionCleanly()
                        is CaptionEffect.Failed ->
                            failSession(effect.message)
                    }
                } catch (e: Throwable) {
                    failSession(e.message ?: "Stream error")
                }
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                ifActive(webSocket) {
                    // OkHttp describes a ping without an answer in its own terms.
                    val unanswered = started && t is SocketTimeoutException
                    failSession(t.message.takeUnless { unanswered } ?: "Connection to the workspace was lost")
                }
            }

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                ifActive(webSocket) {
                    finishSessionCleanly()
                }
            }
        }

        activeSocket = client.openStream(listener)
    }

    private fun onSpeechPaused(bridge: AndroidAudioBridge, paused: Boolean) {
        synchronized(sessionLock) {
            if (bridge !== audioBridge) return
            _state.update { it.copy(speechPaused = paused && it.phase != WorkspacePhase.FINISHING) }
        }
    }

    /** Runs [block] unless the session that [webSocket] belongs to is over. */
    private inline fun ifActive(webSocket: WebSocket, block: () -> Unit) {
        synchronized(sessionLock) {
            if (webSocket === activeSocket) block()
        }
    }

    fun stop() {
        val socket = synchronized(sessionLock) {
            if (_state.value.phase != WorkspacePhase.STREAMING) return
            _state.update { it.copy(phase = WorkspacePhase.FINISHING, speechPaused = false) }
            audioBridge?.keepSpeechPaused()
            activeSocket ?: return
        }
        scope.launch {
            ifActive(socket) {
                audioBridge?.stopCapture()
                runCatching { InterpretingForegroundService.stop(appContext) }
                socket.send(CommunityApiClient.encodeStopFrame())
            }
        }
    }

    fun cancel() {
        synchronized(sessionLock) {
            cleanupActiveSession()
            _state.update {
                it.copy(
                    phase = if (api != null) WorkspacePhase.READY else WorkspacePhase.DISCONNECTED,
                    speechPaused = false,
                    runningSample = false,
                )
            }
        }
    }

    fun destroy() {
        synchronized(sessionLock) { cleanupActiveSession() }
        closeDrainingBridge()
        api?.close()
        scope.cancel()
    }

    private fun sendSimulationChunks(webSocket: WebSocket) {
        scope.launch {
            val silence = ByteArray(AndroidAudioBridge.UPLINK_CHUNK_BYTES)
            repeat(12) {
                if (webSocket !== activeSocket) return@launch
                webSocket.send(silence.toByteString(0, silence.size))
                delay(100)
            }
            ifActive(webSocket) {
                _state.update {
                    if (it.phase == WorkspacePhase.STREAMING) it.copy(phase = WorkspacePhase.FINISHING) else it
                }
                webSocket.send(CommunityApiClient.encodeStopFrame())
            }
        }
    }

    private fun finishSessionCleanly() {
        // The server says "finished" once it has sent all audio, not once it was heard.
        audioBridge?.let {
            closeDrainingBridge()
            it.finishPlayback()
            drainingBridge = it
            audioBridge = null
        }
        cleanupActiveSession()
        _state.update {
            it.copy(
                phase = WorkspacePhase.READY,
                speechPaused = false,
                runningSample = false,
                finished = true,
            )
        }
    }

    private fun failSession(message: String) {
        cleanupActiveSession()
        _state.update {
            it.copy(
                phase = if (api != null) WorkspacePhase.READY else WorkspacePhase.DISCONNECTED,
                speechPaused = false,
                runningSample = false,
                error = message,
            )
        }
    }

    private fun closeDrainingBridge() {
        drainingBridge?.close()
        drainingBridge = null
    }

    private fun cleanupActiveSession() {
        runCatching { InterpretingForegroundService.stop(appContext) }
        audioBridge?.close()
        audioBridge = null
        activeSocket?.close(1000, "done")
        activeSocket = null
        sessionJob?.cancel()
        sessionJob = null
    }
}
