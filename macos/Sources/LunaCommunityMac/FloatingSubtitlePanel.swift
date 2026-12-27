import AppKit
import LunaCommunityMacCore
import SwiftUI

@MainActor
final class FloatingSubtitleModel: ObservableObject {
    @Published var original = MacLiveCaption()
    @Published var translation = MacLiveCaption()
    @Published var displayMode: MacSubtitleDisplay = .bilingual
    @Published var isStreaming = false
}

/// Always-on-top draggable translucent bilingual subtitle bar rendered in a borderless NSPanel.
@MainActor
final class FloatingSubtitlePanelController {
    let model = FloatingSubtitleModel()
    private var panel: NSPanel?

    var isVisible: Bool {
        panel?.isVisible ?? false
    }

    func show() {
        if let panel {
            panel.orderFrontRegardless()
            return
        }

        let rootView = FloatingSubtitleOverlayView(model: model)
        let hosting = NSHostingView(rootView: rootView)
        hosting.translatesAutoresizingMaskIntoConstraints = false

        let width: CGFloat = 760
        let height: CGFloat = 128
        let screenFrame = NSScreen.main?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        let origin = NSPoint(
            x: screenFrame.midX - width / 2,
            y: screenFrame.minY + 48
        )

        let panel = NSPanel(
            contentRect: NSRect(origin: origin, size: NSSize(width: width, height: height)),
            styleMask: [.borderless, .nonactivatingPanel, .resizable],
            backing: .buffered,
            defer: false
        )
        panel.isFloatingPanel = true
        panel.level = .floating
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        panel.backgroundColor = .clear
        panel.isOpaque = false
        panel.hasShadow = true
        panel.isMovableByWindowBackground = true
        panel.hidesOnDeactivate = false
        panel.minSize = NSSize(width: 440, height: 96)
        panel.contentView = hosting
        panel.orderFrontRegardless()
        self.panel = panel
    }

    func hide() {
        panel?.orderOut(nil)
    }

    func update(
        original: MacLiveCaption,
        translation: MacLiveCaption,
        displayMode: MacSubtitleDisplay,
        isStreaming: Bool
    ) {
        model.original = original
        model.translation = translation
        model.displayMode = displayMode
        model.isStreaming = isStreaming
    }
}

private struct FloatingSubtitleOverlayView: View {
    @ObservedObject var model: FloatingSubtitleModel

    private let mint = Color(red: 0.56, green: 0.92, blue: 0.76)

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                Circle()
                    .fill(model.isStreaming ? Color(red: 0.25, green: 0.78, blue: 0.56) : Color.white.opacity(0.35))
                    .frame(width: 8, height: 8)
                Text("Luna Translator · Live Captions")
                    .font(.system(size: 11, weight: .semibold))
                    .foregroundStyle(.white.opacity(0.65))
                Spacer()
                Text("Drag to move")
                    .font(.system(size: 10.5))
                    .foregroundStyle(.white.opacity(0.45))
            }

            if model.displayMode == .bilingual {
                caption(model.original, color: .white.opacity(0.78), draftColor: .white.opacity(0.55), placeholder: "Listening for speech…")
                    .font(.system(size: 15, weight: .regular))
                    .lineLimit(2)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }

            caption(model.translation, color: mint, draftColor: mint.opacity(0.65), placeholder: "Translated subtitles will appear here.")
                .font(.system(size: 21, weight: .semibold))
                .lineLimit(2)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 14)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .fill(Color(red: 0.04, green: 0.11, blue: 0.13).opacity(0.88))
                .overlay(
                    RoundedRectangle(cornerRadius: 16, style: .continuous)
                        .strokeBorder(Color.white.opacity(0.16), lineWidth: 1)
                )
        )
    }

    private func caption(_ caption: MacLiveCaption, color: Color, draftColor: Color, placeholder: String) -> Text {
        caption.text.isEmpty
            ? Text(placeholder).foregroundColor(.white.opacity(0.45))
            : Text(caption, live: model.isStreaming, color: color, draftColor: draftColor)
    }
}

extension Text {
    /// While the session is `live`, the words of the caption that can still change have the draft color.
    init(_ caption: MacLiveCaption, live: Bool, color: Color, draftColor: Color) {
        var confirmed = AttributedString(caption.text.dropLast(caption.draft.count))
        confirmed.foregroundColor = color
        var draft = AttributedString(caption.draft)
        draft.foregroundColor = live ? draftColor : color
        self.init(confirmed + draft)
    }
}
