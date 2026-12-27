import SwiftUI

/// A caption whose last words can still change.
struct LiveCaption {
    var text = ""
    /// The last text that the server called done.
    private var confirmed = ""

    mutating func confirm(_ text: String) {
        self.text = text
        confirmed = text
    }

    /// What follows the confirmed text, or everything when the server has revised that.
    var draft: Substring {
        text.hasPrefix(confirmed) ? text.dropFirst(confirmed.count) : text[...]
    }

    /// While the session is `live`, the draft has a quieter color.
    func styled(live: Bool) -> AttributedString {
        var tail = AttributedString(draft)
        if live { tail.foregroundColor = .secondary }
        return AttributedString(text.dropLast(draft.count)) + tail
    }
}
