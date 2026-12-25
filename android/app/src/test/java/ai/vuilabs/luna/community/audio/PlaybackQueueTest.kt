package ai.vuilabs.luna.community.audio

import org.junit.Assert.assertEquals
import org.junit.Test

class PlaybackQueueTest {
    /** Ten seconds of speech in 20 ms chunks, received at once. */
    @Test
    fun keepsASentenceThatArrivesFasterThanItIsPlayed() {
        val queue = newPlaybackQueue()
        repeat(500) { queue.offer(PlaybackChunk(ByteArray(960), 24_000)) }

        assertEquals(0L, queue.dropped)
        assertEquals(500, queue.size)
        assertEquals(10.0, queue.seconds, 0.001)
    }

    @Test
    fun countsTheLengthAtTheRateOfTheChunk() {
        val queue = newPlaybackQueue()
        queue.offer(PlaybackChunk(ByteArray(32_000), 16_000))
        queue.offer(PlaybackChunk(ByteArray(96_000), 48_000))

        assertEquals(2.0, queue.seconds, 0.001)
    }
}
