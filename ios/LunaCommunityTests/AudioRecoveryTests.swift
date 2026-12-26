import AVFoundation
import UIKit
import XCTest
@testable import LunaCommunity

/// Playback only, so these tests need no microphone. Stopping the engine is what the system does to
/// it in each case.
@MainActor
final class AudioRecoveryTests: XCTestCase {
    private let audio = CommunityAudio()

    override func setUp() async throws {
        try audio.start(capture: nil)
        try audio.play(silence, rate: 24_000)
    }

    override func tearDown() async throws {
        audio.close()
    }

    func testSpeechPlaysAfterTheAudioDeviceChanged() async throws {
        audio.engine.stop()
        post(.AVAudioEngineConfigurationChange, audio.engine)
        try await assertSpeechPlaysAgain()
    }

    func testSpeechPlaysAfterACall() async throws {
        postInterruption(.began)
        audio.engine.stop()
        post(.AVAudioEngineConfigurationChange, audio.engine)
        try await Task.sleep(for: .milliseconds(200))
        XCTAssertFalse(audio.engine.isRunning, "took the audio from the call")
        try audio.play(silence, rate: 24_000)

        postInterruption(.ended)
        try await assertSpeechPlaysAgain()
    }

    func testReturningToTheAppEndsAnInterruption() async throws {
        postInterruption(.began)
        audio.engine.stop()
        post(UIApplication.didBecomeActiveNotification, UIApplication.shared)
        try await assertSpeechPlaysAgain()
    }

    func testAClosedSessionStaysClosed() async throws {
        audio.close()
        post(.AVAudioEngineConfigurationChange, audio.engine)
        postInterruption(.ended)
        try await Task.sleep(for: .milliseconds(200))
        XCTAssertFalse(audio.engine.isRunning)
    }

    private let silence = Data(count: 24_000 * 2 / 10) // 100 ms

    private func post(_ name: Notification.Name, _ object: Any, _ info: [String: Any]? = nil) {
        NotificationCenter.default.post(name: name, object: object, userInfo: info)
    }

    private func postInterruption(_ type: AVAudioSession.InterruptionType) {
        post(
            AVAudioSession.interruptionNotification, AVAudioSession.sharedInstance(),
            [AVAudioSessionInterruptionTypeKey: type.rawValue]
        )
    }

    private func assertSpeechPlaysAgain() async throws {
        let deadline = ContinuousClock.now + .seconds(3)
        while !audio.engine.isRunning, ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(20))
        }
        XCTAssertTrue(audio.engine.isRunning)
        // The speech from before the stop is gone. New speech has to be played to its end.
        try await audio.drain()
        try audio.play(silence, rate: 24_000)
        try await audio.drain()
    }
}
