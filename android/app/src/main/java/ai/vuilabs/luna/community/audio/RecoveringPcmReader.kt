package ai.vuilabs.luna.community.audio

/** An open microphone. */
internal interface PcmSource {
    /** Waits for the next samples. Throws when the microphone is lost. */
    fun read(): ShortArray
    fun close()
}

/**
 * Reads from the microphone, and opens it again when it is lost, for example with the headset it
 * belongs to or in a restart of Android's audio server. The next one can need a moment to be
 * ready. Pure Kotlin (no android.*) for JVM unit tests.
 */
internal class RecoveringPcmReader(private val maxAttempts: Int = 5) {
    /** Closes [first] and all it opened before it returns. Throws the last error when it gives up. */
    fun run(
        first: PcmSource,
        active: () -> Boolean,
        wait: () -> Unit,
        open: () -> PcmSource,
        onSamples: (ShortArray) -> Unit,
    ) {
        var source: PcmSource? = first
        var attempts = 0
        try {
            while (active()) {
                val samples = try {
                    val current = source
                    if (current == null) {
                        source = open()
                        continue // stopped in the meantime?
                    }
                    current.read()
                } catch (error: Exception) {
                    source?.close()
                    source = null
                    // Stopping the capture also ends a read.
                    if (!active()) return
                    if (++attempts > maxAttempts) throw error
                    wait()
                    continue
                }
                if (samples.isNotEmpty()) {
                    attempts = 0
                    onSamples(samples)
                }
            }
        } finally {
            source?.close()
        }
    }
}
