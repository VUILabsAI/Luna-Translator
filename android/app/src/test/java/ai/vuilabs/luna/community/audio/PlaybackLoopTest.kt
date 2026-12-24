package ai.vuilabs.luna.community.audio

import org.junit.Assert.assertEquals
import org.junit.Test

class PlaybackLoopTest {
    private fun queueOf(vararg items: Int) =
        BoundedChunkQueue<Int>(capacity = 8).apply { items.forEach { offer(it) } }

    @Test
    fun drainingPlaysEveryQueuedChunkThenReturns() {
        val played = mutableListOf<Int>()
        playQueued(queueOf(1, 2, 3), active = { true }, draining = { true }, pollMs = 1) { played.add(it) }
        assertEquals(listOf(1, 2, 3), played)
    }

    @Test
    fun stoppingDiscardsTheRest() {
        val played = mutableListOf<Int>()
        var active = true
        playQueued(queueOf(1, 2, 3), active = { active }, draining = { false }, pollMs = 1) {
            played.add(it)
            active = false
        }
        assertEquals(listOf(1), played)
    }

    @Test
    fun waitsForMoreAudioUntilDraining() {
        val queue = queueOf(1)
        val played = mutableListOf<Int>()
        var polls = 0
        playQueued(queue, active = { true }, draining = {
            // The first empty poll is not the end: a late chunk must still be played.
            if (++polls == 1) {
                queue.offer(2)
                false
            } else {
                true
            }
        }, pollMs = 1) { played.add(it) }
        assertEquals(listOf(1, 2), played)
    }
}
