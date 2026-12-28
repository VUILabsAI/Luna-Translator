package ai.vuilabs.luna.community.audio

/**
 * Whether translated speech may be heard. Speech that was waiting when a pause began, or that
 * arrives during it, is not played afterwards: by then the speaker is further on.
 */
internal class SpeechGate {
    private var paused = false
    private var pauses = 0
    private var mayResume = true

    /** False if it is paused already. */
    @Synchronized
    fun pause(): Boolean {
        if (paused) return false
        paused = true
        pauses++
        return true
    }

    /** False if there is no pause to end. */
    @Synchronized
    fun resume(): Boolean {
        if (!paused || !mayResume) return false
        paused = false
        return true
    }

    /** From now on a pause lasts until the session is over. */
    @Synchronized
    fun forbidResume() {
        mayResume = false
    }

    /** What speech that arrives now needs for [admits], or null if it is not to be heard. */
    @Synchronized
    fun ticket(): Int? = pauses.takeUnless { paused }

    @Synchronized
    fun admits(ticket: Int): Boolean = !paused && ticket == pauses
}
