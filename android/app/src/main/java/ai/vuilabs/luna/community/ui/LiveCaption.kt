package ai.vuilabs.luna.community.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString

/**
 * [text] with the part that can still change in [draftColor]. That is what follows [confirmed], or
 * everything when the server has revised the confirmed part. Without [confirmed], nothing changes
 * any more.
 */
internal fun liveCaption(text: String, confirmed: String?, draftColor: Color): AnnotatedString =
    buildAnnotatedString {
        append(text)
        val settled = when {
            confirmed == null -> text.length
            text.startsWith(confirmed) -> confirmed.length
            else -> 0
        }
        if (settled < text.length) addStyle(SpanStyle(color = draftColor), settled, text.length)
    }
