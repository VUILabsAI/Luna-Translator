@testable import LunaAudioCore
import XCTest

/// #157: the opened island follows the newest card until the reader scrolls up.
final class IslandCardsTests: XCTestCase {
    private func snapshot(_ ids: ClosedRange<Int>, session: String = "s", text: String = "text") -> CaptionSnapshot {
        CaptionSnapshot(sessionId: session, status: .recording, rows: ids.map {
            CaptionRow(id: "r\($0)", source: "\(text) \($0)", translation: "", sourceDone: true, translationDone: false)
        })
    }

    private func ids(_ cards: IslandCards) -> [String] { cards.rows.map(\.id) }

    func testOnlyTheReaderStopsTheFollowing() {
        var cards = IslandCards()
        // 100 pt of the list are above the view of 200 pt, and the list is at its end.
        XCTAssertTrue(cards.follows(from: 0, to: 100, content: 300, viewport: 200))
        XCTAssertTrue(cards.follows(from: 100, to: 100, content: 360, viewport: 200), "new text")
        XCTAssertTrue(cards.follows(from: 100, to: 160, content: 360, viewport: 200), "and the list goes to it")
        XCTAssertTrue(cards.follows(from: 160, to: 90, content: 290, viewport: 200), "an old card left")
        XCTAssertTrue(cards.follows(from: 160, to: 60, content: 360, viewport: 300), "a higher panel")
        XCTAssertTrue(cards.follows(from: 160, to: 136, content: 360, viewport: 200), "24 pt are still the end")
        XCTAssertFalse(cards.follows(from: 160, to: 135, content: 360, viewport: 200), "the reader scrolls up")
        cards.following = false
        XCTAssertFalse(cards.follows(from: 60, to: 60, content: 500, viewport: 200), "new text")
        XCTAssertFalse(cards.follows(from: 60, to: 200, content: 500, viewport: 200), "down, but not to the end")
        XCTAssertTrue(cards.follows(from: 200, to: 280, content: 500, viewport: 200), "back at the end")
    }

    func testCardsStayWhileTheReaderIsFurtherUp() {
        var cards = IslandCards()
        cards.update(snapshot(1 ... 6))
        cards.update(snapshot(2 ... 7))
        XCTAssertEqual(ids(cards), (2 ... 7).map { "r\($0)" }, "following: the rows of the snapshot")
        cards.following = false
        cards.update(snapshot(3 ... 8))
        cards.update(snapshot(5 ... 10, text: "new"))
        XCTAssertEqual(ids(cards), (2 ... 10).map { "r\($0)" })
        XCTAssertEqual(cards.rows.map(\.source), (2 ... 4).map { "text \($0)" } + (5 ... 10).map { "new \($0)" })
        for last in 11 ... 60 { cards.update(snapshot(last - 5 ... last)) }
        XCTAssertEqual(ids(cards), (60 - IslandCards.maxRows + 1 ... 60).map { "r\($0)" })
        cards.following = true
        cards.update(snapshot(55 ... 60))
        XCTAssertEqual(ids(cards), (55 ... 60).map { "r\($0)" })
    }

    func testAWithdrawnRowGoes() {
        var cards = IslandCards()
        cards.update(snapshot(1 ... 5))
        cards.following = false
        cards.update(snapshot(2 ... 4))
        XCTAssertEqual(ids(cards), ["r1", "r2", "r3", "r4"], "r5 was withdrawn, r1 only left at the front")
    }

    func testANewSessionStartsAtTheEnd() {
        for next in [snapshot(7 ... 8, session: "t"), CaptionSnapshot(sessionId: "s")] {
            var cards = IslandCards()
            cards.update(snapshot(1 ... 6))
            cards.following = false
            cards.update(next)
            XCTAssertTrue(cards.following)
            XCTAssertEqual(cards.rows, next.rows)
        }
    }
}
