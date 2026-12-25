import Foundation
import XCTest
@testable import LunaCommunityMac
@testable import LunaCommunityMacCore

final class MacAudioEngineDrainTests: XCTestCase {
    private func silence(ms: Int, sampleRate: Int = 24_000) -> Data {
        Data(count: sampleRate * ms / 1000 * 2)
    }

    private func makePlayingEngine(ms: Int) throws -> MacAudioEngine {
        let engine = MacAudioEngine()
        addTeardownBlock {
            await engine.close()
        }
        engine.setMuted(true)
        do {
            try engine.play(silence(ms: ms), sampleRate: 24_000)
        } catch MacCommunityError.audioUnavailable {
            throw XCTSkip("audio output device unavailable")
        }
        return engine
    }

    func testDrainCompletesAfterShortBufferPlaysOut() async throws {
        let engine = try makePlayingEngine(ms: 120)
        try await engine.drain(timeout: .seconds(5))
    }

    func testDrainWaitsForAQueueLongerThanTheTimeout() async throws {
        let engine = try makePlayingEngine(ms: 100)
        for _ in 0..<14 { try engine.play(silence(ms: 100), sampleRate: 24_000) }
        try await engine.drain(timeout: .milliseconds(700))
    }

    func testSpeechPlaysAfterTheEngineStoppedByItself() async throws {
        let engine = try makePlayingEngine(ms: 100)
        // What a new output device does to it.
        engine.playbackEngine.stop()
        try await engine.drain(timeout: .seconds(5))

        try engine.play(silence(ms: 100), sampleRate: 24_000)
        try await engine.drain(timeout: .seconds(2))
    }

    func testDrainThrowsAudioUnavailableOnTimeout() async throws {
        let engine = try makePlayingEngine(ms: 1_000)
        do {
            try await engine.drain(timeout: .milliseconds(80))
            XCTFail("Expected audioUnavailable when playback outlasts drain timeout")
        } catch let error as MacCommunityError {
            XCTAssertEqual(error, .audioUnavailable)
        }
    }

    func testDrainThrowsCancellationErrorWhenTaskCancelled() async throws {
        let engine = try makePlayingEngine(ms: 1_000)
        let drainTask = Task {
            try await engine.drain(timeout: .seconds(5))
        }
        try? await Task.sleep(for: .milliseconds(40))
        drainTask.cancel()
        do {
            try await drainTask.value
            XCTFail("Expected CancellationError when drain task is cancelled")
        } catch is CancellationError {
            // Expected cancellation path.
        }
    }
}
