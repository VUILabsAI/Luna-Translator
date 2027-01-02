import AVFoundation
import Foundation
import UIKit

/// Streaming AVAudioConverter path adapted from the product iOS capture pipeline.
private final class RealtimePCMConverter {
    let format: AVAudioFormat
    private var converter: AVAudioConverter?

    init(format: AVAudioFormat) {
        self.format = format
    }

    func convert(_ input: AVAudioPCMBuffer) -> AVAudioPCMBuffer? {
        guard input.frameLength > 0, input.format.sampleRate > 0 else { return nil }
        if input.format == format { return input }
        if converter?.inputFormat != input.format {
            converter = AVAudioConverter(from: input.format, to: format)
        }
        let ratio = format.sampleRate / input.format.sampleRate
        let capacity = AVAudioFrameCount(Double(input.frameLength) * ratio + 1024)
        guard let converter, let output = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: capacity) else {
            return nil
        }
        var consumed = false
        let status = converter.convert(to: output, error: nil) { _, inputStatus in
            inputStatus.pointee = consumed ? .noDataNow : .haveData
            if consumed { return nil }
            consumed = true
            return input
        }
        guard status != .error, output.frameLength > 0 else { return nil }
        return output
    }
}

@MainActor
final class CommunityAudio {
    let engine = AVAudioEngine()
    private let player = AVAudioPlayerNode()
    private var playbackConverter: RealtimePCMConverter?
    private var capture: AsyncThrowingStream<Data, Error>.Continuation?
    private var captureInstalled = false
    private var active = false
    /// A call or another app has the audio.
    private var interrupted = false
    private var recovery: Task<Void, Never>?
    private var observers: [NSObjectProtocol] = []
    private var pendingPlayback = 0

    func start(capture: AsyncThrowingStream<Data, Error>.Continuation?) throws {
        let session = AVAudioSession.sharedInstance()
        do {
            if capture == nil {
                try session.setCategory(.playback, mode: .default)
            } else {
                try session.setCategory(
                    .playAndRecord, mode: .voiceChat, options: [.defaultToSpeaker, .allowBluetoothHFP]
                )
            }
            try session.setActive(true)
            active = true

            // Configure playback before starting capture so first audio doesn't
            // reconnect the live engine graph or invalidate the microphone tap.
            guard let format = AVAudioFormat(standardFormatWithSampleRate: 24_000, channels: 1) else {
                throw CommunityError.audioUnavailable
            }
            playbackConverter = RealtimePCMConverter(format: format)
            engine.attach(player)
            engine.connect(player, to: engine.mainMixerNode, format: format)

            self.capture = capture
            try installCapture()
            try engine.start()
            observeAudioChanges()
        } catch {
            close()
            throw error
        }
    }

    private func installCapture() throws {
        guard let capture else { return }
        let input = engine.inputNode
        let inputFormat = input.outputFormat(forBus: 0)
        guard inputFormat.sampleRate > 0, inputFormat.channelCount > 0,
              let outputFormat = AVAudioFormat(
                commonFormat: .pcmFormatInt16, sampleRate: 16_000, channels: 1, interleaved: true
              ) else {
            throw CommunityError.audioUnavailable
        }
        let converter = RealtimePCMConverter(format: outputFormat)
        // Without a format, the tap takes the one of the device, also when that changes just now.
        input.installTap(onBus: 0, bufferSize: 1024, format: nil) { buffer, _ in
            guard let output = converter.convert(buffer), let samples = output.int16ChannelData else {
                return
            }
            let bytes = Int(output.frameLength) * MemoryLayout<Int16>.size
            if case .dropped = capture.yield(Data(bytes: samples[0], count: bytes)) {
                capture.finish(throwing: CommunityError.audioBacklog)
            }
        }
        captureInstalled = true
    }

    private func removeCapture() {
        if captureInstalled {
            engine.inputNode.removeTap(onBus: 0)
            captureInstalled = false
        }
    }

    func stopCapture() {
        removeCapture()
        capture = nil
    }

    /// The engine stops by itself when headphones are connected or removed, and when a call or
    /// another app interrupts the session.
    private func observeAudioChanges() {
        func observe(_ name: Notification.Name, _ object: Any?, _ action: @escaping @MainActor (Notification) -> Void) {
            observers.append(NotificationCenter.default.addObserver(forName: name, object: object, queue: .main) { note in
                MainActor.assumeIsolated { action(note) }
            })
        }
        observe(.AVAudioEngineConfigurationChange, engine) { [weak self] _ in
            if self?.interrupted == false { self?.recover() }
        }
        observe(AVAudioSession.interruptionNotification, AVAudioSession.sharedInstance()) { [weak self] note in
            let type = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt
            if type == AVAudioSession.InterruptionType.began.rawValue {
                self?.interrupted = true
            } else {
                self?.recover()
            }
        }
        // Not every interruption reports its end.
        observe(UIApplication.didBecomeActiveNotification, nil) { [weak self] _ in self?.recover() }
    }

    /// Starts the stopped engine again on the current audio device.
    private func recover() {
        guard recovery == nil else { return }
        recovery = Task {
            defer { recovery = nil }
            // A new device can need a moment to be ready.
            for attempt in 1...5 {
                guard active, !engine.isRunning else { return }
                if interrupted {
                    // During a call this fails. The end of it, or the next return to the app, tries again.
                    guard (try? AVAudioSession.sharedInstance().setActive(true)) != nil else { return }
                    interrupted = false
                }
                do {
                    try restart()
                } catch {
                    if attempt == 5 { capture?.finish(throwing: CommunityError.audioUnavailable) }
                    try? await Task.sleep(for: .milliseconds(300))
                }
            }
        }
    }

    private func restart() throws {
        removeCapture()
        try installCapture()
        try engine.start()
        // The player still says that it is playing, but plays nothing until it was stopped.
        player.stop()
    }

    func play(_ pcm: Data, rate: Int) throws {
        guard let playbackConverter, (8_000...96_000).contains(rate),
              pcm.count.isMultiple(of: 2), !pcm.isEmpty,
              let format = AVAudioFormat(standardFormatWithSampleRate: Double(rate), channels: 1),
              let buffer = AVAudioPCMBuffer(
                pcmFormat: format, frameCapacity: AVAudioFrameCount(pcm.count / 2)
              ), let samples = buffer.floatChannelData else {
            throw CommunityError.invalidResponse
        }
        guard pendingPlayback < 512 else { throw CommunityError.audioBacklog }
        buffer.frameLength = buffer.frameCapacity
        pcm.withUnsafeBytes { bytes in
            for frame in 0..<Int(buffer.frameLength) {
                let value = bytes.loadUnaligned(fromByteOffset: frame * 2, as: Int16.self)
                samples[0][frame] = Float(Int16(littleEndian: value)) / 32768
            }
        }
        // A stopped engine plays nothing, and after a call nobody wants to hear the speech from
        // before it.
        guard engine.isRunning, let output = playbackConverter.convert(buffer) else { return }
        pendingPlayback += 1
        player.scheduleBuffer(output, completionCallbackType: .dataPlayedBack) { [weak self] _ in
            Task { @MainActor in
                guard let self else { return }
                self.pendingPlayback = max(0, self.pendingPlayback - 1)
            }
        }
        if !player.isPlaying { player.play() }
    }

    /// Waits until all queued speech was played, failing only if playback stalls without progress.
    func drain() async throws {
        var pending = pendingPlayback
        var deadline = ContinuousClock.now + .seconds(30)
        while pending > 0 {
            try await Task.sleep(for: .milliseconds(20))
            let current = pendingPlayback
            if current < pending {
                deadline = ContinuousClock.now + .seconds(30)
                pending = current
            } else {
                guard ContinuousClock.now < deadline else { throw CommunityError.audioUnavailable }
            }
        }
    }

    func close() {
        observers.forEach(NotificationCenter.default.removeObserver)
        observers = []
        recovery?.cancel()
        stopCapture()
        player.stop()
        engine.stop()
        playbackConverter = nil
        pendingPlayback = 0
        if active {
            try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
            active = false
        }
    }
}
