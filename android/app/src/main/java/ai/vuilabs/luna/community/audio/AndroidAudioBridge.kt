package ai.vuilabs.luna.community.audio

import android.annotation.SuppressLint
import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.AudioTrack
import android.media.MediaRecorder
import android.os.SystemClock
import java.util.concurrent.atomic.AtomicBoolean

/** Mono PCM16LE. [ticket] is from the [SpeechGate]. */
internal class PlaybackChunk(val pcm16: ByteArray, val sampleRate: Int, val ticket: Int = 0)

/**
 * Speech arrives faster than it is played, so the queue is bounded by how long it plays. A bound
 * on the number of chunks would cut a sentence after two seconds when a provider sends 20 ms each.
 */
internal fun newPlaybackQueue(): BoundedChunkQueue<PlaybackChunk> =
    BoundedChunkQueue.forQuickPlayback { it.pcm16.size / 2.0 / it.sampleRate }

/**
 * Native Android microphone capture (AudioRecord + LinearResampler + FrameAssembler)
 * and gapless translated speech playback (AudioTrack + BoundedChunkQueue + RecoveringPcmWriter).
 *
 * Speech pauses when the headphones are disconnected instead of moving to the speaker. It goes on
 * once headphones are connected or [resumeSpeech] is called. [onSpeechPaused] is told about both.
 */
class AndroidAudioBridge(context: Context, private val onSpeechPaused: (AndroidAudioBridge, Boolean) -> Unit) {
    private val capturing = AtomicBoolean(false)
    private val playing = AtomicBoolean(false)
    private val muted = AtomicBoolean(false)
    private val draining = AtomicBoolean(false)
    private var captureThread: Thread? = null
    private var playbackThread: Thread? = null
    @Volatile private var audioRecord: AudioRecord? = null
    @Volatile private var audioTrack: AudioTrack? = null
    private var currentTrackRate: Int = 0
    private val playbackQueue = newPlaybackQueue()
    private val writer = RecoveringPcmWriter()
    private val gate = SpeechGate()
    private val headphones = HeadphoneMonitor(context, onLost = ::pauseSpeech, onConnected = ::resumeSpeech)

    fun setMuted(isMuted: Boolean) {
        muted.set(isMuted)
        runCatching {
            audioTrack?.setVolume(if (isMuted) 0f else 1f)
        }
    }

    private fun pauseSpeech() {
        if (!gate.pause()) return
        playbackQueue.clear()
        runCatching {
            audioTrack?.pause()
            audioTrack?.flush()
        }
        onSpeechPaused(this, true)
    }

    fun resumeSpeech() {
        if (gate.resume()) onSpeechPaused(this, false)
    }

    /** The session is ending: speech that is paused, or pauses from now on, is not resumed. */
    fun keepSpeechPaused() = gate.forbidResume()

    fun startCapture(onFrame: (ByteArray) -> Unit, onError: (Throwable) -> Unit) {
        stopCapture()
        val first = openMicrophone()
        capturing.set(true)
        val assembler = FrameAssembler(frameSizeBytes = UPLINK_CHUNK_BYTES)

        val thread = Thread({
            try {
                RecoveringPcmReader().run(
                    first = first,
                    active = { capturing.get() },
                    wait = { Thread.sleep(300) },
                    open = { openMicrophone() },
                ) { samples ->
                    for (frame in assembler.add(Pcm16.shortsToLeBytes(samples, samples.size))) {
                        if (!capturing.get()) break
                        onFrame(frame)
                    }
                }
            } catch (t: Throwable) {
                if (capturing.get()) onError(t)
            }
        }, "luna-android-capture")
        captureThread = thread
        thread.start()
    }

    fun stopCapture() {
        capturing.set(false)
        runCatching { audioRecord?.stop() }
        // onError stops capture from the capture thread itself, which cannot join itself.
        captureThread?.takeIf { it != Thread.currentThread() }?.join(500)
        captureThread = null
        audioRecord = null
    }

    fun startPlayback() {
        if (playing.getAndSet(true)) return
        playbackQueue.clear()
        draining.set(false)
        headphones.start()
        val thread = Thread({
            try {
                playQueued(
                    queue = playbackQueue,
                    active = { playing.get() },
                    draining = { draining.get() },
                ) play@{ chunk ->
                    val audible = { playing.get() && gate.admits(chunk.ticket) }
                    if (!audible()) return@play
                    val track = ensureTrack(chunk.sampleRate) ?: return@play
                    val data = chunk.pcm16
                    var output = track // rebuild() replaces it
                    writer.write(
                        size = data.size,
                        active = audible,
                        now = { SystemClock.elapsedRealtime() },
                        wait = { Thread.sleep(10) },
                        write = { offset, remaining ->
                            output.write(data, offset, remaining, AudioTrack.WRITE_BLOCKING)
                        },
                        rebuild = {
                            releaseTrack()
                            ensureTrack(chunk.sampleRate)?.also { output = it } != null
                        },
                    )
                }
                if (playing.get()) playOutTrack()
            } finally {
                releaseTrack()
                headphones.stop()
            }
        }, "luna-android-playback")
        playbackThread = thread
        thread.start()
    }

    fun enqueuePlayback(pcm16: ByteArray, sampleRate: Int) {
        if (!playing.get() || pcm16.isEmpty() || sampleRate <= 0) return
        val ticket = gate.ticket() ?: return
        playbackQueue.offer(PlaybackChunk(pcm16, sampleRate, ticket))
    }

    /**
     * Ends a session that completed normally: the microphone stops now, but speech already
     * queued is still played before the track is released. [stopPlayback] cuts it off.
     */
    fun finishPlayback() {
        stopCapture()
        draining.set(true)
    }

    fun stopPlayback() {
        playing.set(false)
        headphones.stop()
        playbackQueue.clear()
        playbackThread?.join(500)
        playbackThread = null
        releaseTrack()
    }

    fun close() {
        stopCapture()
        stopPlayback()
    }

    /** A recording [AudioRecord], resampled to [UPLINK_SAMPLE_RATE]. */
    private class Microphone(private val record: AudioRecord, sampleRate: Int) : PcmSource {
        private val buffer = ShortArray(sampleRate / 20) // 50 ms
        private val resampler = LinearResampler(inputRate = sampleRate, outputRate = UPLINK_SAMPLE_RATE)

        override fun read(): ShortArray {
            val read = record.read(buffer, 0, buffer.size)
            // For example ERROR_DEAD_OBJECT.
            check(read >= 0) { "Microphone read failed (error $read)" }
            return if (read > 0) resampler.process(buffer, read) else ShortArray(0)
        }

        override fun close() {
            runCatching { record.stop() }
            runCatching { record.release() }
        }
    }

    private fun openMicrophone(): PcmSource {
        val (record, sampleRate) = openAudioRecord()
        val microphone = Microphone(record, sampleRate)
        try {
            record.startRecording()
        } catch (e: Exception) {
            microphone.close()
            throw e
        }
        audioRecord = record
        return microphone
    }

    @SuppressLint("MissingPermission")
    private fun openAudioRecord(): Pair<AudioRecord, Int> {
        val candidates = intArrayOf(UPLINK_SAMPLE_RATE, 48_000, 44_100)
        for (rate in candidates) {
            val minBuf = AudioRecord.getMinBufferSize(
                rate,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            )
            if (minBuf <= 0) continue
            val record = AudioRecord(
                MediaRecorder.AudioSource.VOICE_RECOGNITION,
                rate,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
                maxOf(minBuf * 2, rate / 5 * 2),
            )
            if (record.state == AudioRecord.STATE_INITIALIZED) {
                return record to rate
            }
            record.release()
        }
        throw IllegalStateException("AudioRecord initialization failed on this device")
    }

    private fun ensureTrack(sampleRate: Int): AudioTrack? {
        val existing = audioTrack
        if (existing != null && currentTrackRate == sampleRate &&
            existing.state == AudioTrack.STATE_INITIALIZED &&
            existing.playState == AudioTrack.PLAYSTATE_PLAYING // not after a pause
        ) {
            return existing
        }
        releaseTrack()
        val minBuf = AudioTrack.getMinBufferSize(
            sampleRate,
            AudioFormat.CHANNEL_OUT_MONO,
            AudioFormat.ENCODING_PCM_16BIT,
        )
        if (minBuf <= 0) return null
        val track = AudioTrack.Builder()
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build()
            )
            .setAudioFormat(
                AudioFormat.Builder()
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .setSampleRate(sampleRate)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .build()
            )
            .setBufferSizeInBytes(maxOf(minBuf * 2, sampleRate / 5 * 2))
            .setTransferMode(AudioTrack.MODE_STREAM)
            .build()
        track.setVolume(if (muted.get()) 0f else 1f)
        track.play()
        audioTrack = track
        currentTrackRate = sampleRate
        return track
    }

    /** stop() lets a streaming track play what it holds; releasing right away would cut it. */
    private fun playOutTrack() {
        val track = audioTrack ?: return
        if (currentTrackRate <= 0) return
        runCatching {
            var waitMs = track.bufferSizeInFrames * 1000L / currentTrackRate + 100
            track.stop()
            while (waitMs > 0 && playing.get()) {
                Thread.sleep(20)
                waitMs -= 20
            }
        }
    }

    private fun releaseTrack() {
        runCatching { audioTrack?.stop() }
        runCatching { audioTrack?.release() }
        audioTrack = null
        currentTrackRate = 0
    }

    companion object {
        const val UPLINK_SAMPLE_RATE = 16_000
        const val UPLINK_CHUNK_BYTES = 3200 // 100 ms @ 16 kHz mono PCM16LE
    }
}
