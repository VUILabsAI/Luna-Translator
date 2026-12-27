import SwiftUI
import XCTest
@testable import LunaCommunity

final class LiveCaptionTests: XCTestCase {
    func testOnlyTheTailAfterTheConfirmedTextIsADraft() {
        var caption = LiveCaption()
        caption.text = "你"
        XCTAssertEqual(caption.draft, "你")
        caption.confirm("你好。")
        XCTAssertEqual(caption.draft, "")
        caption.text = "你好。下午🌙"
        XCTAssertEqual(caption.draft, "下午🌙")
        caption.text += "好"
        XCTAssertEqual(caption.draft, "下午🌙好")
    }

    func testRevisedTextIsADraftAgain() {
        var caption = LiveCaption()
        caption.confirm("Night")
        caption.text = "Nice weather"
        XCTAssertEqual(caption.draft, "Nice weather")
        caption.text = "Nig"
        XCTAssertEqual(caption.draft, "Nig")
    }

    func testTheDraftIsQuieterOnlyDuringTheSession() {
        var caption = LiveCaption()
        caption.confirm("Hello.")
        caption.text = "Hello. How are"
        XCTAssertEqual(quietText(caption.styled(live: true)), [" How are"])
        XCTAssertEqual(quietText(caption.styled(live: false)), [])
        for live in [true, false] {
            XCTAssertEqual(String(caption.styled(live: live).characters), "Hello. How are")
        }
        caption.confirm("Hello. How are you?")
        XCTAssertEqual(quietText(caption.styled(live: true)), [])
    }

    private func quietText(_ text: AttributedString) -> [String] {
        text.runs.filter { $0.foregroundColor == .secondary }.map { String(text[$0.range].characters) }
    }
}
