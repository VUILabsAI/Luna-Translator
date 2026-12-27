package ai.vuilabs.luna.community.ui

import ai.vuilabs.luna.community.net.CaptionState
import ai.vuilabs.luna.community.net.StreamEvent
import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertEquals
import org.junit.Test

class LiveCaptionTest {
    /** The part of the caption in the draft color. */
    private fun draft(text: String, confirmed: String?): String {
        val caption = liveCaption(text, confirmed, Color.Gray)
        assertEquals(text, caption.text)
        return caption.spanStyles.joinToString("|") {
            assertEquals(Color.Gray, it.item.color)
            text.substring(it.start, it.end)
        }
    }

    private fun CaptionState.after(vararg events: Pair<String, String>) =
        events.fold(this) { state, (type, text) -> state.apply(StreamEvent(type = type, text = text)).first }

    @Test
    fun onlyTheTailAfterTheConfirmedTextIsADraft() {
        assertEquals(" How", draft("Hello. How", "Hello."))
        assertEquals("下午", draft("你好。下午", "你好。"))
        assertEquals("", draft("Hello.", "Hello."))
        assertEquals("Hello", draft("Hello", ""))
    }

    @Test
    fun revisedTextIsADraftAgain() {
        assertEquals("Nice weather", draft("Nice weather", "Night"))
        assertEquals("Hel", draft("Hel", "Hello"))
    }

    @Test
    fun nothingIsADraftAfterTheSession() {
        assertEquals("", draft("Hello. How", null))
    }

    @Test
    fun aDoneEventConfirmsTheCaption() {
        val first = CaptionState().after("source_update" to "你", "translation_delta" to "Hel", "translation_delta" to "lo")
        assertEquals("" to "", first.confirmedOriginal to first.confirmedTranslation)

        val second = first.after(
            "source_done" to "你好。", "translation_done" to "Hello.",
            "source_update" to "你好。下午", "translation_update" to "Hello. Good",
        )
        assertEquals("下午", draft(second.original, second.confirmedOriginal))
        assertEquals(" Good", draft(second.translation, second.confirmedTranslation))
    }
}
