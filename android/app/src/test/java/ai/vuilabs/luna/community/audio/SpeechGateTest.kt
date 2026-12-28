package ai.vuilabs.luna.community.audio

import android.media.AudioDeviceInfo
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SpeechGateTest {
    private val gate = SpeechGate()

    /** The way the bridge plays: speech gets a ticket when it arrives and is checked when its turn comes. */
    private val queue = BoundedChunkQueue<Pair<String, Int>>(100)

    private fun arrive(vararg speech: String) = speech.forEach { chunk ->
        gate.ticket()?.let { queue.offer(chunk to it) }
    }

    private fun heard(): List<String> {
        val heard = mutableListOf<String>()
        playQueued(queue, active = { true }, draining = { true }, pollMs = 1) { (chunk, ticket) ->
            if (gate.admits(ticket)) heard += chunk
        }
        return heard
    }

    @Test
    fun onlySpeechFromAfterThePauseIsHeard() {
        arrive("before")
        assertTrue(gate.pause())
        arrive("during")
        assertTrue(gate.resume())
        arrive("after")

        assertEquals(listOf("after"), heard())
    }

    @Test
    fun nothingIsHeardDuringAPause() {
        arrive("before")
        gate.pause()

        assertEquals(emptyList<String>(), heard())
        assertNull(gate.ticket())
    }

    /** A chunk that is being written when a short pause comes and goes. */
    @Test
    fun aChunkIsNotContinuedAfterThePause() {
        val ticket = gate.ticket()!!
        gate.pause()
        gate.resume()

        assertFalse(gate.admits(ticket))
    }

    @Test
    fun reportsOnlyChanges() {
        assertFalse(gate.resume())
        assertTrue(gate.pause())
        assertFalse(gate.pause())
        assertTrue(gate.resume())
        assertFalse(gate.resume())
    }

    @Test
    fun aPauseIsFinalOnceTheSessionEnds() {
        gate.pause()
        gate.forbidResume()

        assertFalse(gate.resume())
        assertNull(gate.ticket())
    }

    @Test
    fun speechThatIsNotPausedGoesOnWhenTheSessionEnds() {
        gate.forbidResume()

        assertNotNull(gate.ticket())
        assertTrue(gate.pause())
        assertFalse(gate.resume())
    }

    @Test
    fun knowsHeadphonesFromOtherOutputs() {
        assertTrue(isHeadphones(AudioDeviceInfo.TYPE_WIRED_HEADPHONES))
        assertTrue(isHeadphones(AudioDeviceInfo.TYPE_BLUETOOTH_A2DP))
        assertTrue(isHeadphones(AudioDeviceInfo.TYPE_BLE_HEADSET))
        assertTrue(isHeadphones(AudioDeviceInfo.TYPE_USB_HEADSET))

        assertFalse(isHeadphones(AudioDeviceInfo.TYPE_BUILTIN_SPEAKER))
        assertFalse(isHeadphones(AudioDeviceInfo.TYPE_BUILTIN_EARPIECE))
        // Connected before A2DP on many headsets, but media is not played there.
        assertFalse(isHeadphones(AudioDeviceInfo.TYPE_BLUETOOTH_SCO))
    }
}
