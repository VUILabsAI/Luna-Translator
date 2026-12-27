import AppKit
import LunaAudioCore
@testable import LunaAudioHelper
import SwiftUI
import XCTest

/// #157 on the real list, headless.
@MainActor
final class IslandCardsHostTests: XCTestCase {
    private var model: IslandViewModel!
    private var host: NSHostingView<IslandView>!
    private var window: NSWindow!

    private func show(_ ids: ClosedRange<Int>) {
        let long = String(repeating: "A long caption that wraps over several lines in the opened island card. ", count: 3)
        model.apply(CaptionSnapshot(sessionId: "s", status: .recording, rows: ids.map {
            CaptionRow(id: "r\($0)", source: "\($0) \(long)", translation: long, sourceDone: true, translationDone: true)
        }))
        settle()
    }

    private func settle() {
        for _ in 0 ..< 5 {
            host.layoutSubtreeIfNeeded()
            RunLoop.main.run(until: Date().addingTimeInterval(0.02))
        }
    }

    private func scrollView(in view: NSView) -> NSScrollView? {
        if let found = view as? NSScrollView { return found }
        return view.subviews.lazy.compactMap { self.scrollView(in: $0) }.first
    }

    /// How far the list is from its end and from its start.
    private func place() throws -> (toEnd: CGFloat, offset: CGFloat, content: CGFloat) {
        let list = try XCTUnwrap(scrollView(in: host))
        let content = try XCTUnwrap(list.documentView).frame.height
        let offset = list.contentView.bounds.minY
        return (content - offset - list.contentView.bounds.height, offset, content)
    }

    private func scroll(to offset: CGFloat) throws {
        let list = try XCTUnwrap(scrollView(in: host))
        list.contentView.scroll(to: CGPoint(x: 0, y: offset))
        list.reflectScrolledClipView(list.contentView)
        settle()
    }

    func testTheListWaitsForTheReader() throws {
        model = IslandViewModel(geometry: IslandGeometry(screenFrame: CGRect(x: 0, y: 0, width: 1512, height: 982),
                                                         hasNotch: true, notchSize: CGSize(width: 185, height: 32)))
        model.apply(IslandConfig(visible: true))
        model.open(reason: .demo)
        host = NSHostingView(rootView: IslandView(model: model))
        host.frame = CGRect(origin: .zero, size: CGSize(width: 1512, height: 820))
        // A list lays its cards out only in a window. This one is never shown.
        window = NSWindow(contentRect: host.frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        show(1 ... 6)
        show(2 ... 7)
        XCTAssertEqual(try place().toEnd, 0, accuracy: 1, "the list follows the newest card")
        XCTAssertTrue(model.cards.following)

        try scroll(to: 100)
        XCTAssertFalse(model.cards.following)
        model.toggleHighlight("r2")
        let before = try place()
        show(3 ... 8)
        show(4 ... 9)
        XCTAssertEqual(try place().offset, before.offset, accuracy: 1, "new captions do not move the list")
        XCTAssertGreaterThan(try place().content, before.content)
        XCTAssertEqual(model.cards.rows.first?.id, "r2", "and the card at the top is still there")
        XCTAssertEqual(model.highlighted, ["r2"])

        try scroll(to: place().offset + place().toEnd)
        XCTAssertTrue(model.cards.following, "back at the end")
        show(5 ... 10)
        XCTAssertEqual(try place().toEnd, 0, accuracy: 1)
        XCTAssertEqual(model.cards.rows.first?.id, "r5")
        XCTAssertEqual(model.highlighted, [])

        try scroll(to: 100)
        XCTAssertFalse(model.cards.following)
        model.close()
        settle()
        show(6 ... 11)
        model.open(reason: .demo)
        settle()
        XCTAssertTrue(model.cards.following, "opening the island starts at the newest card")
        XCTAssertLessThan(try place().toEnd, IslandCards.tail)
    }
}
