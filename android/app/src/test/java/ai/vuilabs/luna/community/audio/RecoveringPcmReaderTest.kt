package ai.vuilabs.luna.community.audio

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class RecoveringPcmReaderTest {
    private var active = true
    private var waits = 0
    private val heard = mutableListOf<Short>()

    /** Gives [samples] one by one, then runs [atEnd]. */
    private inner class Microphone(
        vararg samples: Int,
        private val atEnd: () -> Unit = { throw IllegalStateException("lost") },
    ) : PcmSource {
        private val left = samples.toMutableList()
        var closed = 0

        override fun read(): ShortArray {
            if (left.isEmpty()) {
                atEnd()
                return ShortArray(0)
            }
            return shortArrayOf(left.removeAt(0).toShort())
        }

        override fun close() {
            closed++
        }
    }

    private fun run(first: Microphone, open: () -> PcmSource) =
        RecoveringPcmReader(maxAttempts = 3).run(
            first = first,
            active = { active },
            wait = { waits++ },
            open = open,
            onSamples = { heard.addAll(it.toList()) },
        )

    private fun assertHeard(vararg samples: Int) = assertEquals(samples.map { it.toShort() }, heard)

    @Test
    fun continuesWithTheNextMicrophone() {
        val first = Microphone(1, 2)
        val second = Microphone(3, 4, atEnd = { active = false })
        run(first) { second }
        assertHeard(1, 2, 3, 4)
        assertEquals(1, waits)
        assertEquals(listOf(1, 1), listOf(first.closed, second.closed))
    }

    @Test
    fun waitsForAMicrophoneThatIsNotReady() {
        var attempts = 0
        run(Microphone(1)) {
            check(++attempts == 3) { "not ready" }
            Microphone(2, atEnd = { active = false })
        }
        assertHeard(1, 2)
        assertEquals(3, waits)
    }

    @Test
    fun reportsTheLastErrorWhenNoMicrophoneComesBack() {
        val first = Microphone(1)
        var attempts = 0
        val error = assertThrows(IllegalStateException::class.java) {
            run(first) { throw IllegalStateException("attempt ${++attempts}") }
        }
        assertEquals("attempt 3", error.message)
        assertEquals(3, waits)
        assertEquals(1, first.closed)
    }

    @Test
    fun aMicrophoneThatOpensButGivesNothingCountsAsFailed() {
        val opened = mutableListOf<Microphone>()
        assertThrows(IllegalStateException::class.java) {
            run(Microphone()) { Microphone().also { opened.add(it) } }
        }
        assertEquals(3, opened.size)
        assertTrue(opened.all { it.closed == 1 })
    }

    @Test
    fun aLongSessionCanLoseTheMicrophoneManyTimes() {
        var opened = 0
        run(Microphone(0)) {
            if (++opened < 10) Microphone(opened) else Microphone(opened, atEnd = { active = false })
        }
        assertHeard(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10)
    }

    @Test
    fun stoppingEndsTheReadWithoutAnError() {
        val first = Microphone(1, atEnd = {
            active = false
            throw IllegalStateException("stopped")
        })
        run(first) {
            fail("opened after the capture was stopped")
            first
        }
        assertHeard(1)
        assertEquals(0, waits)
        assertEquals(1, first.closed)
    }

    @Test
    fun closesAMicrophoneThatOpensAfterTheStop() {
        val second = Microphone(2)
        run(Microphone(1)) {
            active = false
            second
        }
        assertHeard(1)
        assertEquals(1, second.closed)
    }
}
